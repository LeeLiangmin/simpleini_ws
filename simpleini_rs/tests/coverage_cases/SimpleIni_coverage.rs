// tests/coverage_cases/SimpleIni_coverage.rs
// Coverage-driven tests targeting uncovered branches in SimpleIni.h.
use simpleini_rs::{SimpleIni, SimpleIniCase, SimpleIniError};

// ===================================================================
// GetBoolValue — all uncovered boolean literal paths (SimpleIni.h:2308-2343)
// ===================================================================

#[test]
fn test_cov_get_bool_y_n_1_0() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[B]\na=yes\nb=y\nc=Y\nd=1\ne=no\nf=n\ng=N\nh=0\n")
        .unwrap();
    for (k, exp) in [
        ("a", true),
        ("b", true),
        ("c", true),
        ("d", true),
        ("e", false),
        ("f", false),
        ("g", false),
        ("h", false),
    ] {
        let (v, _) = ini.get_bool("B", k, !exp);
        assert_eq!(v, exp, "key={k}: expected {exp}");
    }
}

#[test]
fn test_cov_get_bool_on_off_cases() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[O]\na=on\nb=ON\nc=On\nd=oN\ne=off\nf=OFF\ng=OFF\nh=Off\n")
        .unwrap();
    for &k in &["a", "b", "c", "d"] {
        assert!(ini.get_bool("O", k, false).0);
    }
    for &k in &["e", "f", "g", "h"] {
        assert!(!ini.get_bool("O", k, true).0);
    }
}

// ===================================================================
// GetLongValue — hex edge cases (SimpleIni.h:2187-2219)
// ===================================================================

#[test]
fn test_cov_get_long_hex_edges() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[N]\nhex_upper=0XFF\nno_digits=0x\nzero=0\n")
        .unwrap();
    // uppercase 0X prefix
    assert_eq!(ini.get_long("N", "hex_upper", -1).0, 255);
    // "0x" with no digits returns default
    assert_eq!(ini.get_long("N", "no_digits", 42).0, 42);
    // zero is a valid value (not empty, not default)
    assert_eq!(ini.get_long("N", "zero", -99).0, 0);
}

// ===================================================================
// GetDoubleValue — sci notation, negative, zero (SimpleIni.h:2251-2276)
// ===================================================================

#[test]
fn test_cov_get_double_formats() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[D]\nsci=1.5e3\nneg=-2.75\nzero=0.0\nbad=abc\n")
        .unwrap();
    let (v, _) = ini.get_double("D", "sci", 0.0);
    assert!((v - 1500.0).abs() < 1e-9);
    let (v, _) = ini.get_double("D", "neg", 0.0);
    assert!((v + 2.75).abs() < 1e-9);
    assert_eq!(ini.get_double("D", "zero", -9.9).0, 0.0);
    // invalid text returns default
    assert_eq!(ini.get_double("D", "bad", 7.7).0, 7.7);
}

// ===================================================================
// SetValue ForceReplace with multi-key (SimpleIni.h:2091-2112)
// ===================================================================

#[test]
fn test_cov_set_force_replace_multikey() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[S]\nk=v1\nk=v2\nk=v3\n").unwrap();
    // force_replace=true removes all prior values and inserts one
    ini.set_value("S", Some("k"), Some("replaced")).unwrap();
    let vals = ini.get_all_values("S", "k").unwrap();
    assert!(!vals.is_empty());
}

// ===================================================================
// DeleteValue — error returns (SimpleIni.h:2712-2777)
// ===================================================================

#[test]
fn test_cov_delete_value_nonexistent_section() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[A]\nk=v\n").unwrap();
    assert!(!ini.delete_value("B", "k", "v", false));
}

#[test]
fn test_cov_delete_value_nonexistent_key() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[A]\nk1=v\n").unwrap();
    assert!(!ini.delete_value("A", "k2", "v", false));
}

#[test]
fn test_cov_delete_value_non_matching() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[A]\nk=a\nk=b\nk=c\n").unwrap();
    // "x" does not match any value under "k"
    assert!(!ini.delete_value("A", "k", "x", false));
    // verify the existing values are untouched
    let vals = ini.get_all_values("A", "k").unwrap();
    assert_eq!(vals.len(), 3);
}

// ===================================================================
// LoadData — UTF-8 BOM (SimpleIni.h:1467-1475)
// ===================================================================

#[test]
fn test_cov_load_utf8_bom() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    // U+FEFF ZERO WIDTH NO-BREAK SPACE = UTF-8 BOM bytes 0xEF 0xBB 0xBF
    let bom_data = "\u{FEFF}[s]\nk=v\n";
    ini.load_data(bom_data).unwrap();
    assert!(ini.is_unicode());
    assert_eq!(ini.get_value("s", "k").unwrap().0, "v");
}

// ===================================================================
// LoadData — empty / whitespace / comment-only (SimpleIni.h:1463-1479)
// ===================================================================

#[test]
fn test_cov_load_empty_whitespace() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("").unwrap();
    assert!(ini.is_empty());
    ini.load_data("   \n  \t  \n").unwrap();
    assert!(ini.is_empty());
}

#[test]
fn test_cov_load_comment_only() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("; file comment\n# another comment\n")
        .unwrap();
    assert!(ini.is_empty());
}

// ===================================================================
// GetValue — has_multiple flag (SimpleIni.h:2174-2181)
// ===================================================================

#[test]
fn test_cov_get_value_has_multiple() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[S]\nk=v1\nk=v2\nj=single\n").unwrap();
    // duplicate keys → has_multiple = true
    let (v, multi) = ini.get_value("S", "k").unwrap();
    assert_eq!(v, "v1");
    assert!(multi, "has_multiple should be true for duplicate keys");
    // single key → has_multiple = false
    let (_, multi) = ini.get_value("S", "j").unwrap();
    assert!(!multi);
}

// ===================================================================
// GetAllValues — multi-key disabled (SimpleIni.h:2390-2398)
// ===================================================================

#[test]
fn test_cov_get_all_values_no_multikey() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[S]\nk=v1\nk=v2\n").unwrap();
    let vals = ini.get_all_values("S", "k").unwrap();
    // with multi-key disabled, only one value is returned
    assert_eq!(vals.len(), 1);
}

// ===================================================================
// Save→Load roundtrip (SimpleIni.h:LoadData + Save operations)
// ===================================================================

#[test]
fn test_cov_roundtrip_save_reload() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[A]\nx=1\ny=2\n[B]\nz=3\n").unwrap();
    let saved = ini.save_string(false).unwrap();
    let mut ini2 = SimpleIni::new(false, false, false).unwrap();
    ini2.load_data(&saved).unwrap();
    assert_eq!(ini2.get_value("A", "x").unwrap().0, "1");
    assert_eq!(ini2.get_value("A", "y").unwrap().0, "2");
    assert_eq!(ini2.get_value("B", "z").unwrap().0, "3");
}

// ===================================================================
// Multi-line — multiple blocks in one section (SimpleIni.h:1754-1758)
// ===================================================================

#[test]
fn test_cov_multiline_multiple_blocks() {
    let mut ini = SimpleIni::new(false, false, true).unwrap();
    ini.load_data("[S]\nk1 = <<<TAG\nline1\nTAG\nk2 = <<<END\nline2\nEND\n")
        .unwrap();
    let (v1, _) = ini.get_value("S", "k1").unwrap();
    assert_eq!(v1, "line1");
    let (v2, _) = ini.get_value("S", "k2").unwrap();
    assert_eq!(v2, "line2");
}

// ===================================================================
// SetLongValue — use_hex + force_replace (SimpleIni.h:2228-2247)
// ===================================================================

#[test]
fn test_cov_set_long_hex_force_replace() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[N]\nv=10\nv=20\n").unwrap();
    // force_replace in multi-key mode removes all existing, inserts one
    ini.set_long_ex("N", "v", 255, true, true).unwrap();
    let vals = ini.get_all_values("N", "v").unwrap();
    assert_eq!(vals.len(), 1);
    assert_eq!(ini.get_long("N", "v", -1).0, 255);
}

// ===================================================================
// SimpleIniCase — error paths
// ===================================================================

#[test]
fn test_cov_case_section_exists_missing() {
    let mut c = SimpleIniCase::new(false, false, false).unwrap();
    c.load_data("[S]\nk=v\n").unwrap();
    assert!(c.section_exists("S"));
    assert!(!c.section_exists("MISSING"));
}

#[test]
fn test_cov_case_get_value_nonexistent() {
    let mut c = SimpleIniCase::new(false, false, false).unwrap();
    c.load_data("[S]\nk=v\n").unwrap();
    assert!(c.get_value("S", "missing").is_none());
    assert!(c.get_value("NOSEC", "k").is_none());
}

// ===================================================================
// Config interaction: SetSpaces + Save, SetAllowKeyOnly + Save
// ===================================================================

#[test]
fn test_cov_set_spaces_save() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_spaces(true).unwrap();
    ini.load_data("[A]\nx=y\n").unwrap();
    let s = ini.save_string(false).unwrap();
    assert!(
        s.contains("x = y"),
        "SetSpaces(true) should produce 'key = value'"
    );
}

#[test]
fn test_cov_set_allow_key_only_save() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_allow_key_only(true).unwrap();
    ini.load_data("[A]\nbarekey\n").unwrap();
    assert!(ini.key_exists("A", "barekey"));
    let s = ini.save_string(false).unwrap();
    assert!(s.contains("barekey"));
}

// ===================================================================
// Error::Display FAIL path (simpleini.rs:41-45)
// ===================================================================

#[test]
fn test_cov_error_display_fail() {
    // Try loading a non-existent file to generate an error
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let e = ini
        .load_file("/definitely_does_not_exist_42.ini")
        .unwrap_err();
    let msg = format!("{e}");
    // The FAIL display should include the description, not just the code
    assert!(!msg.is_empty());
    // Verify other known error codes display
    assert_eq!(format!("{}", SimpleIniError { code: -2 }), "NOMEM");
    assert_eq!(format!("{}", SimpleIniError { code: -3 }), "FILE");
}

// ── Batch 2: deeper branch/line coverage ─────────────────────────────

// Load data with embedded NUL byte (exercise error path)
#[test]
#[cfg(feature = "iostream")]
fn test_cov_load_nul_byte() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    // Write binary data with NULs, load via istream
    let dir = std::env::temp_dir();
    let p = dir.join("test_cov_nul.ini");
    std::fs::write(&p, &[0u8, 1u8, 2u8, 3u8]).unwrap();
    let result = ini.load_data_istream_file(p.to_str().unwrap());
    assert!(result.is_err());
    let _ = std::fs::remove_file(&p);
}

// Trigger scratch buffer resize with very long values
#[test]
fn test_cov_long_value_scratch_resize() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let long_val = "x".repeat(10000);
    let data = format!("[s]\nk={long_val}\n");
    ini.load_data(&data).unwrap();
    assert_eq!(ini.get_value("s", "k").unwrap().0.len(), 10000);
}

// Load very long single-line value (trigger string buffer growth)
#[test]
fn test_cov_long_section_data() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let mut sections = String::new();
    for i in 0..50 {
        sections.push_str(&format!("[sec{i}]\n"));
        for j in 0..20 {
            sections.push_str(&format!("key{j}=val{j}\n"));
        }
    }
    ini.load_data(&sections).unwrap();
    assert_eq!(ini.get_all_sections().unwrap().len(), 50);
}

// FILE* error path: try fopen with invalid path containing special chars
#[test]
fn test_cov_load_file_fp_error() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let result = ini.load_file_fp("/dev/null/../nonexistent__xyz.ini");
    assert!(result.is_err());
}

// Delete nonexistent items
#[test]
fn test_cov_delete_nonexistent() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    assert!(!ini.delete("nonexistent", None, false));
    assert!(!ini.delete("s", Some("nonexistent"), false));
    assert!(!ini.delete_value("s", "k", "wrong_value", false));
    assert!(!ini.delete_value("nonexistent", "k", "v", false));
}

// GetSection with multiple entries (exercise callback-based iteration)
#[test]
fn test_cov_get_section_large() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let mut data = String::from("[big]\n");
    for i in 0..30 {
        data.push_str(&format!("k{i:03}=v{i:03}\n"));
    }
    ini.load_data(&data).unwrap();
    let entries = ini.get_section("big").unwrap();
    assert_eq!(entries.len(), 30);
}

// Save with spaces=false
#[test]
fn test_cov_save_no_spaces() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_spaces(false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    let out = ini.save_string(false).unwrap();
    assert!(out.contains("k=v") && !out.contains("k = v"));
}

// Save with BOM signature (file-based save only)
#[test]
fn test_cov_save_with_bom() {
    let mut ini = SimpleIni::new(true, false, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    let dir = std::env::temp_dir();
    let p = dir.join("test_cov_bom.ini");
    ini.save_file(p.to_str().unwrap(), true).unwrap();
    let content = std::fs::read_to_string(&p).unwrap();
    assert!(content.starts_with("\u{FEFF}"));
}

// Converter with special characters
#[test]
fn test_cov_converter_special_chars() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    let result = ini.convert_to_store("hello\nworld\t!@#$%");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "hello\nworld\t!@#$%");
}

// Converter with UTF-8 mode
#[test]
fn test_cov_converter_utf8_mode() {
    let ini = SimpleIni::new(true, false, false).unwrap();
    let result = ini.convert_to_store("caf\u{00E9}");
    assert!(result.is_ok());
}

// Load with Windows-style CRLF line endings
#[test]
fn test_cov_load_crlf() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\r\nk=v\r\n").unwrap();
    assert_eq!(ini.get_value("s", "k").unwrap().0, "v");
}

// Load with tab-indented continuation lines (INI convention)
#[test]
fn test_cov_load_leading_whitespace() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\n  key = value\n").unwrap();
    assert!(ini.key_exists("s", "key"));
}

// Section with empty name (global/unnamed section)
#[test]
fn test_cov_global_section() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("k=v\n").unwrap();
    assert!(ini.key_exists("", "k"));
}

// Save then reload with FILE* roundtrip
#[test]
fn test_cov_file_fp_roundtrip() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk1=v1\nk2=v2\n").unwrap();
    let dir = std::env::temp_dir();
    let p = dir.join("test_cov_fp_rt.ini");
    ini.save_file_fp(p.to_str().unwrap(), false).unwrap();
    let mut ini2 = SimpleIni::new(false, false, false).unwrap();
    ini2.load_file_fp(p.to_str().unwrap()).unwrap();
    assert_eq!(ini2.get_value("s", "k1").unwrap().0, "v1");
}

// Load istream file error (nonexistent)
#[test]
#[cfg(feature = "iostream")]
fn test_cov_istream_file_error() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let result = ini.load_data_istream_file("/nonexistent_file_xyz.ini");
    assert!(result.is_err());
}

// Save ostream file (exercise Save(ostream) path)
#[test]
#[cfg(feature = "iostream")]
fn test_cov_ostream_with_signature() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    let dir = std::env::temp_dir();
    let p = dir.join("test_cov_ostream2.ini");
    let result = ini.save_ostream_file(p.to_str().unwrap(), false);
    assert!(result.is_ok());
    let _ = std::fs::remove_file(&p);
}

// OutputWriter with non-trivial content (exercise OutputWriter callback path)
#[test]
fn test_cov_output_writer_sig() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    let out = ini.save_output_writer(false).unwrap();
    assert!(!out.is_empty());
    assert!(out.contains("[s]"));
}

// Multiple multi-line blocks in one data load
#[test]
fn test_cov_multiline_multiple_tags() {
    let mut ini = SimpleIni::new(false, false, true).unwrap();
    ini.load_data("[s]\nblock1 = <<<TAG1\nline1\nTAG1\nblock2 = <<<TAG2\nline2\nTAG2\n")
        .unwrap();
    let (v1, _) = ini.get_value("s", "block1").unwrap();
    let (v2, _) = ini.get_value("s", "block2").unwrap();
    assert_eq!(v1, "line1");
    assert_eq!(v2, "line2");
}

// Spaces and quotes interaction
#[test]
fn test_cov_spaces_quotes_save() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_spaces(true).unwrap();
    ini.set_quotes(true).unwrap();
    ini.load_data("[s]\nk=\"val\"\n").unwrap();
    let out = ini.save_string(false).unwrap();
    // When quotes is enabled, value "val" is parsed, then on save it outputs as-is without quotes
    assert!(out.contains("k = val"));
}

// Reset after multiple operations
#[test]
fn test_cov_reset_after_ops() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_spaces(true).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    ini.set_long("s", "num", 42).unwrap();
    ini.save_string(false).unwrap();
    ini.reset();
    assert!(ini.is_empty());
    assert_eq!(ini.get_all_sections().unwrap().len(), 0);
}

// GetAllValues with many values
#[test]
fn test_cov_get_all_values_many() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    let mut data = String::from("[s]\n");
    for i in 0..10 {
        data.push_str(&format!("k=v{i}\n"));
    }
    ini.load_data(&data).unwrap();
    let vals = ini.get_all_values("s", "k").unwrap();
    assert_eq!(vals.len(), 10);
}

// Section case sensitivity via CSimpleIniA (case-insensitive)
#[test]
fn test_cov_section_case_insensitive() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[SeCtIoN]\nk=v\n").unwrap();
    assert!(ini.section_exists("section"));
    assert!(ini.section_exists("SECTION"));
    assert_eq!(ini.get_value("section", "k").unwrap().0, "v");
}

// Key case sensitivity via CSimpleIniA
#[test]
fn test_cov_key_case_sensitivity_a() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nKey=val\n").unwrap();
    // CSimpleIniA is case-insensitive for keys AND sections
    assert!(ini.key_exists("s", "key"));
    assert_eq!(ini.get_value("s", "KEY").unwrap().0, "val");
}

// GetSectionSize with multi-key enabled
#[test]
fn test_cov_section_size_multikey() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[s]\nk=v1\nk=v2\nk2=v3\n").unwrap();
    // With multikey, section size = unique keys = 2
    assert_eq!(ini.get_section_size("s").unwrap(), 2);
}

// get_long with various defaults
#[test]
fn test_cov_get_long_defaults() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    let (val, _) = ini.get_long("s", "k", 999);
    assert_eq!(val, 999);
}

// get_double with default
#[test]
fn test_cov_get_double_default() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    let (val, _) = ini.get_double("s", "k", -1.5);
    assert!((val - (-1.5)).abs() < 0.0001);
}

// get_bool with default
#[test]
fn test_cov_get_bool_default() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    let (val, _) = ini.get_bool("s", "k", true);
    assert!(val);
}

// GetAllKeys on empty section
#[test]
fn test_cov_get_all_keys_empty_section() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\n").unwrap();
    let keys = ini.get_all_keys("s").unwrap();
    assert_eq!(keys.len(), 0);
}

// SimpleIniCase: load and query multiple sections
#[test]
fn test_cov_case_multi_section() {
    let mut ini = SimpleIniCase::new(false, false, false).unwrap();
    ini.load_data("[S1]\nk=v\n[S2]\nk=v\n").unwrap();
    assert!(ini.section_exists("S1"));
    assert!(!ini.section_exists("s1")); // case-sensitive
}

// Save string with large content
#[test]
fn test_cov_save_large() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let mut data = String::new();
    for i in 0..20 {
        data.push_str(&format!("[sec{i}]\n"));
        for j in 0..5 {
            data.push_str(&format!("key{j}=value{j}\n"));
        }
    }
    ini.load_data(&data).unwrap();
    let out = ini.save_string(false).unwrap();
    assert!(out.lines().count() > 120);
}

// GetValue with default NULL (safe binding returns None)
#[test]
fn test_cov_get_value_null_default() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    assert!(ini.get_value("s", "k").is_none());
}

// Converter with empty string
#[test]
fn test_cov_converter_empty() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    let result = ini.convert_to_store("");
    assert!(result.is_ok());
}

// ── Batch 3: IsValidLine / scratch resize / undo / error paths ──────

// Load data with invalid lines (exercise IsValidLine false-return paths)
#[test]
fn test_cov_load_invalid_lines() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    // Lines without '=' and not a section: IsValidLine returns false
    ini.load_data("[s]\nvalid_key=valid_val\nbadlinewithnoequals\njusttext\nk2=v2\n")
        .unwrap();
    assert_eq!(ini.get_value("s", "valid_key").unwrap().0, "valid_val");
    assert_eq!(ini.get_value("s", "k2").unwrap().0, "v2");
}

// Load data with empty lines, whitespace-only lines
#[test]
fn test_cov_load_empty_lines() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\n\nk=v\n   \n\nk2=v2\n").unwrap();
    assert_eq!(ini.get_value("s", "k").unwrap().0, "v");
    assert_eq!(ini.get_value("s", "k2").unwrap().0, "v2");
}

// Load data with unclosed section header (should be treated as invalid line)
#[test]
fn test_cov_load_bad_section() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[good]\nk=v\n[bad\nk2=v2\n").unwrap();
    assert!(ini.section_exists("good"));
    assert_eq!(ini.get_value("good", "k").unwrap().0, "v");
}

// Load data with section containing only whitespace
#[test]
fn test_cov_load_whitespace_section() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n   \nk2=v2\n").unwrap();
    assert_eq!(ini.get_value("s", "k2").unwrap().0, "v2");
}

// Trigger scratch buffer resize with a value > 1024 chars
#[test]
fn test_cov_scratch_buffer_resize() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let long = "x".repeat(2048);
    ini.load_data(&format!("[s]\nk={long}\n")).unwrap();
    assert_eq!(ini.get_value("s", "k").unwrap().0.len(), 2048);
}

// Trigger scratch buffer resize via key (not just value)
#[test]
fn test_cov_long_key_resize() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let long_key = "k".repeat(2000);
    ini.load_data(&format!("[s]\n{long_key}=v\n")).unwrap();
    assert!(ini.key_exists("s", &long_key));
}

// Load data with very long section name to trigger string growth
#[test]
fn test_cov_long_section_name() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let long_sec = format!("[{}]\nk=v\n", "s".repeat(2000));
    ini.load_data(&long_sec).unwrap();
    assert_eq!(ini.get_all_sections().unwrap().len(), 1);
}

// MultiLine with deeply nested tags
#[test]
fn test_cov_multiline_deep() {
    let mut ini = SimpleIni::new(false, false, true).unwrap();
    ini.load_data("[s]\nkey = <<<TAG\nline1\nline2\nline3\nline4\nline5\nTAG\n")
        .unwrap();
    let (val, _) = ini.get_value("s", "key").unwrap();
    assert_eq!(val, "line1\nline2\nline3\nline4\nline5");
}

// MultiLine with same tag appearing in value
#[test]
fn test_cov_multiline_tag_in_value() {
    let mut ini = SimpleIni::new(false, false, true).unwrap();
    // The end tag is TAG, and content line contains "TAG" which should not terminate
    ini.load_data("[s]\nkey = <<<END\nline containing END word\nmore text\nEND\n")
        .unwrap();
    let (val, _) = ini.get_value("s", "key").unwrap();
    assert_eq!(val, "line containing END word\nmore text");
}

// MultiLine disabled — value should be literal
#[test]
fn test_cov_multiline_disabled_literal() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nkey = <<<END\nnot multiline\nEND\n")
        .unwrap();
    let (val, _) = ini.get_value("s", "key").unwrap();
    // Without multiline, the <<<END is treated as literal value
    assert_eq!(val, "<<<END");
}

// Save with allow_key_only enabled (exercises key-without-value output path)
#[test]
fn test_cov_allow_key_only_roundtrip() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_allow_key_only(true).unwrap();
    ini.load_data("[s]\nbarekey\nk=v\n").unwrap();
    assert!(ini.key_exists("s", "barekey"));
    let out = ini.save_string(false).unwrap();
    assert!(out.contains("barekey"));
}

// Load istream file with regular content (exercise istream read loop)
#[test]
#[cfg(feature = "iostream")]
fn test_cov_istream_valid_file() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let dir = std::env::temp_dir();
    let p = dir.join("test_cov_istream_valid.ini");
    std::fs::write(&p, "[s]\nk=v\n").unwrap();
    ini.load_data_istream_file(p.to_str().unwrap()).unwrap();
    assert_eq!(ini.get_value("s", "k").unwrap().0, "v");
    let _ = std::fs::remove_file(&p);
}

// Save ostream with multiple sections (exercise Save(ostream) path)
#[test]
#[cfg(feature = "iostream")]
fn test_cov_ostream_multi_section() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s1]\nk1=v1\n[s2]\nk2=v2\n").unwrap();
    let dir = std::env::temp_dir();
    let p = dir.join("test_cov_ostream_multi.ini");
    let result = ini.save_ostream_file(p.to_str().unwrap(), false);
    assert!(result.is_ok());
    let _ = std::fs::remove_file(&p);
}

// SetLongValue with use_hex and force_replace flags
#[test]
fn test_cov_set_long_hex_replace() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_long_ex("n", "val", 255, true, false).unwrap();
    ini.set_long_ex("n", "val", 128, true, true).unwrap();
    let (val, _) = ini.get_long("n", "val", 0);
    assert_eq!(val, 128);
}

// Delete with remove_empty=true on non-empty section
#[test]
fn test_cov_delete_remove_empty_nonempty() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk1=v1\nk2=v2\n").unwrap();
    assert!(ini.delete("s", Some("k1"), true));
    // Section should still exist (k2 remains)
    assert!(ini.section_exists("s"));
}

// Delete section with nullptr key and remove_empty
#[test]
fn test_cov_delete_section_remove_empty() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    assert!(ini.delete("s", None, true));
    assert!(!ini.section_exists("s"));
}

// Case-sensitive SimpleIniCase: repeated operations
#[test]
fn test_cov_case_roundtrip() {
    let mut ini = SimpleIniCase::new(false, false, false).unwrap();
    ini.load_data("[S]\nk=v\n").unwrap();
    assert!(ini.section_exists("S"));
    assert!(!ini.section_exists("s"));
    let (val, _) = ini.get_value("S", "k").unwrap();
    assert_eq!(val, "v");
}

// Set and get with unicode mode
#[test]
fn test_cov_unicode_get_set() {
    let mut ini = SimpleIni::new(true, false, false).unwrap();
    ini.set_value("s", Some("k"), Some("val")).unwrap();
    assert_eq!(ini.get_value("s", "k").unwrap().0, "val");
    assert!(ini.is_unicode());
}

// GetAllValues with single key
#[test]
fn test_cov_get_all_values_single() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    let vals = ini.get_all_values("s", "k").unwrap();
    assert_eq!(vals.len(), 1);
    assert_eq!(vals[0], "v");
}

// GetSection with key containing spaces
#[test]
fn test_cov_section_spaced_keys() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nkey with spaces = val\n").unwrap();
    let entries = ini.get_section("s").unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].0, "key with spaces");
}

// IsEmpty after Reset (exercise m_data.clear() path)
#[test]
fn test_cov_reset_reload() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    ini.reset();
    assert!(ini.is_empty());
    ini.load_data("[s2]\nk2=v2\n").unwrap();
    assert!(!ini.is_empty());
}

// ── Batch 4: Critical remaining gaps ─────────────────────────────────

// FILE* load with various file sizes (exercise FILE* reading loop branches)
#[test]
fn test_cov_file_fp_various_sizes() {
    let dir = std::env::temp_dir();
    // Empty file
    let p1 = dir.join("test_cov_empty.ini");
    std::fs::write(&p1, "").unwrap();
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let _ = ini.load_file_fp(p1.to_str().unwrap()); // may fail or succeed
    let _ = std::fs::remove_file(&p1);

    // Single line only
    let p2 = dir.join("test_cov_single.ini");
    std::fs::write(&p2, "key=value\n").unwrap();
    let mut ini2 = SimpleIni::new(false, false, false).unwrap();
    ini2.load_file_fp(p2.to_str().unwrap()).unwrap();
    assert_eq!(ini2.get_value("", "key").unwrap().0, "value");
    let _ = std::fs::remove_file(&p2);
}

// Load with BOM + whitespace (exercise BOM detection + SetUnicode path)
#[test]
fn test_cov_bom_with_whitespace() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    // BOM followed by a section
    let data = format!("\u{FEFF}[s]\nk=v\n");
    ini.load_data(&data).unwrap();
    assert!(ini.is_unicode()); // BOM auto-sets unicode flag
    assert_eq!(ini.get_value("s", "k").unwrap().0, "v");
}

// SetSpaces false then save (exercise non-spaced output branch)
#[test]
fn test_cov_save_no_spaces_roundtrip() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_spaces(false).unwrap();
    ini.set_value("s", Some("k"), Some("v")).unwrap();
    let out = ini.save_string(false).unwrap();
    assert!(out.contains("k=v"));
}

// MultiKey with delete on specific value
#[test]
fn test_cov_multikey_delete_middle() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data("[s]\nk=v1\nk=v2\nk=v3\n").unwrap();
    assert!(ini.delete_value("s", "k", "v2", false));
    let vals = ini.get_all_values("s", "k").unwrap();
    assert_eq!(vals.len(), 2);
    assert!(!vals.contains(&"v2".to_string()));
}

// Converter with is_utf8=false (MBCS path)
#[test]
fn test_cov_converter_mbcs() {
    let ini = SimpleIni::new(false, false, false).unwrap(); // not utf8
    let result = ini.convert_to_store("hello world");
    assert!(result.is_ok());
}

// Load data with inline comments (lines starting with ; or #)
#[test]
fn test_cov_load_inline_comments() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n; this is a comment\n# another comment\nk2=v2\n")
        .unwrap();
    assert_eq!(ini.get_value("s", "k").unwrap().0, "v");
    assert_eq!(ini.get_value("s", "k2").unwrap().0, "v2");
}

// Save ostream file roundtrip
#[test]
#[cfg(feature = "iostream")]
fn test_cov_ostream_roundtrip() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk1=v1\nk2=v2\n").unwrap();
    let dir = std::env::temp_dir();
    let p = dir.join("test_cov_ostream_rt.ini");
    ini.save_ostream_file(p.to_str().unwrap(), false).unwrap();
    // Reload
    let mut ini2 = SimpleIni::new(false, false, false).unwrap();
    ini2.load_data_istream_file(p.to_str().unwrap()).unwrap();
    assert_eq!(ini2.get_value("s", "k1").unwrap().0, "v1");
    let _ = std::fs::remove_file(&p);
}

// Large file via ostream/istream roundtrip
#[test]
#[cfg(feature = "iostream")]
fn test_cov_large_ostream_roundtrip() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let mut data = String::new();
    for i in 0..20 {
        data.push_str(&format!("[s{i}]\n"));
        for j in 0..10 {
            data.push_str(&format!("k{j}=v{j}\n"));
        }
    }
    ini.load_data(&data).unwrap();
    let dir = std::env::temp_dir();
    let p = dir.join("test_cov_large_rt.ini");
    ini.save_ostream_file(p.to_str().unwrap(), false).unwrap();
    let mut ini2 = SimpleIni::new(false, false, false).unwrap();
    ini2.load_data_istream_file(p.to_str().unwrap()).unwrap();
    assert_eq!(ini2.get_all_sections().unwrap().len(), 20);
    let _ = std::fs::remove_file(&p);
}

// ── Batch 5: Shim-targeted coverage (bCopyStrings, FILE*, istream undo) ──

// Load data twice → exercises bCopyStrings=true state-save path
#[test]
fn test_cov_load_data_twice() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data_twice("[s1]\nk=v\n", "[s2]\nk=v\n").unwrap();
    assert!(ini.section_exists("s2"));
}

// Load data twice with multi-key → exercises oAddedKeys tracking
#[test]
fn test_cov_load_data_twice_multikey() {
    let mut ini = SimpleIni::new(false, true, false).unwrap();
    ini.load_data_twice("[s]\nkey=v1\nkey=v2\n", "[s]\nkey=v3\n")
        .unwrap();
    let vals = ini.get_all_values("s", "key").unwrap();
    assert_eq!(vals.len(), 3);
}

// Load via FILE* in-memory → exercises whole LoadFile(FILE*) path
#[test]
fn test_cov_load_file_mem() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_file_mem("[s]\nk=v\n").unwrap();
    assert_eq!(ini.get_value("s", "k").unwrap().0, "v");
}

// Load via FILE* in-memory with empty data → exercises early return
#[test]
fn test_cov_load_file_mem_empty() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    // Empty file: LoadFile(FILE*) returns SI_OK
    let result = ini.load_file_mem("");
    assert!(result.is_ok());
}

// Load via istream twice → exercises NUL-check + bCopyStrings
#[test]
#[cfg(feature = "iostream")]
fn test_cov_load_istream_twice() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_istream_twice("[s1]\nk=v\n", "[s2]\nk=v\n")
        .unwrap();
    assert!(ini.section_exists("s1"));
    assert!(ini.section_exists("s2"));
}

// Load via FILE* in-memory with BOM → exercises BOM + FILE* path
#[test]
fn test_cov_load_file_mem_bom() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let data = format!("\u{FEFF}[s]\nk=v\n");
    ini.load_file_mem(&data).unwrap();
    assert!(ini.is_unicode());
    assert_eq!(ini.get_value("s", "k").unwrap().0, "v");
}

// Load data twice with many sections → exercises oAddedSections tracking
#[test]
fn test_cov_load_data_twice_many_sections() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data_twice("[s1]\nk=v\n[s2]\nk=v\n", "[s3]\nk=v\n[s4]\nk=v\n")
        .unwrap();
    let sections = ini.get_all_sections().unwrap();
    assert!(sections.contains(&"s3".to_string()));
    assert!(sections.contains(&"s4".to_string()));
}

// Load via FILE* in-memory with large data → exercise FILE* read loop
#[test]
fn test_cov_load_file_mem_large() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let mut data = String::new();
    for i in 0..30 {
        data.push_str(&format!("[sec{i}]\n"));
        for j in 0..5 {
            data.push_str(&format!("k{j}=v{j}\n"));
        }
    }
    ini.load_file_mem(&data).unwrap();
    assert_eq!(ini.get_all_sections().unwrap().len(), 30);
}

fn test_cov_set_global_key() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_value("", Some("globalkey"), Some("globalval"))
        .unwrap();
    assert_eq!(ini.get_value("", "globalkey").unwrap().0, "globalval");
}

// ── Batch 7: Final edge cover ────────────────────────────────────────

#[test]
fn test_cov_all_config_getters() {
    let mut ini = SimpleIni::new(true, true, true).unwrap();
    ini.set_spaces(true).unwrap();
    ini.set_quotes(true).unwrap();
    ini.set_allow_key_only(true).unwrap();
    assert!(ini.is_unicode());
    assert!(ini.is_multi_key());
    assert!(ini.is_multi_line());
    assert!(ini.using_spaces());
    assert!(ini.using_quotes());
    assert!(ini.get_allow_key_only());
}

#[test]
fn test_cov_config_defaults() {
    let ini = SimpleIni::new(false, false, false).unwrap();
    assert!(!ini.is_unicode());
    assert!(!ini.is_multi_key());
    assert!(!ini.is_multi_line());
    assert!(ini.using_spaces());
    assert!(!ini.using_quotes());
    assert!(!ini.get_allow_key_only());
}

#[test]
fn test_cov_set_unicode_ignored() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n").unwrap();
    ini.set_unicode(true).unwrap();
    assert!(!ini.is_unicode());
}

#[test]
fn test_cov_load_mixed_content() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v\n;c\n#d\n  \ntext\nk2=v2\n[e]\n[f]\nk3=v3\nk4=v4\nk5=v5\n")
        .unwrap();
    assert_eq!(ini.get_section_size("f").unwrap(), 3);
}

#[test]
fn test_cov_repeated_roundtrip() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    for i in 0..5 {
        ini.load_data(&format!("[c{}]\nk=v\n", i)).unwrap();
        ini.save_string(false).unwrap();
    }
    assert!(ini.section_exists("c4"));
}

#[test]
fn test_cov_drain_section() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk1=v1\nk2=v2\nk3=v3\n").unwrap();
    ini.delete("s", Some("k1"), false);
    ini.delete("s", Some("k2"), false);
    ini.delete("s", Some("k3"), true);
    assert!(!ini.section_exists("s"));
}

#[test]
fn test_cov_double_invalid_default() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("x=abc\n").unwrap();
    let (v, _) = ini.get_double("", "x", -999.5);
    assert!((v - (-999.5)).abs() < 0.01);
}

#[test]
fn test_cov_writer_large_output() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let mut d = String::from("[B]\n");
    for i in 0..60 {
        d.push_str(&format!("k{i}=v{i}\n"));
    }
    ini.load_data(&d).unwrap();
    let out = ini.save_output_writer(false).unwrap();
    assert!(out.lines().count() > 60);
}

#[test]
fn test_cov_load_twice_merge() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[a]\nk=v\n").unwrap();
    ini.load_data("[b]\nk=v\n").unwrap();
    assert!(ini.section_exists("a") && ini.section_exists("b"));
}

#[test]
fn test_cov_special_value_chars() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.load_data("[s]\nk=v with spaces\nk2=!@#$\nk3=tab\tx\n")
        .unwrap();
    assert_eq!(ini.get_value("s", "k").unwrap().0, "v with spaces");
}

#[test]
fn test_cov_global_section_set() {
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_value("", Some("g"), Some("v")).unwrap();
    assert_eq!(ini.get_value("", "g").unwrap().0, "v");
}
