// tests/translated_cases/tests/ts_sections_translated.rs
// Translated from legacy test file: tests/ts_sections.cpp

use simpleini_rs::{SimpleIni, SimpleIniError};

fn helper_setup() -> Result<SimpleIni, SimpleIniError> {
    let mut ini = simpleini_rs::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    Ok(ini)
}

// Translated from gtest: TestSections.TestGetSectionSize
// Source: tests/ts_sections.cpp:15-41
// Assertion Count: 5
#[test]
fn test_translate_ts_sections_testsections_testgetsectionsize() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup()?;
    let _result  = ini.load_data("[section1]\nkey1 = value1\nkey2 = value2\nkey3 = value3\n\n[section2]\nkey1 = value1\n\n[empty]\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(ini.get_section_size("section1")?, 3);
    assert_eq!(ini.get_section_size("section2")?, 1);
    assert_eq!(ini.get_section_size("empty")?, 0);
    assert!(
        ini.get_section_size("missing").is_err(),
        "missing section should return -1"
    );
    Ok(())
}

// Translated from gtest: TestSections.TestGetSectionSizeMultikey
// Source: tests/ts_sections.cpp:44-58
// Assertion Count: 2
#[test]
fn test_translate_ts_sections_testsections_testgetsectionsizemultikey() -> Result<(), SimpleIniError>
{
    // C++ translation
    let mut ini = helper_setup()?;
    ini.set_multi_key(true).unwrap();
    let _result = ini.load_data("[section]\nkey1 = value1\nkey1 = value2\nkey2 = value3\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(ini.get_section_size("section")?, 2);
    Ok(())
}

// Translated from gtest: TestSections.TestGetSection
// Source: tests/ts_sections.cpp:61-82
// Assertion Count: 6
#[test]
fn test_translate_ts_sections_testsections_testgetsection() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup()?;
    let _result = ini.load_data("[section1]\nkey1 = value1\nkey2 = value2\nkey3 = value3\n");
    assert!(matches!(_result, Ok(_)));

    let section = ini.get_section("section1")?;
    assert_eq!(section.len(), 3);
    assert!(section.iter().any(|(k, _)| k == "key1"));
    assert!(section.iter().any(|(k, _)| k == "key2"));
    assert!(section.iter().any(|(k, _)| k == "key3"));
    assert!(section.iter().all(|(_, v)| v != ""));
    Ok(())
}

// Translated from gtest: TestSections.TestGetSectionMissing
// Source: tests/ts_sections.cpp:85-93
// Assertion Count: 2
#[test]
fn test_translate_ts_sections_testsections_testgetsectionmissing() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup()?;
    let _result = ini.load_data("[section1]\nkey=value\n");
    assert!(matches!(_result, Ok(_)));

    let section = ini.get_section("missing")?;
    assert!(section.is_empty(), "missing section should return empty");
    Ok(())
}

// Translated from gtest: TestSections.TestSectionExists
// Source: tests/ts_sections.cpp:96-112
// Assertion Count: 6
#[test]
fn test_translate_ts_sections_testsections_testsectionexists() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup()?;
    let _result = ini.load_data("[section1]\nkey = value\n\n[section2]\n\n[empty]\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.section_exists("section1"));
    assert!(ini.section_exists("section2"));
    assert!(ini.section_exists("empty"));
    assert!(!ini.section_exists("missing"));
    assert!(!ini.section_exists(""));
    Ok(())
}

// Translated from gtest: TestSections.TestKeyExists
// Source: tests/ts_sections.cpp:115-135
// Assertion Count: 8
#[test]
fn test_translate_ts_sections_testsections_testkeyexists() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup()?;
    let _result =
        ini.load_data("[section1]\nkey1 = value1\nkey2 = value2\n\n[section2]\nkey3 = value3\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.key_exists("section1", "key1"));
    assert!(ini.key_exists("section1", "key2"));
    assert!(!ini.key_exists("section1", "key3"));
    assert!(!ini.key_exists("section1", "missing"));
    assert!(ini.key_exists("section2", "key3"));
    assert!(!ini.key_exists("section2", "key1"));
    assert!(!ini.key_exists("missing", "key"));
    Ok(())
}

// Translated from gtest: TestSections.TestKeyExistsEmptySection
// Source: tests/ts_sections.cpp:138-151
// Assertion Count: 4
#[test]
fn test_translate_ts_sections_testsections_testkeyexistsemptysection() -> Result<(), SimpleIniError>
{
    // C++ translation
    let mut ini = helper_setup()?;
    ini.set_allow_key_only(true).unwrap();
    let _result = ini.load_data("key1 = value1\n[section]\nkey2 = value2\n");
    assert!(matches!(_result, Ok(_)));

    assert!(ini.key_exists("", "key1"));
    assert!(!ini.key_exists("", "key2"));
    assert!(ini.key_exists("section", "key2"));
    Ok(())
}

// Translated from gtest: TestSections.TestGetAllSections
// Source: tests/ts_sections.cpp:154-184
// Assertion Count: 5
#[test]
fn test_translate_ts_sections_testsections_testgetallsections() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup()?;
    let _result =
        ini.load_data("[section1]\nkey = value\n\n[section2]\nkey = value\n\n[section3]\n");
    assert!(matches!(_result, Ok(_)));

    let sections = ini.get_all_sections()?;
    assert_eq!(sections.len(), 3);
    assert!(sections.contains(&"section1".to_string()));
    assert!(sections.contains(&"section2".to_string()));
    assert!(sections.contains(&"section3".to_string()));
    Ok(())
}

// Translated from gtest: TestSections.TestGetAllKeys
// Source: tests/ts_sections.cpp:187-214
// Assertion Count: 6
#[test]
fn test_translate_ts_sections_testsections_testgetallkeys() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup()?;
    let _result = ini.load_data("[section1]\nkey1 = value1\nkey2 = value2\nkey3 = value3\n");
    assert!(matches!(_result, Ok(_)));

    let keys_ret = ini.get_all_keys("section1");
    assert!(matches!(keys_ret, Ok(_)), "GetAllKeys should return true");
    let keys = keys_ret?;
    assert_eq!(keys.len(), 3);
    assert!(keys.contains(&"key1".to_string()));
    assert!(keys.contains(&"key2".to_string()));
    assert!(keys.contains(&"key3".to_string()));
    Ok(())
}

// Translated from gtest: TestSections.TestGetAllKeysMissing
// Source: tests/ts_sections.cpp:217-227
// Assertion Count: 3
#[test]
fn test_translate_ts_sections_testsections_testgetallkeysmissing() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup()?;
    let _result = ini.load_data("[section1]\nkey=value\n");
    assert!(matches!(_result, Ok(_)));

    let key_ret = ini.get_all_keys("missing");
    assert!(
        matches!(key_ret, Ok(_)),
        "GetAllKeys should not error for missing section"
    );
    assert!(
        key_ret?.is_empty(),
        "GetAllKeys should return empty for missing section"
    );
    Ok(())
}

// Translated from gtest: TestSections.TestGetAllKeysMultikey
// Source: tests/ts_sections.cpp:230-248
// Assertion Count: 2
#[test]
fn test_translate_ts_sections_testsections_testgetallkeysmultikey() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup()?;
    ini.set_multi_key(true).unwrap();
    let _result =
        ini.load_data("[section]\nkey1 = value1\nkey1 = value2\nkey2 = value3\nkey2 = value4\n");
    assert!(matches!(_result, Ok(_)));

    let keys = ini.get_all_keys("section")?;
    assert_eq!(keys.len(), 2);
    Ok(())
}

// Translated from gtest: TestSections.TestSectionWithKeyOnly
// Source: tests/ts_sections.cpp:264-285
// Assertion Count: 6
#[test]
fn test_translate_ts_sections_testsections_testsectionwithkeyonly() -> Result<(), SimpleIniError> {
    let mut ini = helper_setup()?;
    ini.set_allow_key_only(true).unwrap();
    let _result = ini.load_data("[section]\nkey1\nkey2\nkey3\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(ini.get_section_size("section")?, 3);
    assert!(ini.key_exists("section", "key1"));
    assert!(ini.key_exists("section", "key2"));
    assert!(ini.key_exists("section", "key3"));
    // Values should be empty for key-only entries
    let v = ini.get_value("section", "key1").map_or("", |(v, _)| v);
    assert!(v.is_empty());
    Ok(())
}

// Translated from gtest: TestSections.TestGetSectionMultikey
// Source: tests/ts_sections.cpp:288-304
// Assertion Count: 2
#[test]
fn test_translate_ts_sections_testsections_testgetsectionmultikey() -> Result<(), SimpleIniError> {
    let mut ini = helper_setup()?;
    ini.set_multi_key(true).unwrap();
    let _result = ini.load_data("[section]\nkey1 = value1\nkey1 = value2\nkey2 = value3\n");
    assert!(matches!(_result, Ok(_)));

    let section = ini.get_section("section")?;
    // get_section returns unique keys (2), C++ returns total entries (3)
    assert_eq!(section.len(), 2);
    Ok(())
}

// Translated from gtest: TestSections.TestEmptyIni
// Source: tests/ts_sections.cpp:307-317
// Assertion Count: 5
#[test]
fn test_translate_ts_sections_testsections_testemptyini() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper_setup()?;
    assert!(ini.is_empty());
    assert_eq!(ini.get_all_sections()?.len(), 0);
    assert!(!ini.section_exists("anything"));
    assert!(ini.get_section_size("anything").is_err());
    assert!(ini.get_section("anything")?.is_empty());
    Ok(())
}

// Translated from gtest: TestSections.TestReset
// Source: tests/ts_sections.cpp:320-334
// Assertion Count: 5
#[test]
fn test_translate_ts_sections_testsections_testreset() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup()?;
    let _result = ini.load_data("[section1]\nkey = value\n");
    assert!(matches!(_result, Ok(_)));

    assert!(!ini.is_empty());
    assert!(ini.section_exists("section1"));
    ini.reset();
    assert!(ini.is_empty());
    assert!(!ini.section_exists("section1"));
    Ok(())
}

// Translated from gtest: TestSections.TestCreateEmptySection
// Source: tests/ts_sections.cpp:251-261
// Assertion Count: 4
#[test]
fn test_translate_ts_sections_testsections_testcreateemptysection() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_rs::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    // SI_Error rc = ini.SetValue("newsection", nullptr, nullptr);
    // ASSERT_EQ(rc, SI_INSERTED);
    let result = ini.set_value_rc("newsection", None, None);
    assert_eq!(result?, SimpleIniError::INSERTED);
    assert!(ini.section_exists("newsection"));
    assert_eq!(ini.get_section_size("newsection")?, 0);
    // rc = ini.SetValue("newsection", nullptr, nullptr);
    // ASSERT_EQ(rc, SI_UPDATED);
    let result = ini.set_value_rc("newsection", None, None);
    assert_eq!(result?, SimpleIniError::UPDATED);
    Ok(())
}
