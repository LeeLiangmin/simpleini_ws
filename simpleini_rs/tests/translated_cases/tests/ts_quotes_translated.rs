// tests/translated_cases/tests/ts_quotes_translated.rs
// Translated from legacy test file: tests/ts_quotes.cpp

use simpleini_rs::{SimpleIni, SimpleIniError};

// Translated from gtest: TestQuotes.TestEmpty
// Source: tests/ts_quotes.cpp:18-45
// Assertion Count: 5
#[test]
fn test_translate_ts_quotes_testquotes_testempty() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_quotes(true).unwrap();

    let input = "[section]\nkey1 = \"\"\nkey2 = \n";
    let _result = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    let (v, _) = ini.get_value("section", "key1").expect("key1 should exist");
    assert_eq!(v, "");
    let (v, _) = ini.get_value("section", "key2").expect("key2 should exist");
    assert_eq!(v, "");

    let _result = ini.save_string(false);
    assert!(matches!(_result, Ok(_)));

    let output = ini.save_string(false)?.replace('\r', "");
    let expect = "[section]\nkey1 = \nkey2 = \n";
    assert_eq!(output, expect);
    Ok(())
}

// Translated from gtest: TestQuotes.TestEmptyDisabled
// Source: tests/ts_quotes.cpp:47-69
// Assertion Count: 5
#[test]
fn test_translate_ts_quotes_testquotes_testemptydisabled() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_quotes(false).unwrap();

    let input = "[section]\nkey1 = \"\"\nkey2 = \n";
    let _result = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    let (v, _) = ini.get_value("section", "key1").expect("key1 should exist");
    assert_eq!(v, "\"\"");
    let (v, _) = ini.get_value("section", "key2").expect("key2 should exist");
    assert_eq!(v, "");

    let _result = ini.save_string(false);
    assert!(matches!(_result, Ok(_)));

    let output = ini.save_string(false)?.replace('\r', "");
    assert_eq!(output, input);
    Ok(())
}

// Translated from gtest: TestQuotes.TestGeneral
// Source: tests/ts_quotes.cpp:71-127
// Assertion Count: 11
#[test]
fn test_translate_ts_quotes_testquotes_testgeneral() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_quotes(true).unwrap();

    let input = "[section]\nkey1 = foo\nkey2 = \"foo\"\nkey3 =  foo \nkey4 = \" foo \"\nkey5 = \"foo\nkey6 = foo\"\nkey7 =  foo \" foo \nkey8 =  \" foo \" foo \" \n";
    let _result = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "foo"
    );
    assert_eq!(
        ini.get_value("section", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "foo"
    );
    assert_eq!(
        ini.get_value("section", "key3")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "foo"
    );
    assert_eq!(
        ini.get_value("section", "key4")
            .map(|(v, _)| v)
            .unwrap_or(""),
        " foo "
    );
    assert_eq!(
        ini.get_value("section", "key5")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "\"foo"
    );
    assert_eq!(
        ini.get_value("section", "key6")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "foo\""
    );
    assert_eq!(
        ini.get_value("section", "key7")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "foo \" foo"
    );
    assert_eq!(
        ini.get_value("section", "key8")
            .map(|(v, _)| v)
            .unwrap_or(""),
        " foo \" foo "
    );

    let _result = ini.save_string(false);
    assert!(matches!(_result, Ok(_)));

    let output = ini.save_string(false)?.replace('\r', "");
    let expect = "[section]\nkey1 = foo\nkey2 = foo\nkey3 = foo\nkey4 = \" foo \"\nkey5 = \"foo\nkey6 = foo\"\nkey7 = foo \" foo\nkey8 = \" foo \" foo \"\n";
    assert_eq!(output, expect);
    Ok(())
}

// Translated from gtest: TestQuotes.TestGeneralDisabled
// Source: tests/ts_quotes.cpp:129-185
// Assertion Count: 11
#[test]
fn test_translate_ts_quotes_testquotes_testgeneraldisabled() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_quotes(false).unwrap();

    let input = "[section]\nkey1 = foo\nkey2 = \"foo\"\nkey3 =  foo \nkey4 = \" foo \"\nkey5 = \"foo\nkey6 = foo\"\nkey7 =  foo \" foo \nkey8 =  \" foo \" foo \" \n";
    let _result = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    let _result = ini.save_string(false);
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "foo"
    );
    assert_eq!(
        ini.get_value("section", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "\"foo\""
    );
    assert_eq!(
        ini.get_value("section", "key3")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "foo"
    );
    assert_eq!(
        ini.get_value("section", "key4")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "\" foo \""
    );
    assert_eq!(
        ini.get_value("section", "key5")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "\"foo"
    );
    assert_eq!(
        ini.get_value("section", "key6")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "foo\""
    );
    assert_eq!(
        ini.get_value("section", "key7")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "foo \" foo"
    );
    assert_eq!(
        ini.get_value("section", "key8")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "\" foo \" foo \""
    );

    let output = ini.save_string(false)?.replace('\r', "");
    let expect = "[section]\nkey1 = foo\nkey2 = \"foo\"\nkey3 = foo\nkey4 = \" foo \"\nkey5 = \"foo\nkey6 = foo\"\nkey7 = foo \" foo\nkey8 = \" foo \" foo \"\n";
    assert_eq!(output, expect);
    Ok(())
}
