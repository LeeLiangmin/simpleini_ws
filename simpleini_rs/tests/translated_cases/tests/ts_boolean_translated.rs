// tests/translated_cases/tests/ts_boolean_translated.rs
// Translated from legacy test file: tests/ts_boolean.cpp

use simpleini_sys::{SimpleIni, SimpleIniError};

// Translated from gtest: TestBoolean.TestGetBoolValueTrue
// Source: tests/ts_boolean.cpp:15-33
// Assertion Count: 7
#[test]
fn test_translate_ts_boolean_testboolean_testgetboolvaluetrue() -> Result<(), SimpleIniError> {
    // class TestBoolean : public ::testing::Test {
    //   void SetUp() override { ini.SetUnicode(); }
    //   CSimpleIniA ini;
    // };
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // std::string input = "...";
    // SI_SimpleIniError rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let rc = ini.load_data(
        "[bools]\ntrue1 = true\ntrue2 = t\ntrue3 = yes\ntrue4 = y\ntrue5 = 1\ntrue6 = on\n",
    );
    assert!(matches!(rc, Ok(())), "LoadData should return SI_OK");

    // ASSERT_TRUE(ini.GetBoolValue("bools", "true1", false));
    assert!(ini.get_bool("bools", "true1", false).0);
    // ASSERT_TRUE(ini.GetBoolValue("bools", "true2", false));
    assert!(ini.get_bool("bools", "true2", false).0);
    // ASSERT_TRUE(ini.GetBoolValue("bools", "true3", false));
    assert!(ini.get_bool("bools", "true3", false).0);
    // ASSERT_TRUE(ini.GetBoolValue("bools", "true4", false));
    assert!(ini.get_bool("bools", "true4", false).0);
    // ASSERT_TRUE(ini.GetBoolValue("bools", "true5", false));
    assert!(ini.get_bool("bools", "true5", false).0);
    // ASSERT_TRUE(ini.GetBoolValue("bools", "true6", false));
    assert!(ini.get_bool("bools", "true6", false).0);

    Ok(())
}

// Translated from gtest: TestBoolean.TestGetBoolValueFalse
// Source: tests/ts_boolean.cpp:36-54
// Assertion Count: 7
#[test]
fn test_translate_ts_boolean_testboolean_testgetboolvaluefalse() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // std::string input = "...";
    // SI_SimpleIniError rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let rc = ini.load_data(
        "[bools]\nfalse1 = false\nfalse2 = f\nfalse3 = no\nfalse4 = n\nfalse5 = 0\nfalse6 = off\n",
    );
    assert!(matches!(rc, Ok(())), "LoadData should return SI_OK");

    // ASSERT_FALSE(ini.GetBoolValue("bools", "false1", true));
    assert!(!ini.get_bool("bools", "false1", true).0);
    // ASSERT_FALSE(ini.GetBoolValue("bools", "false2", true));
    assert!(!ini.get_bool("bools", "false2", true).0);
    // ASSERT_FALSE(ini.GetBoolValue("bools", "false3", true));
    assert!(!ini.get_bool("bools", "false3", true).0);
    // ASSERT_FALSE(ini.GetBoolValue("bools", "false4", true));
    assert!(!ini.get_bool("bools", "false4", true).0);
    // ASSERT_FALSE(ini.GetBoolValue("bools", "false5", true));
    assert!(!ini.get_bool("bools", "false5", true).0);
    // ASSERT_FALSE(ini.GetBoolValue("bools", "false6", true));
    assert!(!ini.get_bool("bools", "false6", true).0);

    Ok(())
}

// Translated from gtest: TestBoolean.TestGetBoolValueCaseInsensitive
// Source: tests/ts_boolean.cpp:57-71
// Assertion Count: 5
#[test]
fn test_translate_ts_boolean_testboolean_testgetboolvaluecaseinsensitive() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // std::string input = "...";
    // SI_SimpleIniError rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let rc = ini.load_data(
        "[bools]\nupper = TRUE\nmixed = YeS\nlower = false\ncaps = NO\n",
    );
    assert!(matches!(rc, Ok(())), "LoadData should return SI_OK");

    // ASSERT_TRUE(ini.GetBoolValue("bools", "upper", false));
    assert!(ini.get_bool("bools", "upper", false).0);
    // ASSERT_TRUE(ini.GetBoolValue("bools", "mixed", false));
    assert!(ini.get_bool("bools", "mixed", false).0);
    // ASSERT_FALSE(ini.GetBoolValue("bools", "lower", true));
    assert!(!ini.get_bool("bools", "lower", true).0);
    // ASSERT_FALSE(ini.GetBoolValue("bools", "caps", true));
    assert!(!ini.get_bool("bools", "caps", true).0);

    Ok(())
}

// Translated from gtest: TestBoolean.TestGetBoolValueUnrecognized
// Source: tests/ts_boolean.cpp:74-96
// Assertion Count: 9
#[test]
fn test_translate_ts_boolean_testboolean_testgetboolvalueunrecognized() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // std::string input = "...";
    // SI_SimpleIniError rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let rc = ini.load_data(
        "[bools]\ninvalid1 = maybe\ninvalid2 = 2\ninvalid3 = \ninvalid4 = enabled\n",
    );
    assert!(matches!(rc, Ok(())), "LoadData should return SI_OK");

    // ASSERT_TRUE(ini.GetBoolValue("bools", "invalid1", true));
    // ASSERT_FALSE(ini.GetBoolValue("bools", "invalid1", false));
    assert!(ini.get_bool("bools", "invalid1", true).0);
    assert!(!ini.get_bool("bools", "invalid1", false).0);

    // ASSERT_TRUE(ini.GetBoolValue("bools", "invalid2", true));
    // ASSERT_FALSE(ini.GetBoolValue("bools", "invalid2", false));
    assert!(ini.get_bool("bools", "invalid2", true).0);
    assert!(!ini.get_bool("bools", "invalid2", false).0);

    // ASSERT_TRUE(ini.GetBoolValue("bools", "invalid3", true));
    // ASSERT_FALSE(ini.GetBoolValue("bools", "invalid3", false));
    assert!(ini.get_bool("bools", "invalid3", true).0);
    assert!(!ini.get_bool("bools", "invalid3", false).0);

    // ASSERT_TRUE(ini.GetBoolValue("bools", "invalid4", true));
    // ASSERT_FALSE(ini.GetBoolValue("bools", "invalid4", false));
    assert!(ini.get_bool("bools", "invalid4", true).0);
    assert!(!ini.get_bool("bools", "invalid4", false).0);

    Ok(())
}

// Translated from gtest: TestBoolean.TestGetBoolValueMissing
// Source: tests/ts_boolean.cpp:99-110
// Assertion Count: 5
#[test]
fn test_translate_ts_boolean_testboolean_testgetboolvaluemissing() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // std::string input = "[bools]\n";
    // SI_SimpleIniError rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[bools]\n");
    assert!(matches!(_result, Ok(_)));

    // ASSERT_TRUE(ini.GetBoolValue("bools", "missing", true));
    // ASSERT_FALSE(ini.GetBoolValue("bools", "missing", false));
    assert!(ini.get_bool("bools", "missing", true).0);
    assert!(!ini.get_bool("bools", "missing", false).0);

    // ASSERT_TRUE(ini.GetBoolValue("missing_section", "key", true));
    // ASSERT_FALSE(ini.GetBoolValue("missing_section", "key", false));
    assert!(ini.get_bool("missing_section", "key", true).0);
    assert!(!ini.get_bool("missing_section", "key", false).0);

    Ok(())
}

// Translated from gtest: TestBoolean.TestSetBoolValueFormat
// Source: tests/ts_boolean.cpp:141-152
// Assertion Count: 2
#[test]
fn test_translate_ts_boolean_testboolean_testsetboolvalueformat() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // ini.SetBoolValue("bools", "enabled", true);
    // ini.SetBoolValue("bools", "disabled", false);
    ini.set_bool("bools", "enabled", true)?;
    ini.set_bool("bools", "disabled", false)?;

    // std::string output;
    // SI_SimpleIniError rc = ini.Save(output);
    // ASSERT_EQ(rc, SI_OK);
    let output  = ini.save_string(false)?;

    // EXPECT_NE(output.find("enabled = true"), std::string::npos);
    // EXPECT_NE(output.find("disabled = false"), std::string::npos);
    assert!(output.contains("enabled = true"), "missing 'enabled = true' in output: {output}");
    assert!(output.contains("disabled = false"), "missing 'disabled = false' in output: {output}");

    Ok(())
}

// Translated from gtest: TestBoolean.TestGetBoolValueWhitespace
// Source: tests/ts_boolean.cpp:155-165
// Assertion Count: 3
#[test]
fn test_translate_ts_boolean_testboolean_testgetboolvaluewhitespace() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // std::string input = "...";
    // SI_SimpleIniError rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[bools]\npadded =   true   \ntabs =\tfalse\t\n");
    assert!(matches!(_result, Ok(_)));

    // ASSERT_TRUE(ini.GetBoolValue("bools", "padded", false));
    assert!(ini.get_bool("bools", "padded", false).0);
    // ASSERT_FALSE(ini.GetBoolValue("bools", "tabs", true));
    assert!(!ini.get_bool("bools", "tabs", true).0);

    Ok(())
}

// Translated from gtest: TestBoolean.TestBooleanMultikey
// Source: tests/ts_boolean.cpp:168-188
// Assertion Count: 4
#[test]
fn test_translate_ts_boolean_testboolean_testbooleanmultikey() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // ini.SetMultiKey(true);
    ini.set_multi_key(true).unwrap();

    // std::string input = "...";
    // SI_SimpleIniError rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[bools]\nflag = true\nflag = false\nflag = yes\n");
    assert!(matches!(_result, Ok(_)));

    // bool hasMultiple = false;
    // bool result = ini.GetBoolValue("bools", "flag", false, &hasMultiple);
    // ASSERT_TRUE(result); ASSERT_TRUE(hasMultiple);
    let (result, has_multiple) = ini.get_bool("bools", "flag", false);
    assert!(result);
    assert!(has_multiple);

    // CSimpleIniA::TNamesDepend values;
    // ini.GetAllValues("bools", "flag", values);
    // ASSERT_EQ(values.size(), 3u);
    let values = ini.get_all_values("bools", "flag")?;
    assert_eq!(values.len(), 3);

    Ok(())
}

// Translated from gtest: TestBoolean.TestBooleanRoundtrip
// Source: tests/ts_boolean.cpp:213-231
// Assertion Count: 3
#[test]
fn test_translate_ts_boolean_testboolean_testbooleanroundtrip() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // ini.SetBoolValue("test", "bool1", true);
    ini.set_bool("test", "bool1", true)?;
    // ini.SetBoolValue("test", "bool2", false);
    ini.set_bool("test", "bool2", false)?;
    // ini.SetBoolValue("test", "bool3", true);
    ini.set_bool("test", "bool3", true)?;

    // std::string output;
    // SI_SimpleIniError rc = ini.Save(output);
    // ASSERT_EQ(rc, SI_OK);
    let output  = ini.save_string(false)?;

    // CSimpleIniA ini2;
    // ini2.SetUnicode();
    // rc = ini2.LoadData(output);
    // ASSERT_EQ(rc, SI_OK);
    let mut ini2 = simpleini_sys::SimpleIni::new(false, false, false)?;
    ini2.set_unicode(true).unwrap();
    let _ret = ini2.load_data(&output);

    // ASSERT_TRUE(ini2.GetBoolValue("test", "bool1", false));
    // ASSERT_FALSE(ini2.GetBoolValue("test", "bool2", true));
    // ASSERT_TRUE(ini2.GetBoolValue("test", "bool3", false));
    assert!(ini2.get_bool("test", "bool1", false).0);
    assert!(!ini2.get_bool("test", "bool2", true).0);
    assert!(ini2.get_bool("test", "bool3", false).0);

    Ok(())
}

// Translated from gtest: TestBoolean.TestBoolValueOfTypo
// Source: tests/ts_boolean.cpp:234-243
// Assertion Count: 2
#[test]
fn test_translate_ts_boolean_testboolean_testboolvalueoftypo() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // std::string input = "[bools]\ntypo = of\n";
    // SI_SimpleIniError rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[bools]\ntypo = of\n");
    assert!(matches!(_result, Ok(_)));

    // ASSERT_FALSE(ini.GetBoolValue("bools", "typo", true));
    // "of" is recognized as false (documented quirk)
    assert!(!ini.get_bool("bools", "typo", true).0);

    Ok(())
}

// Translated from gtest: TestBoolean.TestSetBoolValue
// Source: tests/ts_boolean.cpp:113-125
// Assertion Count: 3
#[test]
fn test_translate_ts_boolean_testboolean_testsetboolvalue() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    // SI_Error rc = ini.SetBoolValue("bools", "value1", true);
    // ASSERT_EQ(rc, SI_INSERTED);
    let result = ini.set_bool_ex_rc("bools", "value1", true, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    // bool result = ini.GetBoolValue("bools", "value1", false);
    // ASSERT_TRUE(result);
    assert!(ini.get_bool("bools", "value1", false).0);
    // rc = ini.SetBoolValue("bools", "value2", false);
    // ASSERT_EQ(rc, SI_INSERTED);
    let result = ini.set_bool_ex_rc("bools", "value2", false, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    Ok(())
}

// Translated from gtest: TestBoolean.TestSetBoolValueUpdate
// Source: tests/ts_boolean.cpp:128-138
// Assertion Count: 3
#[test]
fn test_translate_ts_boolean_testboolean_testsetboolvalueupdate() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let result = ini.set_bool_ex_rc("bools", "toggle", true, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    assert!(ini.get_bool("bools", "toggle", false).0);
    let result = ini.set_bool_ex_rc("bools", "toggle", false, false);
    assert_eq!(result?, SimpleIniError::UPDATED);
    Ok(())
}

// Translated from gtest: TestBoolean.TestSetBoolValueForceReplace
// Source: tests/ts_boolean.cpp:191-210
// Assertion Count: 4
#[test]
fn test_translate_ts_boolean_testboolean_testsetboolvalueforcereplace() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_multi_key(true).unwrap();
    let _result  = ini.load_data("[bools]\nvalue = true\nvalue = false\n");
    assert!(matches!(_result, Ok(_)));

    let result = ini.set_bool_ex_rc("bools", "value", true, true);
    assert_eq!(result?, SimpleIniError::UPDATED);
    let (result, has_multiple) = ini.get_bool("bools", "value", false);
    assert!(result);
    assert!(!has_multiple);
    Ok(())
}