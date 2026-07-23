// tests/translated_cases/tests/ts_casesensitivity_translated.rs
// Translated from legacy test file: tests/ts_casesensitivity.cpp

use simpleini_rs::{SimpleIni, SimpleIniCase, SimpleIniError};

// === TestCaseInsensitive (SimpleIni) ===

// Source: tests/ts_casesensitivity.cpp:28-44
// Translated from gtest: TestCaseInsensitive.TestSectionCaseInsensitive
// Assertion Count: 8
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testsectioncaseinsensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[Section]\nkey = value\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let load_result = ini.load_data("[Section]\nkey = value\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ASSERT_TRUE(ini.SectionExists("Section")) etc.
    assert!(ini.section_exists("Section"));
    assert!(ini.section_exists("SECTION"));
    assert!(ini.section_exists("section"));
    assert!(ini.section_exists("SeCTioN"));
    // C++: ASSERT_STREQ(ini.GetValue(...), "value") x3
    assert_eq!(
        ini.get_value("Section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    assert_eq!(
        ini.get_value("SECTION", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:47-63
// Translated from gtest: TestCaseInsensitive.TestKeyCaseInsensitive
// Assertion Count: 8
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testkeycaseinsensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[section]\nKey = value\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let load_result = ini.load_data("[section]\nKey = value\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ASSERT_TRUE(ini.KeyExists("section", ...)) x4
    assert!(ini.key_exists("section", "Key"));
    assert!(ini.key_exists("section", "KEY"));
    assert!(ini.key_exists("section", "key"));
    assert!(ini.key_exists("section", "kEy"));
    // C++: ASSERT_STREQ(ini.GetValue(...), "value") x3
    assert_eq!(
        ini.get_value("section", "Key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    assert_eq!(
        ini.get_value("section", "KEY")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:66-81
// Translated from gtest: TestCaseInsensitive.TestSetValueCaseInsensitive
// Assertion Count: 4
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testsetvaluecaseinsensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[Section]\nKey = value1\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let load_result = ini.load_data("[Section]\nKey = value1\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ini.SetValue("SECTION", "KEY", "value2") -> ASSERT_EQ(rc, SI_UPDATED)
    let result = ini.set_value_rc("SECTION", Some("KEY"), Some("value2"))?;
    assert_eq!(result, SimpleIniError::UPDATED);
    // C++: ASSERT_EQ(ini.GetSectionSize("section"), 1)
    assert_eq!(ini.get_section_size("section")?, 1);
    // C++: ASSERT_STREQ(ini.GetValue("section", "key"), "value2")
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:84-113
// Translated from gtest: TestCaseSensitive.TestSectionCaseSensitive
// Assertion Count: 9
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testsectioncasesensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[Section]\nkey = value\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIniCase::new(false, false, false)?;
    let load_result = ini.load_data("[Section]\nkey = value\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ASSERT_TRUE(ini.SectionExists("Section")); ASSERT_FALSE(others)
    assert!(ini.section_exists("Section"));
    assert!(!ini.section_exists("SECTION"));
    assert!(!ini.section_exists("section"));
    // C++: ASSERT_STREQ(ini.GetValue("Section", "key"), "value")
    assert_eq!(
        ini.get_value("Section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    // C++: GetValue for wrong-case sections should return NULL
    assert!(ini.get_value("SECTION", "key").is_none());
    assert!(ini.get_value("section", "key").is_none());
    assert!(ini.get_value("Section", "KEY").is_none());
    assert!(ini.get_value("section", "KEY").is_none());
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:116-139
// Translated from gtest: TestCaseSensitive.TestKeyCaseSensitive
// Assertion Count: 9
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testkeycasesensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[section]\nKey = value1\nKEY = value2\nkey = value3\n")
    let mut ini = SimpleIniCase::new(false, false, false)?;
    let load_result = ini.load_data("[section]\nKey = value1\nKEY = value2\nkey = value3\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ASSERT_TRUE(key_exists(...)) + ASSERT_FALSE
    assert!(ini.key_exists("section", "Key"));
    assert!(ini.key_exists("section", "KEY"));
    assert!(ini.key_exists("section", "key"));
    assert!(!ini.key_exists("section", "kEy"));
    // C++: ASSERT_STREQ(...) x3
    assert_eq!(
        ini.get_value("section", "Key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value1"
    );
    assert_eq!(
        ini.get_value("section", "KEY")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value3"
    );
    // C++: ASSERT_EQ(ini.GetSectionSize("section"), 3)
    assert_eq!(ini.get_section_size("section")?, 3);
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:142-166
// Translated from gtest: TestCaseSensitive.TestSetValueCaseSensitive
// Assertion Count: 6
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testsetvaluecasesensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[Section]\nKey = value1\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIniCase::new(false, false, false)?;
    let load_result = ini.load_data("[Section]\nKey = value1\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ini.SetValue("SECTION", "KEY", "value2") -> ASSERT_EQ(rc, SI_INSERTED)
    let result = ini.set_value_rc("SECTION", Some("KEY"), Some("value2"))?;
    assert_eq!(result, SimpleIniError::INSERTED);
    // C++: ini.SetValue("Section", "Key", "value3") -> ASSERT_EQ(rc, SI_UPDATED)
    let result = ini.set_value_rc("Section", Some("Key"), Some("value3"))?;
    assert_eq!(result, SimpleIniError::UPDATED);
    // C++: ASSERT_EQ(sections.size(), 2u)
    assert_eq!(ini.get_all_sections()?.len(), 2);
    // C++: ASSERT_STREQ(...) x2
    assert_eq!(
        ini.get_value("Section", "Key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value3"
    );
    assert_eq!(
        ini.get_value("SECTION", "KEY")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:169-181
// Translated from gtest: TestCaseInsensitive.TestDeleteCaseInsensitive
// Assertion Count: 3
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testdeletecaseinsensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[Section]\nKey = value\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let load_result = ini.load_data("[Section]\nKey = value\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ASSERT_TRUE(ini.Delete("SECTION", "KEY"))
    assert!(ini.delete("SECTION", Some("KEY"), false));
    // C++: ASSERT_FALSE(ini.KeyExists("section", "key"))
    assert!(!ini.key_exists("section", "key"));
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:184-200
// Translated from gtest: TestCaseSensitive.TestDeleteCaseSensitive
// Assertion Count: 4
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testdeletecasesensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[Section]\nKey = value1\nKEY = value2\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIniCase::new(false, false, false)?;
    let load_result = ini.load_data("[Section]\nKey = value1\nKEY = value2\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ASSERT_TRUE(ini.Delete("Section", "Key"))
    assert!(ini.delete("Section", Some("Key"), false));
    // C++: ASSERT_FALSE(ini.KeyExists("Section", "Key")); ASSERT_TRUE(ini.KeyExists("Section", "KEY"))
    assert!(!ini.key_exists("Section", "Key"));
    assert!(ini.key_exists("Section", "KEY"));
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:203-217
// Translated from gtest: TestCaseInsensitive.TestGetAllKeysCaseInsensitive
// Assertion Count: 2
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testgetallkeyscaseinsensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[section]\nkey1 = value1\nKEY1 = value2\nkey2 = value3\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let load_result = ini.load_data("[section]\nkey1 = value1\nKEY1 = value2\nkey2 = value3\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ASSERT_EQ(keys.size(), 2u) (case-insensitive: key1 and key2 unique)
    assert_eq!(ini.get_all_keys("section")?.len(), 2);
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:220-236
// Translated from gtest: TestCaseSensitive.TestGetAllKeysCaseSensitive
// Assertion Count: 2
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testgetallkeyscasesensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[section]\nkey1 = value1\nKEY1 = value2\nkey2 = value3\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIniCase::new(false, false, false)?;
    let load_result = ini.load_data("[section]\nkey1 = value1\nKEY1 = value2\nkey2 = value3\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ASSERT_EQ(keys.size(), 3u) (case-sensitive: key1, KEY1, key2)
    assert_eq!(ini.get_all_keys("section")?.len(), 3);
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:239-251
// Translated from gtest: TestCaseInsensitive.TestValueCaseSensitive
// Assertion Count: 3
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testvaluecasesensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[section]\nkey = Value\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let load_result = ini.load_data("[section]\nkey = Value\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ASSERT_STREQ(value, "Value"); value case preserved
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "Value"
    );
    // C++: ASSERT_STRNE(value, "value"); ASSERT_STRNE(value, "VALUE")
    assert_ne!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "vALUE"
    );
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:254-270
// Translated from gtest: TestCaseInsensitive.TestUnicodeCaseSensitive
// Assertion Count: 2
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testunicodecasesensitive(
) -> Result<(), SimpleIniError> {
    // C++: ini.SetValue("section", lower, "value1"); ini.SetValue("section", upper, "value2")
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_value("section", Some("testé"), Some("value1"))?;
    ini.set_value("section", Some("TESTÉ"), Some("value2"))?;
    // C++: ASSERT_NE(val1, nullptr); ASSERT_NE(val2, nullptr)
    assert!(ini.get_value("section", "testé").is_some());
    assert!(ini.get_value("section", "TESTÉ").is_some());
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:273-288
// Translated from gtest: TestCaseInsensitive.TestRoundtripPreservesCase
// Assertion Count: 3
#[test]
fn test_translate_ts_casesensitivity_testcaseinsensitive_testroundtrippreservescase(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData("[MixedCase]\nMixedKey = MixedValue\n") -> ASSERT_EQ(rc, SI_OK)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let load_result = ini.load_data("[MixedCase]\nMixedKey = MixedValue\n");
    assert!(matches!(load_result, Ok(_)));
    // C++: ASSERT_EQ(ini.Save(output), SI_OK); output contains case
    let output = ini.save_string(false)?;
    assert!(output.contains("[MixedCase]"));
    assert!(output.contains("MixedKey"));
    Ok(())
}

// Source: tests/ts_casesensitivity.cpp:291-307
// Translated from gtest: TestCaseSensitive.TestIndependentSections
// Assertion Count: 6
#[test]
fn test_translate_ts_casesensitivity_testcasesensitive_testindependentsections(
) -> Result<(), SimpleIniError> {
    // C++: ini.SetValue("section", "key", "value1"); etc.
    let mut ini = SimpleIniCase::new(false, false, false)?;
    ini.set_value("section", Some("key"), Some("value1"))?;
    ini.set_value("Section", Some("key"), Some("value2"))?;
    ini.set_value("SECTION", Some("key"), Some("value3"))?;
    // C++: ASSERT_STREQ(...) x3
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value1"
    );
    assert_eq!(
        ini.get_value("Section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    assert_eq!(
        ini.get_value("SECTION", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value3"
    );
    // C++: ini.Delete("Section", nullptr); ASSERT_TRUE/FALSE x3
    ini.delete("Section", None, false);
    assert!(ini.section_exists("section"));
    assert!(!ini.section_exists("Section"));
    assert!(ini.section_exists("SECTION"));
    Ok(())
}
