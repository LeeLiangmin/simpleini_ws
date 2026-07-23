// tests/translated_cases/tests/ts_wchar_translated.rs
// Translated from legacy test file: tests/ts-wchar.cpp
// Requires: convert-generic feature (enables CSimpleIniW via SI_CONVERT_GENERIC)

use simpleini_rs::SimpleIniW;

fn load_tests_ini() -> SimpleIniW {
    let mut ini = SimpleIniW::new(true, false, false).expect("create SimpleIniW");
    ini.load_file("../simpleini/tests/tests.ini")
        .expect("load_file tests.ini");
    ini
}

// Source: tests/ts-wchar.cpp:18-21
// Translated from gtest: TestWide.TestSectionAKeyAValA
// Assertion Count: 1
#[test]
fn test_translate_ts_wchar_testwide_testsectionakeyavala() {
    // C++: ini.GetValue(L"section1", L"key1") -> ASSERT_STREQ(L"value1")
    let ini = load_tests_ini();
    let (val, _) = ini.get_value("section1", "key1").expect("get_value");
    assert_eq!(val, "value1");
}

// Source: tests/ts-wchar.cpp:23-27
// Translated from gtest: TestWide.TestSectionAKeyAValU
// Assertion Count: 1
#[test]
fn test_translate_ts_wchar_testwide_testsectionakeyavalu() {
    // C++: ini.GetValue(L"section2", L"test2") -> ASSERT_STREQ(L"テスト2")
    let ini = load_tests_ini();
    let (val, _) = ini.get_value("section2", "test2").expect("get_value");
    assert_eq!(val, "テスト2");
}

// Source: tests/ts-wchar.cpp:29-33
// Translated from gtest: TestWide.TestSectionAKeyUValA
// Assertion Count: 1
#[test]
fn test_translate_ts_wchar_testwide_testsectionakeyuvala() {
    // C++: ini.GetValue(L"section2", L"テスト") -> ASSERT_STREQ(L"test")
    let ini = load_tests_ini();
    let (val, _) = ini.get_value("section2", "テスト").expect("get_value");
    assert_eq!(val, "test");
}

// Source: tests/ts-wchar.cpp:35-40
// Translated from gtest: TestWide.TestSectionAKeyUValU
// Assertion Count: 1
#[test]
fn test_translate_ts_wchar_testwide_testsectionakeyuvalu() {
    // C++: ini.GetValue(L"section2", L"テスト2") -> ASSERT_STREQ(L"テスト二")
    let ini = load_tests_ini();
    let (val, _) = ini.get_value("section2", "テスト2").expect("get_value");
    assert_eq!(val, "テスト二");
}

// Source: tests/ts-wchar.cpp:42-46
// Translated from gtest: TestWide.TestSectionUKeyAValA
// Assertion Count: 1
#[test]
fn test_translate_ts_wchar_testwide_testsectionukeyavala() {
    // C++: ini.GetValue(L"検査", L"key2") -> ASSERT_STREQ(L"value2")
    let ini = load_tests_ini();
    let (val, _) = ini.get_value("検査", "key2").expect("get_value");
    assert_eq!(val, "value2");
}

// Source: tests/ts-wchar.cpp:48-53
// Translated from gtest: TestWide.TestSectionUKeyAValU
// Assertion Count: 1
#[test]
fn test_translate_ts_wchar_testwide_testsectionukeyavalu() {
    // C++: ini.GetValue(L"検査", L"test2") -> ASSERT_STREQ(L"テスト2")
    let ini = load_tests_ini();
    let (val, _) = ini.get_value("検査", "test2").expect("get_value");
    assert_eq!(val, "テスト2");
}

// Source: tests/ts-wchar.cpp:55-60
// Translated from gtest: TestWide.TestSectionUKeyUValA
// Assertion Count: 1
#[test]
fn test_translate_ts_wchar_testwide_testsectionukeyuvala() {
    // C++: ini.GetValue(L"検査", L"テスト") -> ASSERT_STREQ(L"test")
    let ini = load_tests_ini();
    let (val, _) = ini.get_value("検査", "テスト").expect("get_value");
    assert_eq!(val, "test");
}

// Source: tests/ts-wchar.cpp:62-68
// Translated from gtest: TestWide.TestSectionUKeyUValU
// Assertion Count: 1
#[test]
fn test_translate_ts_wchar_testwide_testsectionukeyuvalu() {
    // C++: ini.GetValue(L"検査", L"テスト2") -> ASSERT_STREQ(L"テスト二")
    let ini = load_tests_ini();
    let (val, _) = ini.get_value("検査", "テスト2").expect("get_value");
    assert_eq!(val, "テスト二");
}
