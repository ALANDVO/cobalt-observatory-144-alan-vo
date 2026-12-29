## Crate Structure Summary

Current version: `1.10.0`.

> Work in progress. This checkpoint may be incomplete or fail tests. See PLAN.md and STATUS.md before use.


**Workspace root Cargo.toml**: Lists 3 members:
- openshell-ocsf 0.1.0
- openshell-otel 0.1.0
- openshell-supervisor-network 0.1.0

### openshell-otel crate
- Key function: `extract_sampled_trace_context()` extracts OTel trace ID from active sampled span → `Option<TraceContext>`

### openshell-supervisor-network crate
- Key file: `deny_span.rs` calls `extract_sampled_trace_context` and passes TraceContext to closure
- Uses OTel extractor pattern

### openshell-ocsf crate
- Key struct: `TraceContext` with 32-char uid + `is_valid()` method
- Macro: `emit::ocsf_emit!` auto-injects trace via registered extractor
- Builders have `trace_context()` setter
- `downgrade_event` strips trace for OCSF < 1.4

### Cross-cutting patterns
1. `deny_span` uses OTel extractor
2. `ocsf_emit!` macro uses registered extractor
3. Builders validate trace validity
4. Trace context flows through: extractor → builder → emit macro
Maintainer: Alan Vo <alanvo@gmail.com>

---

Alan Vo · [alanvo.net](https://alanvo.net) · [X: @alanvoasi](https://x.com/alanvoasi)
