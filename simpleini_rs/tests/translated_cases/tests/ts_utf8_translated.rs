// tests/translated_cases/tests/ts_utf8_translated.rs
// Translated from legacy test file: tests/ts_utf8.cpp

use simpleini_rs::{SimpleIni, SimpleIniError};

// Source: tests/ts_utf8.cpp:18-21
// Translated from gtest: TestUTF8.TestSectionAKeyAValA
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionakeyavala() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_utf8.cpp:23-27
// Translated from gtest: TestUTF8.TestSectionAKeyAValU
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionakeyavalu() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_utf8.cpp:29-33
// Translated from gtest: TestUTF8.TestSectionAKeyUValA
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionakeyuvala() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_utf8.cpp:35-40
// Translated from gtest: TestUTF8.TestSectionAKeyUValU
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionakeyuvalu() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_utf8.cpp:42-46
// Translated from gtest: TestUTF8.TestSectionUKeyAValA
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionukeyavala() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_utf8.cpp:48-53
// Translated from gtest: TestUTF8.TestSectionUKeyAValU
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionukeyavalu() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_utf8.cpp:55-60
// Translated from gtest: TestUTF8.TestSectionUKeyUValA
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionukeyuvala() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_utf8.cpp:62-67
// Translated from gtest: TestUTF8.TestSectionUKeyUValU
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionukeyuvalu() -> Result<(), SimpleIniError> {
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
