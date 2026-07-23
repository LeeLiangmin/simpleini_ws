// tests/translated_cases/tests/ts_generic_translated.rs
// Translated from legacy test file: tests/ts_generic.cpp

use simpleini_rs::{SimpleIni, SimpleIniError};

// Source: tests/ts_generic.cpp:20-23
// Translated from gtest: TestGenericChar.TestSectionAKeyAValA
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionakeyavala() -> Result<(), SimpleIniError> {
    // C++: ini.LoadFile("tests.ini") -> ASSERT_EQ in SetUp; GetValue -> ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_file("../simpleini/tests/tests.ini")?;
    assert_eq!(
        ini.get_value("section1", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value1"
    );
    Ok(())
}

// Source: tests/ts_generic.cpp:25-29
// Translated from gtest: TestGenericChar.TestSectionAKeyAValU
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionakeyavalu() -> Result<(), SimpleIniError> {
    // C++: ini.LoadFile("tests.ini") -> ASSERT_EQ in SetUp; GetValue -> ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_file("../simpleini/tests/tests.ini")?;
    assert_eq!(
        ini.get_value("section2", "test2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "テスト2"
    );
    Ok(())
}

// Source: tests/ts_generic.cpp:31-35
// Translated from gtest: TestGenericChar.TestSectionAKeyUValA
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionakeyuvala() -> Result<(), SimpleIniError> {
    // C++: ini.LoadFile("tests.ini") -> ASSERT_EQ in SetUp; GetValue -> ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_file("../simpleini/tests/tests.ini")?;
    assert_eq!(
        ini.get_value("section2", "テスト")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "test"
    );
    Ok(())
}

// Source: tests/ts_generic.cpp:37-42
// Translated from gtest: TestGenericChar.TestSectionAKeyUValU
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionakeyuvalu() -> Result<(), SimpleIniError> {
    // C++: ini.LoadFile("tests.ini") -> ASSERT_EQ in SetUp; GetValue -> ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_file("../simpleini/tests/tests.ini")?;
    assert_eq!(
        ini.get_value("section2", "テスト2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "テスト二"
    );
    Ok(())
}

// Source: tests/ts_generic.cpp:44-48
// Translated from gtest: TestGenericChar.TestSectionUKeyAValA
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionukeyavala() -> Result<(), SimpleIniError> {
    // C++: ini.LoadFile("tests.ini") -> ASSERT_EQ in SetUp; GetValue -> ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_file("../simpleini/tests/tests.ini")?;
    assert_eq!(
        ini.get_value("検査", "key2").map(|(v, _)| v).unwrap_or(""),
        "value2"
    );
    Ok(())
}

// Source: tests/ts_generic.cpp:50-55
// Translated from gtest: TestGenericChar.TestSectionUKeyAValU
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionukeyavalu() -> Result<(), SimpleIniError> {
    // C++: ini.LoadFile("tests.ini") -> ASSERT_EQ in SetUp; GetValue -> ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_file("../simpleini/tests/tests.ini")?;
    assert_eq!(
        ini.get_value("検査", "test2").map(|(v, _)| v).unwrap_or(""),
        "テスト2"
    );
    Ok(())
}

// Source: tests/ts_generic.cpp:57-62
// Translated from gtest: TestGenericChar.TestSectionUKeyUValA
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionukeyuvala() -> Result<(), SimpleIniError> {
    // C++: ini.LoadFile("tests.ini") -> ASSERT_EQ in SetUp; GetValue -> ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_file("../simpleini/tests/tests.ini")?;
    assert_eq!(
        ini.get_value("検査", "テスト")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "test"
    );
    Ok(())
}

// Source: tests/ts_generic.cpp:64-70
// Translated from gtest: TestGenericChar.TestSectionUKeyUValU
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionukeyuvalu() -> Result<(), SimpleIniError> {
    // C++: ini.LoadFile("tests.ini") -> ASSERT_EQ in SetUp; GetValue -> ASSERT_STREQ
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.load_file("../simpleini/tests/tests.ini")?;
    assert_eq!(
        ini.get_value("検査", "テスト2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "テスト二"
    );
    Ok(())
}
