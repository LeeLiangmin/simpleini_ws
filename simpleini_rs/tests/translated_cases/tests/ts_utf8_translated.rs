// translated from tests/ts-utf8.cpp
// Source: tests/ts-utf8.cpp

use simpleini_sys::{SimpleIni, SimpleIniError};

fn helper() -> Result<SimpleIni, SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let _ret = ini.load_file("../simpleini/tests/tests.ini");
    Ok(ini)
}

// Translated from gtest: TestUTF8.TestSectionAKeyAValA
// Source: tests/ts-utf8.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionakeyavala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section1", "key1").expect("key should exist");
    assert_eq!(val, "value1");
    Ok(())
}

// Translated from gtest: TestUTF8.TestSectionAKeyAValU
// Source: tests/ts-utf8.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionakeyavalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section2", "test2").expect("key should exist");
    assert_eq!(val, "テスト2");
    Ok(())
}

// Translated from gtest: TestUTF8.TestSectionAKeyUValA
// Source: tests/ts-utf8.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionakeyuvala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section2", "テスト").expect("key should exist");
    assert_eq!(val, "test");
    Ok(())
}

// Translated from gtest: TestUTF8.TestSectionAKeyUValU
// Source: tests/ts-utf8.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionakeyuvalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section2", "テスト2").expect("key should exist");
    assert_eq!(val, "テスト二");
    Ok(())
}

// Translated from gtest: TestUTF8.TestSectionUKeyAValA
// Source: tests/ts-utf8.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionukeyavala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "key2").expect("key should exist");
    assert_eq!(val, "value2");
    Ok(())
}

// Translated from gtest: TestUTF8.TestSectionUKeyAValU
// Source: tests/ts-utf8.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionukeyavalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "test2").expect("key should exist");
    assert_eq!(val, "テスト2");
    Ok(())
}

// Translated from gtest: TestUTF8.TestSectionUKeyUValA
// Source: tests/ts-utf8.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionukeyuvala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "テスト").expect("key should exist");
    assert_eq!(val, "test");
    Ok(())
}

// Translated from gtest: TestUTF8.TestSectionUKeyUValU
// Source: tests/ts-utf8.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_utf8_testutf8_testsectionukeyuvalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "テスト2").expect("key should exist");
    assert_eq!(val, "テスト二");
    Ok(())
}
