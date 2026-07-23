// tests/translated_cases/tests/ts_generic_wide_translated.rs
// Translated from legacy test file: tests/ts-generic.cpp TestGenericWide (lines 72-140)
// Original tests are #ifdef _WIN32 only; translated here via convert-generic feature
// Requires: convert-generic feature (enables CSimpleIniW via SI_CONVERT_GENERIC)

use simpleini_rs::SimpleIniW;

fn load_tests_ini_wide() -> SimpleIniW {
    let mut ini = SimpleIniW::new(true, false, false).expect("create SimpleIniW");
    ini.load_file("../simpleini/tests/tests.ini")
        .expect("load_file tests.ini");
    ini
}

// Source: tests/ts-generic.cpp:89-92
// Translated from gtest: TestGenericWide.TestSectionAKeyAValA
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericwide_testsectionakeyavala() {
    // C++: ini.GetValue(L"section1", L"key1") -> ASSERT_STREQ(L"value1")
    let ini = load_tests_ini_wide();
    let (val, _) = ini.get_value("section1", "key1").expect("get_value");
    assert_eq!(val, "value1");
}

// Source: tests/ts-generic.cpp:94-98
// Translated from gtest: TestGenericWide.TestSectionAKeyAValU
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericwide_testsectionakeyavalu() {
    // C++: ini.GetValue(L"section2", L"test2") -> ASSERT_STREQ(L"テスト2")
    let ini = load_tests_ini_wide();
    let (val, _) = ini.get_value("section2", "test2").expect("get_value");
    assert_eq!(val, "テスト2");
}

// Source: tests/ts-generic.cpp:100-104
// Translated from gtest: TestGenericWide.TestSectionAKeyUValA
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericwide_testsectionakeyuvala() {
    // C++: ini.GetValue(L"section2", L"テスト") -> ASSERT_STREQ(L"test")
    let ini = load_tests_ini_wide();
    let (val, _) = ini.get_value("section2", "テスト").expect("get_value");
    assert_eq!(val, "test");
}

// Source: tests/ts-generic.cpp:106-111
// Translated from gtest: TestGenericWide.TestSectionAKeyUValU
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericwide_testsectionakeyuvalu() {
    // C++: ini.GetValue(L"section2", L"テスト2") -> ASSERT_STREQ(L"テスト二")
    let ini = load_tests_ini_wide();
    let (val, _) = ini.get_value("section2", "テスト2").expect("get_value");
    assert_eq!(val, "テスト二");
}

// Source: tests/ts-generic.cpp:113-117
// Translated from gtest: TestGenericWide.TestSectionUKeyAValA
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericwide_testsectionukeyavala() {
    // C++: ini.GetValue(L"検査", L"key2") -> ASSERT_STREQ(L"value2")
    let ini = load_tests_ini_wide();
    let (val, _) = ini.get_value("検査", "key2").expect("get_value");
    assert_eq!(val, "value2");
}

// Source: tests/ts-generic.cpp:119-123
// Translated from gtest: TestGenericWide.TestSectionUKeyAValU
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericwide_testsectionukeyavalu() {
    // C++: ini.GetValue(L"検査", L"test2") -> ASSERT_STREQ(L"テスト2")
    let ini = load_tests_ini_wide();
    let (val, _) = ini.get_value("検査", "test2").expect("get_value");
    assert_eq!(val, "テスト2");
}

// Source: tests/ts-generic.cpp:126-131
// Translated from gtest: TestGenericWide.TestSectionUKeyUValA
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericwide_testsectionukeyuvala() {
    // C++: ini.GetValue(L"検査", L"テスト") -> ASSERT_STREQ(L"test")
    let ini = load_tests_ini_wide();
    let (val, _) = ini.get_value("検査", "テスト").expect("get_value");
    assert_eq!(val, "test");
}

// Source: tests/ts-generic.cpp:133-139
// Translated from gtest: TestGenericWide.TestSectionUKeyUValU
// Assertion Count: 1
#[test]
fn test_translate_ts_generic_testgenericwide_testsectionukeyuvalu() {
    // C++: ini.GetValue(L"検査", L"テスト2") -> ASSERT_STREQ(L"テスト二")
    let ini = load_tests_ini_wide();
    let (val, _) = ini.get_value("検査", "テスト2").expect("get_value");
    assert_eq!(val, "テスト二");
}
