// tests/translated_cases/tests/ts_numeric_translated.rs
// Translated from legacy test file: tests/ts_numeric.cpp

use simpleini_sys::{SimpleIni, SimpleIniError};

// Translated from gtest: TestNumeric.TestGetLongValuePositive
// Source: tests/ts_numeric.cpp:18-35
// Assertion Count: 4
#[test]
fn test_translate_ts_numeric_testnumeric_testgetlongvaluepositive() -> Result<(), SimpleIniError> {
    // class TestNumeric SetUp: ini.SetUnicode()
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[numbers]\npositive = 42\nzero = 0\nnegative = -123\n");
    assert!(matches!(_result, Ok(_)));

    // long result = ini.GetLongValue("numbers", "positive", 0);
    // ASSERT_EQ(result, 42);
    assert_eq!(ini.get_long("numbers", "positive", 0).0, 42);

    // result = ini.GetLongValue("numbers", "zero", -1);
    // ASSERT_EQ(result, 0);
    assert_eq!(ini.get_long("numbers", "zero", -1).0, 0);

    // result = ini.GetLongValue("numbers", "negative", 0);
    // ASSERT_EQ(result, -123);
    assert_eq!(ini.get_long("numbers", "negative", 0).0, -123);

    Ok(())
}

// Translated from gtest: TestNumeric.TestGetLongValueHex
// Source: tests/ts_numeric.cpp:38-55
// Assertion Count: 4
#[test]
fn test_translate_ts_numeric_testnumeric_testgetlongvaluehex() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[numbers]\nhex1 = 0xFF\nhex2 = 0x10\nhex3 = 0x12345678\n");
    assert!(matches!(_result, Ok(_)));

    // ASSERT_EQ(result, 0xFF);
    assert_eq!(ini.get_long("numbers", "hex1", 0).0, 0xFF);

    // ASSERT_EQ(result, 0x10);
    assert_eq!(ini.get_long("numbers", "hex2", 0).0, 0x10);

    // ASSERT_EQ(result, 0x12345678);
    assert_eq!(ini.get_long("numbers", "hex3", 0).0, 0x12345678);

    Ok(())
}

// Translated from gtest: TestNumeric.TestGetLongValueInvalid
// Source: tests/ts_numeric.cpp:58-77
// Assertion Count: 4
#[test]
fn test_translate_ts_numeric_testnumeric_testgetlongvalueinvalid() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[numbers]\ntext = hello\nempty = \npartial = 123abc\n");
    assert!(matches!(_result, Ok(_)));

    // long result = ini.GetLongValue("numbers", "text", 999);
    // ASSERT_EQ(result, 999);
    assert_eq!(ini.get_long("numbers", "text", 999).0, 999);

    // result = ini.GetLongValue("numbers", "empty", 999);
    // ASSERT_EQ(result, 999);
    assert_eq!(ini.get_long("numbers", "empty", 999).0, 999);

    // result = ini.GetLongValue("numbers", "partial", 999);
    // ASSERT_EQ(result, 999);
    assert_eq!(ini.get_long("numbers", "partial", 999).0, 999);

    Ok(())
}

// Translated from gtest: TestNumeric.TestGetLongValueMissing
// Source: tests/ts_numeric.cpp:80-91
// Assertion Count: 3
#[test]
fn test_translate_ts_numeric_testnumeric_testgetlongvaluemissing() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[numbers]\n");
    assert!(matches!(_result, Ok(_)));

    // ASSERT_EQ(result, 777);
    assert_eq!(ini.get_long("numbers", "missing", 777).0, 777);

    // ASSERT_EQ(result, 888);
    assert_eq!(ini.get_long("missing_section", "key", 888).0, 888);

    Ok(())
}

// Translated from gtest: TestNumeric.TestGetDoubleValue
// Source: tests/ts_numeric.cpp:136-161
// Assertion Count: 5
#[test]
fn test_translate_ts_numeric_testnumeric_testgetdoublevalue() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _ret = ini.load_data(
        "[floats]\npi = 3.14159\nnegative = -2.5\ninteger = 42.0\nscientific = 1.23e-4\nzero = 0.0\n",
    );

    // ASSERT_NEAR(result, 3.14159, 0.00001);
    let (val, _) = ini.get_double("floats", "pi", 0.0);
    assert!((val - 3.14159).abs() < 0.00001);

    // ASSERT_NEAR(result, -2.5, 0.00001);
    let (val, _) = ini.get_double("floats", "negative", 0.0);
    assert!((val - (-2.5)).abs() < 0.00001);

    // ASSERT_NEAR(result, 42.0, 0.00001);
    let (val, _) = ini.get_double("floats", "integer", 0.0);
    assert!((val - 42.0).abs() < 0.00001);

    // ASSERT_NEAR(result, 1.23e-4, 0.000001);
    let (val, _) = ini.get_double("floats", "scientific", 0.0);
    assert!((val - 1.23e-4).abs() < 0.000001);

    // ASSERT_NEAR(result, 0.0, 0.00001);
    let (val, _) = ini.get_double("floats", "zero", 1.0);
    assert!((val - 0.0).abs() < 0.00001);

    Ok(())
}

// Translated from gtest: TestNumeric.TestGetDoubleValueInvalid
// Source: tests/ts_numeric.cpp:164-177
// Assertion Count: 3
#[test]
fn test_translate_ts_numeric_testnumeric_testgetdoublevalueinvalid() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[floats]\ntext = not_a_number\nempty = \n");
    assert!(matches!(_result, Ok(_)));

    // ASSERT_NEAR(result, 99.9, 0.00001);
    let (val, _) = ini.get_double("floats", "text", 99.9);
    assert!((val - 99.9).abs() < 0.00001);

    // ASSERT_NEAR(result, 88.8, 0.00001);
    let (val, _) = ini.get_double("floats", "empty", 88.8);
    assert!((val - 88.8).abs() < 0.00001);

    Ok(())
}

// Translated from gtest: TestNumeric.TestMultikeyNumeric
// Source: tests/ts_numeric.cpp:211-231
// Assertion Count: 4
#[test]
fn test_translate_ts_numeric_testnumeric_testmultikeynumeric() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // ini.SetMultiKey(true);
    ini.set_multi_key(true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[numbers]\nvalue = 10\nvalue = 20\nvalue = 30\n");
    assert!(matches!(_result, Ok(_)));

    // long result = ini.GetLongValue("numbers", "value", 0, &hasMultiple);
    // ASSERT_EQ(result, 10);
    // ASSERT_TRUE(hasMultiple);
    let (result, has_multiple) = ini.get_long("numbers", "value", 0);
    assert_eq!(result, 10);
    assert!(has_multiple);

    // ini.GetAllValues("numbers", "value", values);
    // ASSERT_EQ(values.size(), 3u);
    let values = ini.get_all_values("numbers", "value")?;
    assert_eq!(values.len(), 3);

    Ok(())
}

// Translated from gtest: TestNumeric.TestNumericWhitespace
// Source: tests/ts_numeric.cpp:271-284
// Assertion Count: 3
#[test]
fn test_translate_ts_numeric_testnumeric_testnumericwhitespace() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let _result  = ini.load_data("[numbers]\npadded =   42   \ntabs =\t123\t\n");
    assert!(matches!(_result, Ok(_)));

    // ASSERT_EQ(result, 42);
    assert_eq!(ini.get_long("numbers", "padded", 0).0, 42);

    // ASSERT_EQ(result, 123);
    assert_eq!(ini.get_long("numbers", "tabs", 0).0, 123);

    Ok(())
}

// Translated from gtest: TestNumeric.TestNumericRoundtrip
// Source: tests/ts_numeric.cpp:287-307
// Assertion Count: 4
#[test]
fn test_translate_ts_numeric_testnumeric_testnumericroundtrip() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // ini.SetLongValue("test", "long1", 12345);
    // ini.SetLongValue("test", "long2", -67890);
    // ini.SetDoubleValue("test", "double1", 3.14159);
    // ini.SetDoubleValue("test", "double2", -2.71828);
    ini.set_long("test", "long1", 12345)?;
    ini.set_long("test", "long2", -67890)?;
    ini.set_double("test", "double1", 3.14159)?;
    ini.set_double("test", "double2", -2.71828)?;

    // ini.Save(output);
    // ASSERT_EQ(rc, SI_OK);
    let output  = ini.save_string(false)?;

    // CSimpleIniA ini2;
    // ini2.SetUnicode();
    // rc = ini2.LoadData(output);
    // ASSERT_EQ(rc, SI_OK);
    let mut ini2 = simpleini_sys::SimpleIni::new(false, false, false)?;
    ini2.set_unicode(true).unwrap();
    let _ret = ini2.load_data(&output);

    // ASSERT_EQ(ini2.GetLongValue("test", "long1", 0), 12345);
    assert_eq!(ini2.get_long("test", "long1", 0).0, 12345);
    // ASSERT_EQ(ini2.GetLongValue("test", "long2", 0), -67890);
    assert_eq!(ini2.get_long("test", "long2", 0).0, -67890);
    // ASSERT_NEAR(ini2.GetDoubleValue("test", "double1", 0.0), 3.14159, 0.00001);
    let (val, _) = ini2.get_double("test", "double1", 0.0);
    assert!((val - 3.14159).abs() < 0.00001);
    // ASSERT_NEAR(ini2.GetDoubleValue("test", "double2", 0.0), -2.71828, 0.00001);
    let (val, _) = ini2.get_double("test", "double2", 0.0);
    assert!((val - (-2.71828)).abs() < 0.00001);

    Ok(())
}

// Translated from gtest: TestNumeric.TestSetLongValue
// Source: tests/ts_numeric.cpp:94-107
// Assertion Count: 4
#[test]
fn test_translate_ts_numeric_testnumeric_testsetlongvalue() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let result = ini.set_long_ex_rc("numbers", "value1", 12345, false, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    assert_eq!(ini.get_long("numbers", "value1", 0).0, 12345);
    let result = ini.set_long_ex_rc("numbers", "value1", 67890, false, false);
    assert_eq!(result?, SimpleIniError::UPDATED);
    assert_eq!(ini.get_long("numbers", "value1", 0).0, 67890);
    Ok(())
}

// Translated from gtest: TestNumeric.TestSetLongValueHex
// Source: tests/ts_numeric.cpp:110-124
// Assertion Count: 3
#[test]
fn test_translate_ts_numeric_testnumeric_testsetlongvaluehex() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let result = ini.set_long_ex_rc("numbers", "hexval", 255, true, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    let output  = ini.save_string(false)?;

    assert!(output.contains("0xff"), "Output should contain hex: {output}");
    assert_eq!(ini.get_long("numbers", "hexval", 0).0, 255);
    Ok(())
}

// Translated from gtest: TestNumeric.TestSetLongValueNegative
// Source: tests/ts_numeric.cpp:127-133
// Assertion Count: 2
#[test]
fn test_translate_ts_numeric_testnumeric_testsetlongvaluenegative() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let result = ini.set_long_ex_rc("numbers", "negative", -9999, false, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    assert_eq!(ini.get_long("numbers", "negative", 0).0, -9999);
    Ok(())
}

// Translated from gtest: TestNumeric.TestSetDoubleValue
// Source: tests/ts_numeric.cpp:180-193
// Assertion Count: 4
#[test]
fn test_translate_ts_numeric_testnumeric_testsetdoublevalue() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let result = ini.set_double_ex_rc("floats", "value1", 3.14159, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    let (val, _) = ini.get_double("floats", "value1", 0.0);
    assert!((val - 3.14159).abs() < 0.00001);
    let result = ini.set_double_ex_rc("floats", "value1", 2.71828, false);
    assert_eq!(result?, SimpleIniError::UPDATED);
    let (val, _) = ini.get_double("floats", "value1", 0.0);
    assert!((val - 2.71828).abs() < 0.00001);
    Ok(())
}

// Translated from gtest: TestNumeric.TestSetDoubleValueFormats
// Source: tests/ts_numeric.cpp:196-208
// Assertion Count: 4
#[test]
fn test_translate_ts_numeric_testnumeric_testsetdoublevalueformats() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let result = ini.set_double_ex_rc("floats", "negative", -123.456, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    let (val, _) = ini.get_double("floats", "negative", 0.0);
    assert!((val - (-123.456)).abs() < 0.0001);
    let result = ini.set_double_ex_rc("floats", "tiny", 0.000001, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    let (val, _) = ini.get_double("floats", "tiny", 0.0);
    assert!((val - 0.000001).abs() < 0.0000001);
    Ok(())
}

// Translated from gtest: TestNumeric.TestSetLongValueForceReplace
// Source: tests/ts_numeric.cpp:234-253
// Assertion Count: 3
#[test]
fn test_translate_ts_numeric_testnumeric_testsetlongvalueforcereplace() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_multi_key(true).unwrap();
    let _ret = ini.load_data("[numbers]
value = 10
value = 20
");
    let result = ini.set_long_ex_rc("numbers", "value", 999, false, true);
    assert_eq!(result?, SimpleIniError::UPDATED);
    let (result, has_multiple) = ini.get_long("numbers", "value", 0);
    assert_eq!(result, 999);
    assert!(!has_multiple);
    Ok(())
}

// Translated from gtest: TestNumeric.TestExtremeValues
// Source: tests/ts_numeric.cpp:256-268
// Assertion Count: 4
#[test]
fn test_translate_ts_numeric_testnumeric_testextremevalues() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    let result = ini.set_long_ex_rc("numbers", "max", i64::MAX, false, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    let result = ini.set_long_ex_rc("numbers", "min", i64::MIN, false, false);
    assert_eq!(result?, SimpleIniError::INSERTED);
    assert_eq!(ini.get_long("numbers", "max", 0).0, i64::MAX);
    assert_eq!(ini.get_long("numbers", "min", 0).0, i64::MIN);
    Ok(())
}