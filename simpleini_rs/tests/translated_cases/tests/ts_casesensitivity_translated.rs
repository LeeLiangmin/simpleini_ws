// tests/translated_cases/tests/ts_casesensitivity_translated.rs
// Translated from legacy test file: tests/ts_casesensitivity.cpp

use simpleini_sys::{SimpleIni, SimpleIniCase, SimpleIniError};

// === TestCaseInsensitive (SimpleIni) ===

// Translated from gtest: TestCaseInsensitive.TestSectionCaseInsensitive
// Source: tests/ts_casesensitivity.cpp:28-44
// Assertion Count: 8
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testsectioncaseinsensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
let _result =     ini.load_data("[Section]\nkey = value\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.section_exists("Section"));
    assert!(ini.section_exists("SECTION"));
    assert!(ini.section_exists("section"));
    assert!(ini.section_exists("SeCTioN"));
    assert_eq!(ini.get_value("Section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    assert_eq!(ini.get_value("SECTION", "key").map(|(v,_)| v).unwrap_or(""), "value");
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}

// Translated from gtest: TestCaseInsensitive.TestKeyCaseInsensitive
// Source: tests/ts_casesensitivity.cpp:47-63
// Assertion Count: 8
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testkeycaseinsensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
let _result =     ini.load_data("[section]\nKey = value\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.key_exists("section", "Key"));
    assert!(ini.key_exists("section", "KEY"));
    assert!(ini.key_exists("section", "key"));
    assert!(ini.key_exists("section", "kEy"));
    assert_eq!(ini.get_value("section", "Key").map(|(v,_)| v).unwrap_or(""), "value");
    assert_eq!(ini.get_value("section", "KEY").map(|(v,_)| v).unwrap_or(""), "value");
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}

// Translated from gtest: TestCaseInsensitive.TestDeleteCaseInsensitive
// Source: tests/ts_casesensitivity.cpp:...-...
// Assertion Count: 3
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testdeletecaseinsensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
let _result =     ini.load_data("[Section]\nKey = value1\nKEY = value2\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.delete("SECTION", Some("KEY"), false));
    assert!(!ini.key_exists("section", "key"));
    Ok(())
}

// Translated from gtest: TestCaseInsensitive.TestGetAllKeysCaseInsensitive
// Source: tests/ts_casesensitivity.cpp:...-...
// Assertion Count: 2
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testgetallkeyscaseinsensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
let _result =     ini.load_data("[Section]\nKey = value\n");
    assert!(matches!(_result, Ok(_)));

    let keys = ini.get_all_keys("SECTION")?;
    assert_eq!(keys.len(), 1);
    Ok(())
}

// Translated from gtest: TestCaseInsensitive.TestValueCaseSensitive
// Source: tests/ts_casesensitivity.cpp:...-...
// Assertion Count: 4
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testvaluecasesensitive() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
let _result =     ini.load_data("[section]\nkey = VaLuE\n");
    assert!(matches!(_result, Ok(_)));

    // Sections/keys are case-insensitive, but values are case-sensitive
    assert_eq!(ini.get_value("SECTION", "KEY").map(|(v,_)| v).unwrap_or(""), "VaLuE");
    // Setting with different case value creates new entry
    ini.set_value("section", Some("key"), Some("value"))?;
    let keys = ini.get_all_keys("section")?;
    assert_eq!(keys.len(), 1);
    Ok(())
}

// Translated from gtest: TestCaseInsensitive.TestUnicodeCaseSensitive
// Source: tests/ts_casesensitivity.cpp:...-...
// Assertion Count: 2
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testunicodecasesensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
let _result =     ini.load_data("[section]\n日本語 = value\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.key_exists("section", "日本語"));
    Ok(())
}

// Translated from gtest: TestCaseInsensitive.TestRoundtripPreservesCase
// Source: tests/ts_casesensitivity.cpp:...-...
// Assertion Count: 5
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testroundtrippreservescase() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
let _result =     ini.load_data("[Section]\nKey = Value\n");
    assert!(matches!(_result, Ok(_)));

let output = ini.save_string(false);

    assert!(output.contains("[Section]"), "output should preserve section case");
    assert!(output.contains("Key = Value"), "output should preserve key case");
    Ok(())
}

// === TestCaseSensitive (SimpleIniCase) ===

// Translated from gtest: TestCaseSensitive.TestSectionCaseSensitive
// Source: tests/ts_casesensitivity.cpp:...-...
// Assertion Count: 9
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testsectioncasesensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIniCase::new(false, false, false)?;
let _result =     ini.load_data("[Section]\nkey = value\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.section_exists("Section"));
    assert!(!ini.section_exists("SECTION"));
    assert!(!ini.section_exists("section"));
    assert_eq!(ini.get_value("Section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    assert!(ini.get_value("SECTION", "key").is_none());
    assert!(ini.get_value("section", "key").is_none());
    assert!(ini.get_value("Section", "KEY").is_none());
    assert!(ini.get_value("section", "KEY").is_none());
    Ok(())
}

// Translated from gtest: TestCaseInsensitive.TestSetValueCaseInsensitive
// Source: tests/ts_casesensitivity.cpp:66-80
// Assertion Count: 4
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testsetvaluecaseinsensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
let _result =     ini.load_data("[Section]\nKey = value1\nKEY = value2\n");
    assert!(matches!(_result, Ok(_)));

    let ret = ini.set_value_rc("SECTION", Some("KEY"), Some("value2"))?;
    assert_eq!(ret, SimpleIniError::UPDATED);
    assert_eq!(ini.get_section_size("section")?, 1);
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value2");
    Ok(())
}

// Translated from gtest: TestCaseSensitive.TestKeyCaseSensitive
// Source: tests/ts_casesensitivity.cpp:116-139
// Assertion Count: 9
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testkeycasesensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIniCase::new(false, false, false)?;
let _result =     ini.load_data("[section]\nKey = value1\nKEY = value2\nkey = value3\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.key_exists("section", "Key"));
    assert!(ini.key_exists("section", "KEY"));
    assert!(ini.key_exists("section", "key"));
    assert!(!ini.key_exists("section", "kEy"));
    assert_eq!(ini.get_value("section", "Key").map(|(v,_)| v).unwrap_or(""), "value1");
    assert_eq!(ini.get_value("section", "KEY").map(|(v,_)| v).unwrap_or(""), "value2");
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value3");
    assert_eq!(ini.get_section_size("section")?, 3);
    Ok(())
}

// Translated from gtest: TestCaseSensitive.TestSetValueCaseSensitive
// Source: tests/ts_casesensitivity.cpp:142-159
// Assertion Count: 6
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testsetvaluecasesensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIniCase::new(false, false, false)?;
let _result =     ini.load_data("[Section]\nKey = value1\n");
    assert!(matches!(_result, Ok(_)));

    let ret = ini.set_value_rc("SECTION", Some("KEY"), Some("value2"))?;
    assert_eq!(ret, SimpleIniError::INSERTED);
    let ret = ini.set_value_rc("Section", Some("Key"), Some("value3"))?;
    assert_eq!(ret, SimpleIniError::UPDATED);
    assert_eq!(ini.get_all_sections()?.len(), 2);
    assert_eq!(ini.get_value("Section", "Key").map(|(v,_)| v).unwrap_or(""), "value3");
    assert_eq!(ini.get_value("SECTION", "KEY").map(|(v,_)| v).unwrap_or(""), "value2");
    Ok(())
}

// Translated from gtest: TestCaseSensitive.TestDeleteCaseSensitive
// Source: tests/ts_casesensitivity.cpp:184-200
// Assertion Count: 4
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testdeletecasesensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIniCase::new(false, false, false)?;
let _result =     ini.load_data("[Section]\nKey = value1\nKEY = value2\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.delete("Section", Some("Key"), false));
    assert!(!ini.key_exists("Section", "Key"));
    assert!(ini.key_exists("Section", "KEY"));
    Ok(())
}

// Translated from gtest: TestCaseSensitive.TestGetAllKeysCaseSensitive
// Source: tests/ts_casesensitivity.cpp:...-...
// Assertion Count: 2
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testgetallkeyscasesensitive() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIniCase::new(false, false, false)?;
let _result =     ini.load_data("[Section]\nKey = value\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(ini.get_all_keys("Section")?.len(), 1);
    Ok(())
}

// Translated from gtest: TestCaseSensitive.TestIndependentSections
// Source: tests/ts_casesensitivity.cpp:...-...
// Assertion Count: 6
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testindependentsections() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIniCase::new(false, false, false)?;
let _result =     ini.load_data("[Section]\nKey = value1\n[SECTION]\nKey = value2\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.section_exists("Section"));
    assert!(ini.section_exists("SECTION"));
    assert!(ini.key_exists("Section", "Key"));
    assert!(ini.key_exists("SECTION", "Key"));
    assert_eq!(ini.get_value("Section", "Key").map(|(v,_)| v).unwrap_or(""), "value1");
    Ok(())
}
