// Smoke tests for SimpleIni safe binding
use simpleini_sys::SimpleIni;
#[cfg(feature = "convert-generic")]
use simpleini_sys::SimpleIniW;

// Smoke source: SimpleIni.h; target: simpleini; path: create/destroy.
#[test]
fn test_smoke_simpleini_create_destroy() {
    let ini = SimpleIni::new(true, false, false).expect("create should succeed");
    assert!(ini.is_empty());
}

// Smoke source: SimpleIni.h; target: simpleini; path: load_data + get_value.
// Expected: loading "key=value" under [section] returns "value".
#[test]
fn test_smoke_simpleini_load_data_get_value() {
    let mut ini = SimpleIni::new(true, false, false).expect("create should succeed");
    ini.load_data("[section]\nkey=value\n")
        .expect("load_data should succeed");
    let (val, _) = ini.get_value("section", "key").expect("get_value should return Some");
    assert_eq!(val, "value");
}

// Smoke source: SimpleIni.h; target: simpleini; path: set_value + get_value.
#[test]
fn test_smoke_simpleini_set_get_value() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("v")).expect("set_value should succeed");
    let (val, _) = ini.get_value("s", "k").expect("get_value should return Some");
    assert_eq!(val, "v");
}

// Smoke source: SimpleIni.h; target: simpleini; path: set_long + get_long.
#[test]
fn test_smoke_simpleini_set_get_long() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_long("nums", "count", 42).expect("set_long should succeed");
    let (val, _) = ini.get_long("nums", "count", 0);
    assert_eq!(val, 42);
}

// Smoke source: SimpleIni.h; target: simpleini; path: set_bool + get_bool.
#[test]
fn test_smoke_simpleini_set_get_bool() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_bool("flags", "enabled", true).expect("set_bool should succeed");
    let (val, _) = ini.get_bool("flags", "enabled", false);
    assert!(val);
}

// Smoke source: SimpleIni.h; target: simpleini; path: save_string.
// Expected: "key = value" with spaces (SetSpaces defaults to true).
#[test]
fn test_smoke_simpleini_save_string() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_value("section", Some("key"), Some("value")).expect("set_value should succeed");
    let saved = ini.save_string(false).expect("save_string should succeed");
    assert!(saved.contains("[section]"));
    assert!(saved.contains("key = value"));
}

// Smoke source: SimpleIni.h; target: simpleini; path: save_string utf8.
// Expected: utf8 data roundtrip
#[test]
fn test_smoke_simpleini_save_utf8() {
    let mut ini = SimpleIni::new(true, false, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("テスト")).expect("set_value should succeed");
    let saved = ini.save_string(true).expect("save_string should succeed");
    assert!(saved.contains("テスト"));
}

// Smoke source: SimpleIni.h; target: simpleini; path: delete_key.
#[test]
fn test_smoke_simpleini_delete_key() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("v")).expect("set_value should succeed");
    assert!(ini.key_exists("s", "k"));
    let removed = ini.delete("s", Some("k"), false);
    assert!(removed);
    assert!(!ini.key_exists("s", "k"));
}

// Smoke source: SimpleIni.h; target: simpleini; path: delete_section.
#[test]
fn test_smoke_simpleini_delete_section() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("v")).expect("set_value should succeed");
    assert!(ini.section_exists("s"));
    let removed = ini.delete("s", None, false);
    assert!(removed);
    assert!(!ini.section_exists("s"));
}

// Smoke source: SimpleIni.h; target: simpleini; path: key_not_found.
// Expected: get_value returns None for missing key.
#[test]
fn test_smoke_simpleini_key_not_found() {
    let ini = SimpleIni::new(false, false, false).expect("create should succeed");
    let result = ini.get_value("nosuch", "nokey");
    assert!(result.is_none(), "expected None for missing key, got {:?}", result);
}

// Smoke source: SimpleIni.h; target: simpleini; path: get_all_sections.
#[test]
fn test_smoke_simpleini_get_all_sections() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.load_data("[a]\nka=va\n[b]\nkb=vb\n").expect("load_data should succeed");
    let sections = ini.get_all_sections().expect("get_all_sections should succeed");
    assert!(sections.contains(&"a".to_string()));
    assert!(sections.contains(&"b".to_string()));
}

// Smoke source: SimpleIni.h; target: simpleini; path: get_all_keys.
#[test]
fn test_smoke_simpleini_get_all_keys() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.load_data("[s]\nka=va\nkb=vb\n").expect("load_data should succeed");
    let keys = ini.get_all_keys("s").expect("get_all_keys should succeed");
    assert!(keys.contains(&"ka".to_string()));
    assert!(keys.contains(&"kb".to_string()));
}

// Smoke source: SimpleIni.h; target: simpleini; path: section_size.
#[test]
fn test_smoke_simpleini_section_size() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.load_data("[s]\nka=va\nkb=vb\n").expect("load_data should succeed");
    let size = ini.get_section_size("s").expect("get_section_size should succeed");
    assert_eq!(size, 2);
}

// Smoke source: SimpleIni.h; target: simpleini; path: multi_key.
#[test]
fn test_smoke_simpleini_multi_key() {
    let mut ini = SimpleIni::new(false, true, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("first")).expect("set_value 1 should succeed");
    ini.set_value("s", Some("k"), Some("second")).expect("set_value 2 should succeed");
    let keys = ini.get_all_keys("s").expect("get_all_keys should succeed");
    assert_eq!(keys.len(), 1);
    assert_eq!(keys[0], "k");
}

// Smoke source: SimpleIni.h; target: simpleini; path: reset.
#[test]
fn test_smoke_simpleini_reset() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.load_data("[s]\nk=v\n").expect("load_data should succeed");
    assert!(!ini.is_empty());
    ini.reset();
    assert!(ini.is_empty());
}

// Smoke source: SimpleIni.h; target: simpleini; path: load_file.
// Expected: loads tests.ini from legacy test data directory.
#[test]
fn test_smoke_simpleini_load_file() {
    let mut ini = SimpleIni::new(true, false, false).expect("create should succeed");
    ini.load_file("../simpleini/tests/tests.ini").expect("load_file should succeed");
    let (val, _) = ini.get_value("section1", "key1").expect("get_value should return Some");
    assert_eq!(val, "value1");
}

// ---- Configuration method smoke tests ----

// Smoke source: spec-origin SimpleIni.spec.md@ffi-1; target: config; path: default constructor has no data loaded, SetUnicode before data succeeds.
#[test]
fn test_smoke_config_set_unicode_before_load() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    assert!(ini.is_empty());
    assert!(!ini.is_unicode());
    ini.set_unicode(true).expect("set_unicode should succeed on empty ini");
    assert!(ini.is_unicode());
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-1; target: config; path: SetMultiKey enable/disable.
#[test]
fn test_smoke_config_set_multi_key() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    assert!(!ini.is_multi_key());
    ini.set_multi_key(true).expect("set_multi_key should succeed");
    assert!(ini.is_multi_key());
    ini.set_multi_key(false).expect("set_multi_key should succeed");
    assert!(!ini.is_multi_key());
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-1; target: config; path: SetMultiLine enable/disable.
#[test]
fn test_smoke_config_set_multi_line() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    assert!(!ini.is_multi_line());
    ini.set_multi_line(true).expect("set_multi_line should succeed");
    assert!(ini.is_multi_line());
    ini.set_multi_line(false).expect("set_multi_line should succeed");
    assert!(!ini.is_multi_line());
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-1; target: config; path: SetSpaces enable/disable.
#[test]
fn test_smoke_config_set_spaces() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_spaces(false).expect("set_spaces false should succeed");
    assert!(!ini.using_spaces());
    ini.set_spaces(true).expect("set_spaces true should succeed");
    assert!(ini.using_spaces());
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-1; target: config; path: SetQuotes enable/disable.
#[test]
fn test_smoke_config_set_quotes() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_quotes(false).expect("set_quotes false should succeed");
    assert!(!ini.using_quotes());
    ini.set_quotes(true).expect("set_quotes true should succeed");
    assert!(ini.using_quotes());
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-1; target: config; path: SetAllowKeyOnly enable/disable.
#[test]
fn test_smoke_config_set_allow_key_only() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_allow_key_only(true).expect("set_allow_key_only true should succeed");
    assert!(ini.get_allow_key_only());
    ini.set_allow_key_only(false).expect("set_allow_key_only false should succeed");
    assert!(!ini.get_allow_key_only());
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-1; target: config; path: constructor params propagate to config flags.
#[test]
fn test_smoke_config_constructor_params() {
    let ini = SimpleIni::new(true, true, true).expect("create should succeed");
    assert!(ini.is_unicode());
    assert!(ini.is_multi_key());
    assert!(ini.is_multi_line());
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-1; target: config; path: Spaces default true (CSimpleIniA constructor calls SetSpaces).
#[test]
fn test_smoke_config_spaces_default() {
    let ini = SimpleIni::new(false, false, false).expect("create should succeed");
    assert!(ini.using_spaces(), "CSimpleIniA default constructor should have spaces true");
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-1; target: config; path: quotes roundtrip: enabled strips surrounding quotes.
#[test]
fn test_smoke_config_quotes_roundtrip() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_quotes(true).expect("set_quotes should succeed");
    assert!(ini.using_quotes());
    ini.load_data("[s]\nk=\"val\"\n").expect("load_data should succeed");
    let (val, _) = ini.get_value("s", "k").expect("should get value");
    assert_eq!(val, "val", "quotes enabled should strip surrounding quotes");
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-1; target: config; path: quotes disabled preserves literal quotes.
#[test]
fn test_smoke_config_quotes_disabled_preserve() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_quotes(false).expect("set_quotes should succeed");
    assert!(!ini.using_quotes());
    ini.load_data("[s]\nk=\"val\"\n").expect("load_data should succeed");
    let (val, _) = ini.get_value("s", "k").expect("should get value");
    assert_eq!(val, "\"val\"", "quotes disabled should preserve surrounding quotes");
}

// ---- ffi-2: Numeric extensions ----

// Smoke source: spec-origin SimpleIni.spec.md@ffi-2; target: numeric; path: set_double + get_double.
#[test]
fn test_smoke_ffi2_set_get_double() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_double("nums", "pi", 3.14159).expect("set_double should succeed");
    let (val, _) = ini.get_double("nums", "pi", 0.0);
    assert!((val - 3.14159).abs() < 0.00001, "expected ~3.14159, got {val}");
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-2; target: numeric; path: get_double default when key missing.
#[test]
fn test_smoke_ffi2_get_double_default() {
    let ini = SimpleIni::new(false, false, false).expect("create should succeed");
    let (val, has_multi) = ini.get_double("nosuch", "nokey", 99.9);
    assert!((val - 99.9).abs() < 0.00001);
    assert!(!has_multi);
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-2; target: numeric; path: set_long with hex flag.
// Expected: with multi_key=true, hex flag writes hex format, get_long parses hex back.
#[test]
fn test_smoke_ffi2_set_long_hex() {
    let mut ini = SimpleIni::new(false, true, false).expect("create should succeed");
    ini.set_long_ex("nums", "hexval", 255, true, false).expect("set_long_ex hex should succeed");
    let (val, _) = ini.get_long("nums", "hexval", 0);
    assert_eq!(val, 255, "hex roundtrip: expected 255, got {val}");
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-2; target: numeric; path: get_all_values with multi_key.
#[test]
fn test_smoke_ffi2_get_all_values() {
    let mut ini = SimpleIni::new(false, true, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("first")).expect("set_value 1 should succeed");
    ini.set_value("s", Some("k"), Some("second")).expect("set_value 2 should succeed");
    let values = ini.get_all_values("s", "k").expect("get_all_values should succeed");
    assert!(values.contains(&"first".to_string()));
    assert!(values.contains(&"second".to_string()));
    assert_eq!(values.len(), 2);
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-2; target: numeric; path: get_section returns key-value pairs.
#[test]
fn test_smoke_ffi2_get_section() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.load_data("[s]\nka=va\nkb=vb\n").expect("load_data should succeed");
    let entries = ini.get_section("s").expect("get_section should succeed");
    assert!(entries.contains(&("ka".to_string(), "va".to_string())));
    assert!(entries.contains(&("kb".to_string(), "vb".to_string())));
    assert_eq!(entries.len(), 2);
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-2; target: numeric; path: get_section for missing section returns empty.
#[test]
fn test_smoke_ffi2_get_section_missing() {
    let ini = SimpleIni::new(false, false, false).expect("create should succeed");
    let entries = ini.get_section("nosuch").expect("get_section should succeed");
    assert!(entries.is_empty());
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-2; target: numeric; path: delete_value removes specific value.
#[test]
fn test_smoke_ffi2_delete_value() {
    let mut ini = SimpleIni::new(false, true, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("first")).expect("set_value 1 should succeed");
    ini.set_value("s", Some("k"), Some("second")).expect("set_value 2 should succeed");
    let removed = ini.delete_value("s", "k", "first", false);
    assert!(removed);
    let values = ini.get_all_values("s", "k").expect("get_all_values should succeed");
    assert_eq!(values, vec!["second"]);
    let not_found = ini.delete_value("s", "k", "nonexistent", false);
    assert!(!not_found);
}

// ---- ffi-3: Converter, UTF-8 BOM, CSimpleIniCaseA ----

use simpleini_sys::{SimpleIniCase, utf8_signature};

// Smoke source: spec-origin SimpleIni.spec.md@ffi-3; target: converter; path: convert_to_store roundtrip.
#[test]
fn test_smoke_ffi3_convert_to_store() {
    let ini = SimpleIni::new(true, false, false).expect("create should succeed");
    let converted = ini.convert_to_store("Hello").expect("convert_to_store should succeed");
    assert_eq!(converted, "Hello");
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-3; target: converter; path: convert_to_store UTF-8.
#[test]
fn test_smoke_ffi3_convert_to_store_utf8() {
    let ini = SimpleIni::new(true, false, false).expect("create should succeed");
    let converted = ini.convert_to_store("カタカナ").expect("convert_to_store should succeed");
    assert!(converted.contains("カタカナ"));
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-3; target: utf8_signature; path: get constant value.
#[test]
fn test_smoke_ffi3_utf8_signature() {
    let sig = utf8_signature();
    assert_eq!(sig, "\u{FEFF}");
    assert_eq!(sig.len(), 3);
    assert_eq!(sig.as_bytes(), &[0xEF, 0xBB, 0xBF]);
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-3; target: case; path: case-sensitive create/destroy.
#[test]
fn test_smoke_ffi3_case_create_destroy() {
    let ini = SimpleIniCase::new(true, false, false).expect("case create should succeed");
    drop(ini);
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-3; target: case; path: case-sensitive sections treated as different.
#[test]
fn test_smoke_ffi3_case_sensitive_sections() {
    let mut ini = SimpleIniCase::new(true, false, false).expect("case create should succeed");
    ini.load_data("[Section]\na=1\n[section]\nb=2\n").expect("load_data should succeed");
    assert!(ini.section_exists("Section"));
    assert!(ini.section_exists("section"));
    let (val_a, _) = ini.get_value("Section", "a").expect("get_value should find a");
    assert_eq!(val_a, "1");
    let (val_b, _) = ini.get_value("section", "b").expect("get_value should find b");
    assert_eq!(val_b, "2");
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-3; target: case; path: case-sensitive key treated as different.
#[test]
fn test_smoke_ffi3_case_sensitive_keys() {
    let mut ini = SimpleIniCase::new(true, false, false).expect("case create should succeed");
    ini.load_data("[s]\nKey=upper\nkey=lower\n").expect("load_data should succeed");
    let (val_upper, _) = ini.get_value("s", "Key").expect("get_value should find Key");
    assert_eq!(val_upper, "upper");
    let (val_lower, _) = ini.get_value("s", "key").expect("get_value should find key");
    assert_eq!(val_lower, "lower");
}

// ---- ffi-4: FILE*, istream/ostream, OutputWriter callback ----

// Smoke source: spec-origin SimpleIni.spec.md@ffi-4; target: file_fp; path: load_file_fp success.
// Expected: loading tests.ini via FILE* returns known value "value1".
#[test]
fn test_smoke_ffi4_load_file_fp() {
    let mut ini = SimpleIni::new(true, false, false).expect("create should succeed");
    ini.load_file_fp("../simpleini/tests/tests.ini").expect("load_file_fp should succeed");
    let (val, _) = ini.get_value("section1", "key1").expect("get_value should return Some");
    assert_eq!(val, "value1");
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-4; target: file_fp; path: load_file_fp error.
// Expected: loading a nonexistent file returns FILE error.
#[test]
fn test_smoke_ffi4_load_file_fp_error() {
    let mut ini = SimpleIni::new(true, false, false).expect("create should succeed");
    let err = ini.load_file_fp("/nonexistent/path/file.ini").unwrap_err();
    assert!(err.code < 0, "expected negative error code, got {}", err.code);
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-4; target: file_fp; path: save_file_fp + load_file_fp roundtrip.
// Expected: save to temp file via FILE*, reload via FILE*, verify content.
#[test]
fn test_smoke_ffi4_save_file_fp_roundtrip() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("v")).expect("set_value should succeed");
    ini.save_file_fp("/tmp/simpleini_smoke_ffi4.ini", false).expect("save_file_fp should succeed");

    let mut loaded = SimpleIni::new(false, false, false).expect("create should succeed");
    loaded.load_file_fp("/tmp/simpleini_smoke_ffi4.ini").expect("load_file_fp should succeed");
    let (val, _) = loaded.get_value("s", "k").expect("get_value should return Some");
    assert_eq!(val, "v");
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-4; target: istream; path: load_data_istream_file success.
// Expected: loading tests.ini via ifstream returns known value "value1".
#[test]
#[cfg(feature = "iostream")]
fn test_smoke_ffi4_load_data_istream_file() {
    let mut ini = SimpleIni::new(true, false, false).expect("create should succeed");
    ini.load_data_istream_file("../simpleini/tests/tests.ini").expect("load_data_istream_file should succeed");
    let (val, _) = ini.get_value("section1", "key1").expect("get_value should return Some");
    assert_eq!(val, "value1");
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-4; target: ostream; path: save_ostream_file + load roundtrip.
// Expected: save to temp file via ofstream, reload, verify content.
#[test]
#[cfg(feature = "iostream")]
fn test_smoke_ffi4_save_ostream_file_roundtrip() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("v")).expect("set_value should succeed");
    ini.save_ostream_file("/tmp/simpleini_smoke_ffi4_ostream.ini", false).expect("save_ostream_file should succeed");

    let mut loaded = SimpleIni::new(false, false, false).expect("create should succeed");
    loaded.load_data_istream_file("/tmp/simpleini_smoke_ffi4_ostream.ini").expect("load_data_istream_file should succeed");
    let (val, _) = loaded.get_value("s", "k").expect("get_value should return Some");
    assert_eq!(val, "v");
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-4; target: output_writer; path: save_output_writer produces INI content.
// Expected: callback receives INI-formatted output containing section/key/value.
#[test]
fn test_smoke_ffi4_save_output_writer() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("v")).expect("set_value should succeed");
    let output = ini.save_output_writer(false).expect("save_output_writer should succeed");
    assert!(output.contains("[s]"), "expected [s] in output, got: {}", output);
    assert!(output.contains("k = v"), "expected k = v in output, got: {}", output);
}

// Smoke source: spec-origin SimpleIni.spec.md@ffi-4; target: output_writer; path: save_output_writer with UTF-8 signature.
// Expected: output starts with UTF-8 BOM when add_signature is true.
#[test]
fn test_smoke_ffi4_save_output_writer_utf8_sig() {
    let mut ini = SimpleIni::new(true, false, false).expect("create should succeed");
    ini.set_value("s", Some("k"), Some("v")).expect("set_value should succeed");
    let output = ini.save_output_writer(true).expect("save_output_writer should succeed");
    let sig = utf8_signature();
    assert!(output.starts_with(sig), "expected output to start with UTF-8 BOM");
    assert!(output.contains("[s]"));
}

// Smoke source: translation-origin translate:tests/ts-snippets.cpp@ffi-1; target: set_value_nullable; path: create empty section via set_value with None key/value.
// Mirrors C++ test: CSimpleIniA::SetValue("section1", nullptr, nullptr).
#[test]
fn test_smoke_translate_ts_snippets_set_value_null() {
    let mut ini = SimpleIni::new(false, false, false).expect("create should succeed");
    ini.set_value("section1", None, None).expect("set_value with nullptr key/value should succeed");
    assert!(ini.section_exists("section1"), "section1 should exist after SetValue with nullptr");
}

// Smoke source: convert-generic; target: SimpleIniW; path: basic create/load/get_value.
#[test]
#[cfg(feature = "convert-generic")]
fn test_smoke_w_create_load_get_value() {
    let mut ini = SimpleIniW::new(true, false, false).expect("create W should succeed");
    ini.load_data("[section1]\nkey1=value1\n").expect("load_data W should succeed");
    let (val, _) = ini.get_value("section1", "key1").expect("get_value should return Some");
    assert_eq!(val, "value1");
}

// Smoke: SimpleIniW with Unicode section/key names.
#[test]
#[cfg(feature = "convert-generic")]
fn test_smoke_w_unicode_section_key() {
    let mut ini = SimpleIniW::new(true, false, false).expect("create W should succeed");
    ini.load_data("[\u{30c6}\u{30b9}\u{30c8}2]\n\u{30c6}\u{30b9}\u{30c8}=\u{30c6}\u{30b9}\u{30c8}2\n").expect("load_data W should succeed");
    let (val, _) = ini.get_value("\u{30c6}\u{30b9}\u{30c8}2", "\u{30c6}\u{30b9}\u{30c8}").expect("get_value should return Some");
    assert_eq!(val, "\u{30c6}\u{30b9}\u{30c8}2");
}

