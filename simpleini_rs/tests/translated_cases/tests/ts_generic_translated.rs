// translated from tests/ts-generic.cpp
// Source: tests/ts_generic.cpp

use simpleini_sys::{SimpleIni, SimpleIniError};

fn helper() -> Result<SimpleIni, SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let _ret = ini.load_file("../simpleini/tests/tests.ini");
    Ok(ini)
}

// Translated from gtest: TestGenericChar.TestSectionAKeyAValA
// Source: tests/ts_generic.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionakeyavala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section1", "key1").expect("key should exist");
    assert_eq!(val, "value1");
    Ok(())
}

// Translated from gtest: TestGenericChar.TestSectionAKeyAValU
// Source: tests/ts_generic.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionakeyavalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section2", "test2").expect("key should exist");
    assert_eq!(val, "テスト2");
    Ok(())
}

// Translated from gtest: TestGenericChar.TestSectionAKeyUValA
// Source: tests/ts_generic.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionakeyuvala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section2", "テスト").expect("key should exist");
    assert_eq!(val, "test");
    Ok(())
}

// Translated from gtest: TestGenericChar.TestSectionAKeyUValU
// Source: tests/ts_generic.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionakeyuvalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section2", "テスト2").expect("key should exist");
    assert_eq!(val, "テスト二");
    Ok(())
}

// Translated from gtest: TestGenericChar.TestSectionUKeyAValA
// Source: tests/ts_generic.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionukeyavala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "key2").expect("key should exist");
    assert_eq!(val, "value2");
    Ok(())
}

// Translated from gtest: TestGenericChar.TestSectionUKeyAValU
// Source: tests/ts_generic.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionukeyavalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "test2").expect("key should exist");
    assert_eq!(val, "テスト2");
    Ok(())
}

// Translated from gtest: TestGenericChar.TestSectionUKeyUValA
// Source: tests/ts_generic.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionukeyuvala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "テスト").expect("key should exist");
    assert_eq!(val, "test");
    Ok(())
}

// Translated from gtest: TestGenericChar.TestSectionUKeyUValU
// Source: tests/ts_generic.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericchar_testsectionukeyuvalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "テスト2").expect("key should exist");
    assert_eq!(val, "テスト二");
    Ok(())
}
