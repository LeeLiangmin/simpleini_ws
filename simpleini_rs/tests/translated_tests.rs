// translated_tests.rs — Entry point for legacy test translations
// Aggregates tests from tests/translated_cases/ directory.

#[path = "translated_cases/tests/ts_boolean_translated.rs"]
mod ts_boolean_translated;

#[path = "translated_cases/tests/ts_snippets_translated.rs"]
mod ts_snippets_translated;

#[path = "translated_cases/tests/ts_numeric_translated.rs"]
mod ts_numeric_translated;

#[path = "translated_cases/tests/ts_bugfix_translated.rs"]
mod ts_bugfix_translated;

#[path = "translated_cases/tests/ts_roundtrip_translated.rs"]
mod ts_roundtrip_translated;

#[path = "translated_cases/tests/ts_deletion_translated.rs"]
mod ts_deletion_translated;

#[path = "translated_cases/tests/ts_quotes_translated.rs"]
mod ts_quotes_translated;

#[path = "translated_cases/tests/ts_sections_translated.rs"]
mod ts_sections_translated;

#[path = "translated_cases/tests/ts_multiline_translated.rs"]
mod ts_multiline_translated;

#[path = "translated_cases/tests/ts_casesensitivity_translated.rs"]
mod ts_casesensitivity_translated;

#[path = "translated_cases/tests/ts_edgecases_translated.rs"]
mod ts_edgecases_translated;

#[path = "translated_cases/tests/ts_iostream_translated.rs"]
mod ts_iostream_translated;

#[path = "translated_cases/tests/ts_regressions_translated.rs"]
mod ts_regressions_translated;

#[path = "translated_cases/tests/ts_generic_translated.rs"]
mod ts_generic_translated;

#[path = "translated_cases/tests/ts_noconvert_translated.rs"]
mod ts_noconvert_translated;

#[path = "translated_cases/tests/ts_utf8_translated.rs"]
mod ts_utf8_translated;

#[path = "translated_cases/tests/ts_wchar_translated.rs"]
#[cfg(feature = "convert-generic")]
mod ts_wchar_translated;

#[path = "translated_cases/tests/ts_utf8_conversion_translated.rs"]
#[cfg(feature = "convert-generic")]
mod ts_utf8_conversion_translated;

#[path = "translated_cases/tests/ts_generic_wide_translated.rs"]
#[cfg(feature = "convert-generic")]
mod ts_generic_wide_translated;
