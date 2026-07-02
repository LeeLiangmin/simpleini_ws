// tests/translated_cases/tests/ts_roundtrip_translated.rs
// Translated from legacy test file: tests/ts_roundtrip.cpp

use simpleini_sys::{SimpleIni, SimpleIniError};

// Translated from gtest: TestRoundTrip.TestStandard
// Source: tests/ts_roundtrip.cpp:19-48
// Assertion Count: 4
#[test]
fn test_translate_ts_roundtrip_testroundtrip_teststandard() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // input = "..."; SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let input = "; File comment\n\n\n; Section 1 comment\n[section1]\n\n\n; Section 2 comment\n[section2]\n\n; key1 comment\nkey1 = string\n\n; key 2 comment\nkey2 = true\nkey3 = 3.1415\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    // const char *result = ini.GetValue("section2", "key1");
    // ASSERT_STREQ(result, "string");
    let (val, _) = ini.get_value("section2", "key1").expect("key1 should exist");
    assert_eq!(val, "string");

    // rc = ini.Save(output); ASSERT_EQ(rc, SI_OK);
    let _result  = ini.save_string(false);
    assert!(matches!(_result, Ok(_)));

    // output.erase(std::remove(output.begin(), output.end(), '\r'), output.end());
    let output  = ini.save_string(false)?.replace('\r', "");
    // ASSERT_STREQ(input.c_str(), output.c_str());
    assert_eq!(input, output);

    Ok(())
}

// Translated from gtest: TestRoundTrip.TestMultiGood
// Source: tests/ts_roundtrip.cpp:64-68
// Assertion Count: 1
#[test]
fn test_translate_ts_roundtrip_testroundtrip_testmultigood() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // ini.SetMultiKey(true);
    ini.set_multi_key(true).unwrap();

    // TestMulti(): loads "[section]\nkey = string1\nkey = string2\n", saves, strips \r
    let input = "[section]\nkey = string1\nkey = string2\n";
    ini.load_data(input)?;

    ini.save_string(false)?;

    let output  = ini.save_string(false)?.replace('\r', "");

    // ASSERT_STREQ(input.c_str(), output.c_str());
    assert_eq!(input, output);

    Ok(())
}

// Translated from gtest: TestRoundTrip.TestMultiBad
// Source: tests/ts_roundtrip.cpp:70-78
// Assertion Count: 2
#[test]
fn test_translate_ts_roundtrip_testroundtrip_testmultibad() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // ini.SetMultiKey(false);
    ini.set_multi_key(false).unwrap();

    // TestMulti(): loads "[section]\nkey = string1\nkey = string2\n", saves, strips \r
    let input = "[section]\nkey = string1\nkey = string2\n";
    ini.load_data(input)?;

    ini.save_string(false)?;

    let output  = ini.save_string(false)?.replace('\r', "");

    // ASSERT_STRNE(input.c_str(), output.c_str());
    assert_ne!(input, output);
    // ASSERT_STREQ(expected.c_str(), output.c_str());
    let expected = "[section]\nkey = string2\n";
    assert_eq!(expected, output);

    Ok(())
}

// Translated from gtest: TestRoundTrip.TestSpacesTrue
// Source: tests/ts_roundtrip.cpp:80-94
// Assertion Count: 3
#[test]
fn test_translate_ts_roundtrip_testroundtrip_testspacestrue() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // input = "[section]\nkey = string1\n";
    // SI_Error rc = ini.LoadData(input); ASSERT_EQ(rc, SI_OK);
    let input = "[section]\nkey = string1\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    // ini.SetSpaces(true);
    ini.set_spaces(true).unwrap();

    // rc = ini.Save(output); ASSERT_EQ(rc, SI_OK);
    let _result  = ini.save_string(false);
    assert!(matches!(_result, Ok(_)));

    let output  = ini.save_string(false)?.replace('\r', "");
    // ASSERT_STREQ(input.c_str(), output.c_str());
    assert_eq!(input, output);

    Ok(())
}

// Translated from gtest: TestRoundTrip.TestSpacesFalse
// Source: tests/ts_roundtrip.cpp:96-115
// Assertion Count: 4
#[test]
fn test_translate_ts_roundtrip_testroundtrip_testspacesfalse() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // input = "[section]\nkey = string1\n";
    // SI_Error rc = ini.LoadData(input); ASSERT_EQ(rc, SI_OK);
    let input = "[section]\nkey = string1\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    // ini.SetSpaces(false);
    ini.set_spaces(false).unwrap();

    // rc = ini.Save(output); ASSERT_EQ(rc, SI_OK);
    let _result  = ini.save_string(false);
    assert!(matches!(_result, Ok(_)));

    let output  = ini.save_string(false)?.replace('\r', "");
    // ASSERT_STRNE(input.c_str(), output.c_str());
    assert_ne!(input, output);
    // ASSERT_STREQ(expected.c_str(), output.c_str());
    let expected = "[section]\nkey=string1\n";
    assert_eq!(expected, output);

    Ok(())
}

// Translated from gtest: TestRoundTrip.TestWithBOM
// Source: tests/ts_roundtrip.cpp:143-147
// Assertion Count: 2
#[test]
fn test_translate_ts_roundtrip_testroundtrip_testwithbom() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();

    // TestBOM(true): bom + input8, Reset, SetUnicode(false), LoadData, GetValue, Save(useBOM=true)
    let bom = "\u{FEFF}";
    let input8 = "\u{30C6}\u{30B9}\u{30C8}1]\n\u{30C6}\u{30B9}\u{30C8}2 = \u{30C6}\u{30B9}\u{30C8}3\n";
    let input = format!("{bom}[{input8}");

    ini.reset();
    ini.set_unicode(false).unwrap();
    ini.load_data(&input)?;

    let tesuto1 = "\u{30C6}\u{30B9}\u{30C8}1";
    let tesuto2 = "\u{30C6}\u{30B9}\u{30C8}2";
    let tesuto3 = "\u{30C6}\u{30B9}\u{30C8}3";
    let (val, _) = ini.get_value(tesuto1, tesuto2).expect("key should exist");
    assert_eq!(val, tesuto3);

    let output  = ini.save_string(true)?.replace('\r', "");
    // ASSERT_STREQ(input.c_str(), output.c_str());
    assert_eq!(input, output);

    Ok(())
}

// Translated from gtest: TestRoundTrip.TestWithoutBOM
// Source: tests/ts_roundtrip.cpp:149-156
// Assertion Count: 3
#[test]
fn test_translate_ts_roundtrip_testroundtrip_testwithoutbom() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();

    // TestBOM(false): bom + input8, Reset, SetUnicode(false), LoadData, GetValue, Save(useBOM=false)
    let bom = "\u{FEFF}";
    let input8 = "\u{30C6}\u{30B9}\u{30C8}1]\n\u{30C6}\u{30B9}\u{30C8}2 = \u{30C6}\u{30B9}\u{30C8}3\n";
    let input = format!("{bom}[{input8}");

    ini.reset();
    ini.set_unicode(false).unwrap();
    ini.load_data(&input)?;

    let tesuto1 = "\u{30C6}\u{30B9}\u{30C8}1";
    let tesuto2 = "\u{30C6}\u{30B9}\u{30C8}2";
    let tesuto3 = "\u{30C6}\u{30B9}\u{30C8}3";
    let (val, _) = ini.get_value(tesuto1, tesuto2).expect("key should exist");
    assert_eq!(val, tesuto3);

    ini.save_string(false)?;

    let output  = ini.save_string(false)?.replace('\r', "");
    // ASSERT_STRNE(input.c_str(), output.c_str());
    assert_ne!(input, output);
    // ASSERT_STREQ(expected.c_str(), output.c_str());
    let expected = input.trim_start_matches(bom);
    assert_eq!(expected, output);

    Ok(())
}

// Translated from gtest: TestRoundTrip.TestAllowKeyOnly1
// Source: tests/ts_roundtrip.cpp:158-185
// Assertion Count: 3
#[test]
fn test_translate_ts_roundtrip_testroundtrip_testallowkeyonly1() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // ini.SetAllowKeyOnly(false);
    ini.set_allow_key_only(false).unwrap();

    // input = ...; SI_Error rc = ini.LoadData(input); ASSERT_EQ(rc, SI_OK);
    let input = "[section1]\nkey1 = string\nkey2 = \nkey3= \nkey4=\nkey5\n\nNever going to give you up\nNever going to let you down\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    // rc = ini.Save(output); ASSERT_EQ(rc, SI_OK);
    let _result  = ini.save_string(false);
    assert!(matches!(_result, Ok(_)));

    let output  = ini.save_string(false)?.replace('\r', "");
    // ASSERT_STREQ(expect.c_str(), output.c_str());
    let expected = "[section1]\nkey1 = string\nkey2 = \nkey3 = \nkey4 = \n";
    assert_eq!(expected, output);

    Ok(())
}

// Translated from gtest: TestRoundTrip.TestAllowKeyOnly2
// Source: tests/ts_roundtrip.cpp:187-226
// Assertion Count: 3
#[test]
fn test_translate_ts_roundtrip_testroundtrip_testallowkeyonly2() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // ini.SetAllowKeyOnly(true);
    ini.set_allow_key_only(true).unwrap();

    // input = ...; SI_Error rc = ini.LoadData(input); ASSERT_EQ(rc, SI_OK);
    let input = "[section1]\nkey1\nkey2\n[section2]\nkey1 = string\nkey2 = \nkey3= \nkey4=\n\nkey5\n\nNever going to give you up\n\nNever going to let you down\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    // rc = ini.Save(output); ASSERT_EQ(rc, SI_OK);
    let _result  = ini.save_string(false);
    assert!(matches!(_result, Ok(_)));

    let output  = ini.save_string(false)?.replace('\r', "");
    // ASSERT_STREQ(expect.c_str(), output.c_str());
    let expected = "[section1]\nkey1\nkey2\n\n\n[section2]\nkey1 = string\nkey2\nkey3\nkey4\nkey5\nNever going to give you up\nNever going to let you down\n";
    assert_eq!(expected, output);

    Ok(())
}