// translated from tests/ts-noconvert.cpp
// Source: tests/ts_noconvert.cpp

use simpleini_sys::{SimpleIni, SimpleIniError};

fn helper() -> Result<SimpleIni, SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let _ret = ini.load_file("../simpleini/tests/tests.ini");
    Ok(ini)
}

// Translated from gtest: TestNoConvert.TestSectionAKeyAValA
// Source: tests/ts_noconvert.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionakeyavala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section1", "key1").expect("key should exist");
    assert_eq!(val, "value1");
    Ok(())
}

// Translated from gtest: TestNoConvert.TestSectionAKeyAValU
// Source: tests/ts_noconvert.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionakeyavalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section2", "test2").expect("key should exist");
    assert_eq!(val, "テスト2");
    Ok(())
}

// Translated from gtest: TestNoConvert.TestSectionAKeyUValA
// Source: tests/ts_noconvert.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionakeyuvala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section2", "テスト").expect("key should exist");
    assert_eq!(val, "test");
    Ok(())
}

// Translated from gtest: TestNoConvert.TestSectionAKeyUValU
// Source: tests/ts_noconvert.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionakeyuvalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("section2", "テスト2").expect("key should exist");
    assert_eq!(val, "テスト二");
    Ok(())
}

// Translated from gtest: TestNoConvert.TestSectionUKeyAValA
// Source: tests/ts_noconvert.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionukeyavala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "key2").expect("key should exist");
    assert_eq!(val, "value2");
    Ok(())
}

// Translated from gtest: TestNoConvert.TestSectionUKeyAValU
// Source: tests/ts_noconvert.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionukeyavalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "test2").expect("key should exist");
    assert_eq!(val, "テスト2");
    Ok(())
}

// Translated from gtest: TestNoConvert.TestSectionUKeyUValA
// Source: tests/ts_noconvert.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionukeyuvala() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "テスト").expect("key should exist");
    assert_eq!(val, "test");
    Ok(())
}

// Translated from gtest: TestNoConvert.TestSectionUKeyUValU
// Source: tests/ts_noconvert.cpp
// Assertion Count: 1
#[test]
fn test_translate_ts_noconvert_testnoconvert_testsectionukeyuvalu() -> Result<(), SimpleIniError> {
    // C++ translation
    let ini = helper().unwrap();
    let (val, _) = ini.get_value("検査", "テスト2").expect("key should exist");
    assert_eq!(val, "テスト二");
    Ok(())
}
