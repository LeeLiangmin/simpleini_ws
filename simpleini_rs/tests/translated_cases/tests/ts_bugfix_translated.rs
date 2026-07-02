// tests/translated_cases/tests/ts_bugfix_translated.rs
// Translated from legacy test file: tests/ts_bugfix.cpp

use simpleini_sys::{SimpleIni, SimpleIniError};

// Translated from gtest: TestBugFix.TestEmptySection
// Source: tests/ts_bugfix.cpp:4-25
// Assertion Count: 1
#[test]
fn test_translate_ts_bugfix_testbugfix_testemptysection() -> Result<(), SimpleIniError> {
    // CSimpleIniA ini;
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();

    // ini.SetValue("foo", "skey", "sval");
    // ini.SetValue("", "rkey", "rval");
    // ini.SetValue("bar", "skey", "sval");
    ini.set_value("foo", Some("skey"), Some("sval"))?;
    ini.set_value("", Some("rkey"), Some("rval"))?;
    ini.set_value("bar", Some("skey"), Some("sval"))?;

    // ini.Save(output);
    // output.erase(std::remove(output.begin(), output.end(), '\r'), output.end());
    // ASSERT_STREQ(expected.c_str(), output.c_str());
    ini.save_string(false)?;

    let output  = ini.save_string(false)?.replace('\r', "");

    let expected = "rkey = rval\n\n\n[foo]\nskey = sval\n\n\n[bar]\nskey = sval\n";
    assert_eq!(output, expected);

    Ok(())
}

// Translated from gtest: TestBugFix.TestMultiLineIgnoreTrailSpace0
// Source: tests/ts_bugfix.cpp:27-60
// Assertion Count: 2
#[test]
fn test_translate_ts_bugfix_testbugfix_testmultilineignoretrailspace0() -> Result<(), SimpleIniError> {
    // CSimpleIniA ini(true, false, multiline=true);
    let mut ini = simpleini_sys::SimpleIni::new(true, false, true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let input = "; multiline values\nkey = <<<EOS\nThis is a\nmultiline value\nand it ends.\nEOS\n\n[section]\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    // ini.Save(output);
    // output.erase(std::remove(output.begin(), output.end(), '\r'), output.end());
    // ASSERT_STREQ(expected.c_str(), output.c_str());
    ini.save_string(false)?;

    let output  = ini.save_string(false)?.replace('\r', "");

    let expected = "; multiline values\n\n\nkey = <<<END_OF_TEXT\nThis is a\nmultiline value\nand it ends.\nEND_OF_TEXT\n\n\n[section]\n";
    assert_eq!(output, expected);

    Ok(())
}

// Translated from gtest: TestBugFix.TestMultiLineIgnoreTrailSpace1
// Source: tests/ts_bugfix.cpp:62-95
// Assertion Count: 2
#[test]
fn test_translate_ts_bugfix_testbugfix_testmultilineignoretrailspace1() -> Result<(), SimpleIniError> {
    // CSimpleIniA ini(true, false, multiline=true);
    let mut ini = simpleini_sys::SimpleIni::new(true, false, true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let input = "; multiline values\nkey = <<<EOS\nThis is a\nmultiline value\nand it ends.\nEOS \n\n[section]\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    // ini.Save(output);
    // ASSERT_STREQ(expected.c_str(), output.c_str());
    ini.save_string(false)?;

    let output  = ini.save_string(false)?.replace('\r', "");

    let expected = "; multiline values\n\n\nkey = <<<END_OF_TEXT\nThis is a\nmultiline value\nand it ends.\nEND_OF_TEXT\n\n\n[section]\n";
    assert_eq!(output, expected);

    Ok(())
}

// Translated from gtest: TestBugFix.TestMultiLineIgnoreTrailSpace2
// Source: tests/ts_bugfix.cpp:97-130
// Assertion Count: 2
#[test]
fn test_translate_ts_bugfix_testbugfix_testmultilineignoretrailspace2() -> Result<(), SimpleIniError> {
    // CSimpleIniA ini(true, false, multiline=true);
    let mut ini = simpleini_sys::SimpleIni::new(true, false, true).unwrap();

    // SI_Error rc = ini.LoadData(input);
    // ASSERT_EQ(rc, SI_OK);
    let input = "; multiline values\nkey = <<<EOS\nThis is a\nmultiline value\nand it ends.\nEOS  \n\n[section]\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    // ini.Save(output);
    // ASSERT_STREQ(expected.c_str(), output.c_str());
    ini.save_string(false)?;

    let output  = ini.save_string(false)?.replace('\r', "");

    let expected = "; multiline values\n\n\nkey = <<<END_OF_TEXT\nThis is a\nmultiline value\nand it ends.\nEND_OF_TEXT\n\n\n[section]\n";
    assert_eq!(output, expected);

    Ok(())
}
