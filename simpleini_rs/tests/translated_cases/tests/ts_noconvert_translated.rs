// tests/translated_cases/tests/ts_noconvert_translated.rs
// Translated from legacy test file: tests/ts_noconvert.cpp

use simpleini_rs::{SimpleIni, SimpleIniError};

// Source: tests/ts_noconvert.cpp:19-22
// Translated from gtest: TestNoConvert.TestSectionAKeyAValA
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionakeyavala() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_noconvert.cpp:24-28
// Translated from gtest: TestNoConvert.TestSectionAKeyAValU
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionakeyavalu() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_noconvert.cpp:30-34
// Translated from gtest: TestNoConvert.TestSectionAKeyUValA
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionakeyuvala() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_noconvert.cpp:36-41
// Translated from gtest: TestNoConvert.TestSectionAKeyUValU
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionakeyuvalu() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_noconvert.cpp:43-47
// Translated from gtest: TestNoConvert.TestSectionUKeyAValA
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionukeyavala() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_noconvert.cpp:49-54
// Translated from gtest: TestNoConvert.TestSectionUKeyAValU
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionukeyavalu() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_noconvert.cpp:56-61
// Translated from gtest: TestNoConvert.TestSectionUKeyUValA
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionukeyuvala() -> Result<(), SimpleIniError> {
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

// Source: tests/ts_noconvert.cpp:63-68
// Translated from gtest: TestNoConvert.TestSectionUKeyUValU
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionukeyuvalu() -> Result<(), SimpleIniError> {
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
