// spec_tests.rs — Cargo-discoverable aggregation entry point for spec-driven tests.
// Each module corresponds to a spec file under specs/ and is declared with #[path].

#[path = "spec_cases/SimpleIni_spec.rs"]
mod simpleini_spec;
