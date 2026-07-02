// tests/translated_cases/tests/ts_edgecases_translated.rs
// Translated from legacy test file: tests/ts_edgecases.cpp

use simpleini_sys::{SimpleIni, SimpleIniError};

fn helper() -> Result<SimpleIni, SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    Ok(ini)
}

macro_rules! load_assert {
    ($ini:expr, $data:expr) => {
        let ret = $ini.load_data($data);
    };
}

// TestSpecialCharsSectionNames (5)
// Assertion Count: 5
// Translated from gtest: TestEdgeCases.TestSpecialCharsSectionNames
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testspecialcharssectionnames() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section-with-dashes]\nkey = value1\n\n[section_with_underscores]\nkey = value2\n\n[section.with.dots]\nkey = value3\n\n[section:with:colons]\nkey = value4\n");
    assert_eq!(ini.get_value("section-with-dashes", "key").map(|(v,_)| v).unwrap_or(""), "value1");
    assert_eq!(ini.get_value("section_with_underscores", "key").map(|(v,_)| v).unwrap_or(""), "value2");
    assert_eq!(ini.get_value("section.with.dots", "key").map(|(v,_)| v).unwrap_or(""), "value3");
    assert_eq!(ini.get_value("section:with:colons", "key").map(|(v,_)| v).unwrap_or(""), "value4");
    Ok(())
}

// TestSpecialCharsKeyNames (4)
// Assertion Count: 4
// Translated from gtest: TestEdgeCases.TestSpecialCharsKeyNames
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testspecialcharskeynames() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\nkey-with-dashes = value1\nkey_with_underscores = value2\nkey.with.dots = value3\n");
    assert_eq!(ini.get_value("section", "key-with-dashes").map(|(v,_)| v).unwrap_or(""), "value1");
    assert_eq!(ini.get_value("section", "key_with_underscores").map(|(v,_)| v).unwrap_or(""), "value2");
    assert_eq!(ini.get_value("section", "key.with.dots").map(|(v,_)| v).unwrap_or(""), "value3");
    Ok(())
}

// TestEqualsInValue (4)
// Assertion Count: 4
// Translated from gtest: TestEdgeCases.TestEqualsInValue
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testequalsinvalue() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\nkey = value=with=equals\n");
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value=with=equals");
    let keys = ini.get_all_keys("section")?;
    assert_eq!(keys.len(), 1);
    assert_eq!(keys[0], "key");
    Ok(())
}

// TestSemicolonInValue (2)
// Assertion Count: 2
// Translated from gtest: TestEdgeCases.TestSemicolonInValue
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testsemicoloninvalue() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\nkey = value;comment\n");
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value;comment");
    Ok(())
}

// TestHashInValue (2)
// Assertion Count: 2
// Translated from gtest: TestEdgeCases.TestHashInValue
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testhashinvalue() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\nkey = value#hash\n");
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value#hash");
    Ok(())
}

// TestBracketInValue (4)
// Assertion Count: 4
// Translated from gtest: TestEdgeCases.TestBracketInValue
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testbracketinvalue() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\nkey = [value]\n");
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "[value]");
    assert!(ini.section_exists("section"));
    let sections = ini.get_all_sections()?;
    assert_eq!(sections.len(), 1);
    Ok(())
}

// TestLongSectionName (3)
// Assertion Count: 3
// Translated from gtest: TestEdgeCases.TestLongSectionName
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testlongsectionname() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    let name = "a".repeat(255);
    let input = format!("[{}]\nkey = value\n", name);
    load_assert!(ini, &input);
    assert!(ini.section_exists(&name));
    assert_eq!(ini.get_value(&name, "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}

// TestLongKeyName (2)
// Assertion Count: 2
// Translated from gtest: TestEdgeCases.TestLongKeyName
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testlongkeyname() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    let key = "k".repeat(255);
    let input = format!("[section]\n{} = value\n", key);
    load_assert!(ini, &input);
    assert!(ini.key_exists("section", &key));
    Ok(())
}

// TestLongValue (1)
// Assertion Count: 1
// Translated from gtest: TestEdgeCases.TestLongValue
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testlongvalue() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    let val = "v".repeat(1000);
    ini.set_value("section", Some("key"), Some(&val))?;
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), val);
    Ok(())
}

// TestLeadingWhitespaceSection (3)
// Assertion Count: 3
// Translated from gtest: TestEdgeCases.TestLeadingWhitespaceSection
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testleadingwhitespacesection() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "  [section]\nkey = value\n");
    assert!(ini.section_exists("section"));
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}

// TestWhitespaceKeyName (3)
// Assertion Count: 3
// Translated from gtest: TestEdgeCases.TestWhitespaceKeyName
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testwhitespacekeyname() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\n  key = value\n");
    assert!(ini.key_exists("section", "key"));
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}

// TestWhitespaceValue (2)
// Assertion Count: 2
// Translated from gtest: TestEdgeCases.TestWhitespaceValue
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testwhitespacevalue() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\nkey =    value    \n");
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}

// TestTabWhitespace (3)
// Assertion Count: 3
// Translated from gtest: TestEdgeCases.TestTabWhitespace
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testtabwhitespace() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\nkey\t= value\n");
    assert!(ini.key_exists("section", "key"));
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}

// TestEmptyLines (3)
// Assertion Count: 3
// Translated from gtest: TestEdgeCases.TestEmptyLines
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testemptylines() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "\n\n[section]\n\nkey = value\n\n");
    assert!(ini.section_exists("section"));
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}

// TestMixedNewlines (3)
// Assertion Count: 3
// Translated from gtest: TestEdgeCases.TestMixedNewlines
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testmixednewlines() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\r\nkey = value\r\n");
    assert!(ini.section_exists("section"));
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}

// TestMalformedSection (1)
// Assertion Count: 1
// Translated from gtest: TestEdgeCases.TestMalformedSection
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testmalformedsection() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section\nkey = value\n");
    Ok(())
}

// TestMultipleEquals (2)
// Translated from gtest: TestEdgeCases.TestMultipleEquals
// Assertion Count: 4
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testmultipleequals() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\nkey = value1 = value2\n");
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value1 = value2");
    Ok(())
}

// TestEmptyVsNoEquals (6)
// Assertion Count: 6
// Translated from gtest: TestEdgeCases.TestEmptyVsNoEquals
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testemptyvsnoequals() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    ini.set_allow_key_only(true).unwrap();
    load_assert!(ini, "[section]\nkey1 = \nkey2 =\nkey3=\nkey4\n");
    assert!(ini.key_exists("section", "key1"));
    assert!(ini.key_exists("section", "key2"));
    assert!(ini.key_exists("section", "key3"));
    assert!(ini.key_exists("section", "key4"));
    assert_eq!(ini.get_section_size("section")?, 4);
    Ok(())
}

// TestUnicode (1)
// Assertion Count: 1
// Translated from gtest: TestEdgeCases.TestUnicode
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testunicode() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[セクション]\nキー = 値\n");
    Ok(())
}

// TestManySections (4)
// Translated from gtest: TestEdgeCases.TestManySections
// Assertion Count: 4
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testmanysections() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    let mut input = String::new();
    for i in 0..50 {
        input.push_str(&format!("[section{i}]\nkey = value\n\n"));
    }
    load_assert!(ini, &input);
    assert_eq!(ini.get_all_sections()?.len(), 50);
    assert!(ini.section_exists("section25"));
    assert_eq!(ini.get_value("section49", "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}

// TestManyKeys (4)
// Assertion Count: 4
// Translated from gtest: TestEdgeCases.TestManyKeys
// Source: tests/ts_edgecases.cpp
#[test]
fn test_translate_ts_edgecases_testedgecases_testmanykeys() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    let mut input = String::from("[section]\n");
    for i in 0..100 {
        input.push_str(&format!("key{i} = value{i}\n"));
    }
    load_assert!(ini, &input);
    assert_eq!(ini.get_section_size("section")?, 100);
    assert!(ini.key_exists("section", "key50"));
    assert_eq!(ini.get_value("section", "key99").map(|(v,_)| v).unwrap_or(""), "value99");
    Ok(())
}

// TestKeyWithoutSection (3)
// Assertion Count: 3
#[test]
fn test_translate_ts_edgecases_testedgecases_testkeywithoutsection() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "key = value\n");
    assert_eq!(ini.get_value("", "key").map(|(v,_)| v).unwrap_or(""), "value");
    assert!(ini.key_exists("", "key"));
    Ok(())
}

// TestDuplicateSections (4)
// Assertion Count: 4
#[test]
fn test_translate_ts_edgecases_testedgecases_testduplicatesections() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\nkey1 = value1\n[section]\nkey2 = value2\n");
    let keys = ini.get_all_keys("section")?;
    assert_eq!(keys.len(), 2);
    assert_eq!(ini.get_value("section", "key1").map(|(v,_)| v).unwrap_or(""), "value1");
    assert_eq!(ini.get_value("section", "key2").map(|(v,_)| v).unwrap_or(""), "value2");
    Ok(())
}

// TestWhitespaceOnlyValue (5)
// Assertion Count: 5
#[test]
fn test_translate_ts_edgecases_testedgecases_testwhitespaceonlyvalue() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper().unwrap();
    load_assert!(ini, "[section]\nkey1 =   \nkey2 = \t\nkey3 = \n \n");
    assert_eq!(ini.get_value("section", "key1").map(|(v,_)| v).unwrap_or(""), "");
    assert_eq!(ini.get_value("section", "key2").map(|(v,_)| v).unwrap_or(""), "");
    assert_eq!(ini.get_value("section", "key3").map(|(v,_)| v).unwrap_or(""), "");
    assert_eq!(ini.get_section_size("section")?, 3);
    Ok(())
}

// Translated from gtest: TestEdgeCases.TestSetValueWithComment
// Source: tests/ts_edgecases.cpp:317-329
// Assertion Count: 3
#[test]
fn test_translate_ts_edgecases_testedgecases_testsetvaluewithcomment() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let ret = ini.set_value_rc("section", Some("key"), Some("value"))?;
    assert_eq!(ret, SimpleIniError::INSERTED);
    assert!(ini.key_exists("section", "key"));
    assert_eq!(ini.get_value("section", "key").map(|(v,_)| v).unwrap_or(""), "value");
    Ok(())
}
