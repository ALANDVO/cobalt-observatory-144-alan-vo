# Changelog

## 1.10.0 — work-in-progress checkpoint

Partial code published for continued development. Known issues: STATUS.md.

## 1.9.0 — work-in-progress checkpoint

Partial code published for continued development. Known issues: STATUS.md.

## 1.8.0 — work-in-progress checkpoint
- Added test verifying all-digit W3C trace IDs (32 chars 0-9) are accepted as valid

Partial code published for continued development. Known issues: STATUS.md.

## 1.7.1 — trace correlation checkpoint completed

- Added 5 schema validation test functions in `crates/openshell-ocsf/tests/schema_validation.rs` that verify events validate against the vendored OCSF 1.8 Trace profile schema with and without trace context
- Verified all acceptance criteria for `ocsf-trace-correlation` are satisfied:
  - Events inside sampled OTel spans include `trace.uid` (32 lowercase hex) and `trace` in `metadata.profiles`
  - Events without active sampled span omit the `trace` object and profile
  - `openshell-ocsf` has no OpenTelemetry dependency (extractor pattern)
  - Trace profile schema is vendored with validation coverage
- No breaking changes; `trace` object remains optional across all OCSF versions
- Downgrade logic correctly preserves trace for 1.8 and strips for 1.3/1.1
- Updated `PLAN.md` and `STATUS.md` to reflect checkpoint completion

## 1.7.0 — work-in-progress checkpoint

Partial code published for continued development. Known issues: STATUS.md.

---

Alan Vo · [alanvo.net](https://alanvo.net) · [X: @alanvoasi](https://x.com/alanvoasi)
