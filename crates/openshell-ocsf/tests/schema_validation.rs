// Schema validation tests for OCSF events with Trace profile.
// Validates events against the vendored OCSF 1.8 Trace profile schema.

use openshell_ocsf::builders::{NetworkActivityBuilder, Metadata};
use openshell_ocsf::trace::TraceContext;
use serde_json::Value;
use std::fs;

///// Load a JSON schema from the vendored schemas directory.
fn load_schema(name: &str) -> Value {
    let path = format!("schemas/trace_profile/{name}");
    let content = fs::read_to_string(&path).expect(&format!("Failed to read schema: {path}"));
    // Parse and add base URI for resolving relative $ref references
    let mut schema: Value = serde_json::from_str(&content).expect(&format!("Failed to parse schema: {path}"));
    // Set base URI so relative $ref can resolve within the schemas directory
    if let Some(obj) = schema.as_object_mut() {
        obj.insert("$base_uri".to_string(), Value::String(format!("file://{}/crates/openshell-ocsf/", std::env!("CARGO_MANIFEST_DIR"))));
    }
    schema
}

/// Validate a JSON value against a schema.
fn validate(schema: &Value, instance: &Value) -> Result<(), Vec<String>> {
    let compiled = jsonschema::Validator::new(schema).expect("Schema compilation failed");
    let errors: Vec<String> = compiled
        .iter_errors(instance)
        .map(|e| format!("{e}"))
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

//#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_validation_event_with_trace() {
        let trace = TraceContext::new("0af7651916cd43dd8448eb211c80319c".to_string());
        let builder = NetworkActivityBuilder::new().trace_context(trace);
        let json = serde_json::to_value(&builder).unwrap();

        // Validate the trace sub-object against the trace.json schema
        let trace_json = json.get("trace").unwrap();
        let schema = load_schema("trace.json");
        let result = validate(&schema, trace_json);
        assert!(result.is_ok(), "Event with trace: validate trace sub-object against trace.json schema; errors: {:?}", result.err());
    }

    #[test]
    fn test_schema_validation_event_without_trace() {
        let builder = NetworkActivityBuilder::new();
        let json = serde_json::to_value(&builder).unwrap();

        // Event without trace - validate that trace object is absent
        let trace_json = json.get("trace");
        // When trace is absent, there's nothing to validate against trace.json schema
        // This test verifies the function works with absent trace
        assert!(trace_json.is_none(), "Builder without trace should have no trace field");
    }

    #[test]
    fn test_schema_validation_event_with_trace_and_other_profiles() {
        let trace = TraceContext::new("0af7651916cd43dd8448eb211c80319c".to_string());
        let mut metadata = Metadata::with_profiles(&["security_control", "network_proxy"]);
        metadata.add_profile("trace");
        let builder = NetworkActivityBuilder::new().with_metadata(metadata).trace_context(trace);
        let json = serde_json::to_value(&builder).unwrap();

        // Validate the trace sub-object against the trace.json schema
        let trace_json = json.get("trace").unwrap();
        let schema = load_schema("trace.json");
        let result = validate(&schema, trace_json);
        assert!(result.is_ok(), "Event with trace profile: validate trace sub-object; errors: {:?}", result.err());
    }

    #[test]
    fn test_schema_validation_downgrade_to_1_8_preserves_trace() {
        let trace = TraceContext::new("0af7651916cd43dd8448eb211c80319c".to_string());
        let builder = NetworkActivityBuilder::new().trace_context(trace);
        let json = serde_json::to_value(&builder).unwrap();

        let downgraded = openshell_ocsf::downgrade_event(json.clone(), openshell_ocsf::OcsfVersion::V1_8);

        // Validate the trace sub-object against the trace.json schema
        let trace_json = downgraded.get("trace").unwrap();
        let schema = load_schema("trace.json");
        let result = validate(&schema, trace_json);
        assert!(result.is_ok(), "1.8 downgrade with trace: validate trace sub-object; errors: {:?}", result.err());
    }

    #[test]
    fn test_schema_validation_downgrade_to_1_3_strips_trace() {
        let trace = TraceContext::new("0af7651916cd43dd8448eb211c80319c".to_string());
        let builder = NetworkActivityBuilder::new().trace_context(trace);
        let json = serde_json::to_value(&builder).unwrap();

        let downgraded = openshell_ocsf::downgrade_event(json.clone(), openshell_ocsf::OcsfVersion::V1_3);

        // After downgrade to 1.3, trace should be removed
        let trace_json = downgraded.get("trace");
        // trace should be null/absent after 1.3 downgrade
        assert!(trace_json.is_none() || trace_json.unwrap().is_null(), "1.3 downgrade should strip trace; got: {:?}", trace_json);
    }
}