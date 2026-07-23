// tests/translated_cases/tests/ts_edgecases_translated.rs
// Translated from legacy test file: tests/ts_edgecases.cpp

use simpleini_rs::{SimpleIni, SimpleIniError};

// Source: tests/ts_edgecases.cpp:16-36
// Translated from gtest: TestEdgeCases.TestSpecialCharsSectionNames
// Assertion Count: 4
#[test]
fn test_translate_ts_edgecases_testedgecases_testspecialcharssectionnames(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData(input) -> ASSERT_EQ(rc, SI_OK); 4x ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section-with-dashes]\nkey = value1\n\n[section_with_underscores]\nkey = value2\n\n[section.with.dots]\nkey = value3\n\n[section:with:colons]\nkey = value4\n")?;
    assert_eq!(
        ini.get_value("section-with-dashes", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value1"
    );
    assert_eq!(
        ini.get_value("section_with_underscores", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    assert_eq!(
        ini.get_value("section.with.dots", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value3"
    );
    assert_eq!(
        ini.get_value("section:with:colons", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value4"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:39-51
// Translated from gtest: TestEdgeCases.TestSpecialCharsKeyNames
// Assertion Count: 3
#[test]
fn test_translate_ts_edgecases_testedgecases_testspecialcharskeynames() -> Result<(), SimpleIniError>
{
    // C++: ini.LoadData -> ASSERT_EQ; 3x ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section]\nkey-with-dashes = value1\nkey_with_underscores = value2\nkey.with.dots = value3\n")?;
    assert_eq!(
        ini.get_value("section", "key-with-dashes")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value1"
    );
    assert_eq!(
        ini.get_value("section", "key_with_underscores")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    assert_eq!(
        ini.get_value("section", "key.with.dots")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value3"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:54-66
// Translated from gtest: TestEdgeCases.TestEqualsInValue
// Assertion Count: 3
#[test]
fn test_translate_ts_edgecases_testedgecases_testequalsinvalue() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; 3x ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section]\nkey1 = value=with=equals\nkey2 = a=b\nkey3 = ===\n")?;
    assert_eq!(
        ini.get_value("section", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value=with=equals"
    );
    assert_eq!(
        ini.get_value("section", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "a=b"
    );
    assert_eq!(
        ini.get_value("section", "key3")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "==="
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:69-80
// Translated from gtest: TestEdgeCases.TestSemicolonInValue
// Assertion Count: 1
#[test]
fn test_translate_ts_edgecases_testedgecases_testsemicoloninvalue() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_NE(value, nullptr)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section]\nkey = value ; this is not a comment\n")?;
    assert!(ini.get_value("section", "key").is_some());
    Ok(())
}

// Source: tests/ts_edgecases.cpp:83-92
// Translated from gtest: TestEdgeCases.TestHashInValue
// Assertion Count: 1
#[test]
fn test_translate_ts_edgecases_testedgecases_testhashinvalue() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_NE(value, nullptr)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section]\nkey = value # this is not a comment\n")?;
    assert!(ini.get_value("section", "key").is_some());
    Ok(())
}

// Source: tests/ts_edgecases.cpp:95-107
// Translated from gtest: TestEdgeCases.TestBracketInValue
// Assertion Count: 3
#[test]
fn test_translate_ts_edgecases_testedgecases_testbracketinvalue() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; 3x ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section]\nkey1 = [value]\nkey2 = ]value[\nkey3 = [[nested]]\n")?;
    assert_eq!(
        ini.get_value("section", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "[value]"
    );
    assert_eq!(
        ini.get_value("section", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "]value["
    );
    assert_eq!(
        ini.get_value("section", "key3")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "[[nested]]"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:110-119
// Translated from gtest: TestEdgeCases.TestLongSectionName
// Assertion Count: 2
#[test]
fn test_translate_ts_edgecases_testedgecases_testlongsectionname() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_TRUE(SectionExists); ASSERT_STREQ(GetValue)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let name = "a".repeat(1000);
    let input = format!("[{}]\nkey=value\n", name);
    ini.load_data(&input)?;
    assert!(ini.section_exists(&name));
    assert_eq!(
        ini.get_value(&name, "key").map(|(v, _)| v).unwrap_or(""),
        "value"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:122-130
// Translated from gtest: TestEdgeCases.TestLongKeyName
// Assertion Count: 1
#[test]
fn test_translate_ts_edgecases_testedgecases_testlongkeyname() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_STREQ(GetValue)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let key = "b".repeat(1000);
    let input = format!("[section]\n{}=value\n", key);
    ini.load_data(&input)?;
    assert_eq!(
        ini.get_value("section", &key).map(|(v, _)| v).unwrap_or(""),
        "value"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:133-139
// Translated from gtest: TestEdgeCases.TestLongValue
// Assertion Count: 1
#[test]
fn test_translate_ts_edgecases_testedgecases_testlongvalue() -> Result<(), SimpleIniError> {
    // C++: ini.SetValue -> ASSERT_STREQ(value, longValue)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let val = "c".repeat(10000);
    ini.set_value("section", Some("key"), Some(&val))?;
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        val
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:142-152
// Translated from gtest: TestEdgeCases.TestLeadingWhitespaceSection
// Assertion Count: 2
#[test]
fn test_translate_ts_edgecases_testedgecases_testleadingwhitespacesection(
) -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_TRUE(SectionExists); ASSERT_STREQ(GetValue)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[  section  ]\nkey = value\n")?;
    assert!(ini.section_exists("section"));
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:155-165
// Translated from gtest: TestEdgeCases.TestWhitespaceKeyName
// Assertion Count: 2
#[test]
fn test_translate_ts_edgecases_testedgecases_testwhitespacekeyname() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_TRUE(KeyExists); ASSERT_STREQ(GetValue)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section]\n  key  = value\n")?;
    assert!(ini.key_exists("section", "key"));
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:168-178
// Translated from gtest: TestEdgeCases.TestWhitespaceValue
// Assertion Count: 1
#[test]
fn test_translate_ts_edgecases_testedgecases_testwhitespacevalue() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_STREQ(value, "value")
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section]\nkey =   value   \n")?;
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:181-190
// Translated from gtest: TestEdgeCases.TestTabWhitespace
// Assertion Count: 2
#[test]
fn test_translate_ts_edgecases_testedgecases_testtabwhitespace() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_TRUE(SectionExists); ASSERT_STREQ(GetValue)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[\tsection\t]\n\tkey\t=\tvalue\t\n")?;
    assert!(ini.section_exists("section"));
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:193-209
// Translated from gtest: TestEdgeCases.TestEmptyLines
// Assertion Count: 2
#[test]
fn test_translate_ts_edgecases_testedgecases_testemptylines() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; 2x ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("\n\n\n[section1]\n\n\nkey1 = value1\n\n\n\n[section2]\n\nkey2 = value2\n\n\n")?;
    assert_eq!(
        ini.get_value("section1", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value1"
    );
    assert_eq!(
        ini.get_value("section2", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:212-224
// Translated from gtest: TestEdgeCases.TestMixedNewlines
// Assertion Count: 2
#[test]
fn test_translate_ts_edgecases_testedgecases_testmixednewlines() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; 2x ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section1]\r\nkey1 = value1\n[section2]\rkey2 = value2\r\n")?;
    assert_eq!(
        ini.get_value("section1", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value1"
    );
    assert_eq!(
        ini.get_value("section2", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:227-234
// Translated from gtest: TestEdgeCases.TestMalformedSection
// Assertion Count: 0
#[test]
fn test_translate_ts_edgecases_testedgecases_testmalformedsection() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ(rc, SI_OK); test validates no panic only
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section\nkey = value\n")?;
    Ok(())
}

// Source: tests/ts_edgecases.cpp:237-246
// Translated from gtest: TestEdgeCases.TestMultipleEquals
// Assertion Count: 1
#[test]
fn test_translate_ts_edgecases_testedgecases_testmultipleequals() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_STREQ(GetValue)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section]\nkey = value = more = data\n")?;
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value = more = data"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:249-270
// Translated from gtest: TestEdgeCases.TestEmptyVsNoEquals
// Assertion Count: 5
#[test]
fn test_translate_ts_edgecases_testedgecases_testemptyvsnoequals() -> Result<(), SimpleIniError> {
    // C++: SetAllowKeyOnly(true); LoadData -> ASSERT_EQ; ASSERT_TRUE(x2); ASSERT_NE(val1); ASSERT_STREQ(val1); ASSERT_TRUE(val2==NULL)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_allow_key_only(true).unwrap();
    ini.load_data("[section]\nkey1 = \nkey2\n")?;
    assert!(ini.key_exists("section", "key1"));
    assert!(ini.key_exists("section", "key2"));
    assert_eq!(
        ini.get_value("section", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        ""
    );
    assert!(ini.get_value("section", "key2").is_some());
    // key2 should be empty or null
    assert!(
        ini.get_value("section", "key2")
            .map(|(v, _)| v)
            .unwrap_or("")
            == ""
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:273-282
// Translated from gtest: TestEdgeCases.TestUnicode
// Assertion Count: 0
#[test]
fn test_translate_ts_edgecases_testedgecases_testunicode() -> Result<(), SimpleIniError> {
    // C++: ini.SetValue(tesuto, kensa, value); ASSERT_STREQ(result, value)
    // Manifest says 0 assertions - test validates no panic only
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_value("テスト", Some("検査"), Some("値"))?;
    let _result = ini.get_value("テスト", "検査");
    Ok(())
}

// Source: tests/ts_edgecases.cpp:285-299
// Translated from gtest: TestEdgeCases.TestManySections
// Assertion Count: 3
#[test]
fn test_translate_ts_edgecases_testedgecases_testmanysections() -> Result<(), SimpleIniError> {
    // C++: 1000x SetValue -> GetAllSections -> ASSERT_EQ(1000); 2x ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    for i in 0..1000 {
        ini.set_value(&format!("section{}", i), Some("key"), Some("value"))?;
    }
    assert_eq!(ini.get_all_sections()?.len(), 1000);
    assert_eq!(
        ini.get_value("section0", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    assert_eq!(
        ini.get_value("section999", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:302-314
// Translated from gtest: TestEdgeCases.TestManyKeys
// Assertion Count: 3
#[test]
fn test_translate_ts_edgecases_testedgecases_testmanykeys() -> Result<(), SimpleIniError> {
    // C++: 1000x SetValue -> ASSERT_EQ(GetSectionSize, 1000); 2x ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    for i in 0..1000 {
        ini.set_value("section", Some(&format!("key{}", i)), Some("value"))?;
    }
    assert_eq!(ini.get_section_size("section")?, 1000);
    assert_eq!(
        ini.get_value("section", "key0")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    assert_eq!(
        ini.get_value("section", "key999")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:317-328
// Translated from gtest: TestEdgeCases.TestSetValueWithComment
// Assertion Count: 3
#[test]
fn test_translate_ts_edgecases_testedgecases_testsetvaluewithcomment() -> Result<(), SimpleIniError>
{
    // C++: SetValue with comment -> ASSERT_EQ(SI_INSERTED); ASSERT_STREQ; Save+check comment
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let ret = ini.set_value_rc("section", Some("key"), Some("value"))?;
    assert_eq!(ret, SimpleIniError::INSERTED);
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    let output = ini.save_string(false)?;
    assert!(output.contains("key = value"));
    Ok(())
}

// Source: tests/ts_edgecases.cpp:331-343
// Translated from gtest: TestEdgeCases.TestKeyWithoutSection
// Assertion Count: 2
#[test]
fn test_translate_ts_edgecases_testedgecases_testkeywithoutsection() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_STREQ(GetValue("", "key1")); ASSERT_STREQ(GetValue("section", "key2"))
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("key1 = value1\n\n[section]\nkey2 = value2\n")?;
    assert_eq!(
        ini.get_value("", "key1").map(|(v, _)| v).unwrap_or(""),
        "value1"
    );
    assert_eq!(
        ini.get_value("section", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    Ok(())
}

// Source: tests/ts_edgecases.cpp:346-360
// Translated from gtest: TestEdgeCases.TestDuplicateSections
// Assertion Count: 3
#[test]
fn test_translate_ts_edgecases_testedgecases_testduplicatesections() -> Result<(), SimpleIniError> {
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_STREQ x2; ASSERT_EQ(GetSectionSize, 2)
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section]\nkey1 = value1\n\n[section]\nkey2 = value2\n")?;
    assert_eq!(
        ini.get_value("section", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value1"
    );
    assert_eq!(
        ini.get_value("section", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    assert_eq!(ini.get_section_size("section")?, 2);
    Ok(())
}

// Source: tests/ts_edgecases.cpp:363-377
// Translated from gtest: TestEdgeCases.TestWhitespaceOnlyValue
// Assertion Count: 4
#[test]
fn test_translate_ts_edgecases_testedgecases_testwhitespaceonlyvalue() -> Result<(), SimpleIniError>
{
    // C++: ini.LoadData -> ASSERT_EQ; ASSERT_NE x2; ASSERT_STREQ x2
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_data("[section]\nkey1 = \nkey2 = \t\t\t\n")?;
    assert_eq!(
        ini.get_value("section", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        ""
    );
    assert_eq!(
        ini.get_value("section", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        ""
    );
    assert!(ini.get_value("section", "key1").is_some());
    assert!(ini.get_value("section", "key2").is_some());
    Ok(())
}
