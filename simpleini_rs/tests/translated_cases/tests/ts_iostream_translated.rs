// tests/translated_cases/tests/ts_iostream_translated.rs
// Translated from legacy test file: tests/ts_iostream.cpp

use simpleini_rs::{SimpleIni, SimpleIniError};

// Translated from gtest: LoadFileRegression.LoadsFromFilePointer
// Source: tests/ts_iostream.cpp:62-79
// Assertion Count: 3
#[test]
fn test_translate_ts_iostream_loadfileregression_loadsfromfilepointer() -> Result<(), SimpleIniError>
{
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    // Write a test file
    let path = "/tmp/simpleini_translate_ostream_test.ini";
    ini.set_value("section", Some("key"), Some("value"))?;
    ini.save_file(path, false)?;

    // Load via FILE*
    let mut ini2 = SimpleIni::new(false, false, false)?;
    let _ret = ini2.load_file_fp(path);

    assert_eq!(
        ini2.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    assert_eq!(ini2.get_section_size("section")?, 1);
    assert!(ini2.section_exists("section"));

    let _ = std::fs::remove_file(path);
    Ok(())
}

// Translated from gtest: IostreamLoad.LoadsTextStream
// Source: tests/ts_iostream.cpp:11-16
// Assertion Count: 2
// Note: uses load_data instead of istream API (equivalent semantics)
// Translated from gtest: IostreamLoad.LoadsTextStream
// Source: tests/ts_iostream.cpp
// Assertion Count: 2
#[test]
fn test_translate_ts_iostream_iostreamload_loadstextstream() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let _result = ini.load_data("[section]\nkey = value\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value"
    );
    Ok(())
}
