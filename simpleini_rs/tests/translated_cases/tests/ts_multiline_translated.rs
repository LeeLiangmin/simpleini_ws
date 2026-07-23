// tests/translated_cases/tests/ts_multiline_translated.rs
// Translated from legacy test file: tests/ts_multiline.cpp

use simpleini_rs::{SimpleIni, SimpleIniError};

fn helper_setup() -> Result<SimpleIni, SimpleIniError> {
    let mut ini = SimpleIni::new(false, false, true).unwrap(); // multiline=true
    ini.set_unicode(true).unwrap();
    Ok(ini)
}

// Translated from gtest: TestMultiline.TestBasicMultiline
// Source: tests/ts_multiline.cpp:19-35
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testbasicmultiline() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data("[section]\nkey = <<<END\nLine 1\nLine 2\nLine 3\nEND\n");
    assert!(matches!(_result, Ok(_)));

    let (value, _) = ini.get_value("section", "key").expect("key should exist");
    assert_eq!(value, "Line 1\nLine 2\nLine 3");
    Ok(())
}

// Translated from gtest: TestMultiline.TestDifferentEndTags
// Source: tests/ts_multiline.cpp:38-56
// Assertion Count: 4
#[test]
fn test_translate_ts_multiline_testmultiline_testdifferentendtags() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result  = ini.load_data("[section]\nkey1 = <<<EOF\ncontent1\nEOF\nkey2 = <<<MARKER\ncontent2\nMARKER\nkey3 = <<<123\ncontent3\n123\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "content1"
    );
    assert_eq!(
        ini.get_value("section", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "content2"
    );
    assert_eq!(
        ini.get_value("section", "key3")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "content3"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineEmpty
// Source: tests/ts_multiline.cpp:59-72
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilineempty() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data("[section]\nkey = <<<END\n\nEND\n");
    assert!(matches!(_result, Ok(_)));

    let (value, _) = ini.get_value("section", "key").expect("key should exist");
    assert_eq!(value, "");
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineEmptyLines
// Source: tests/ts_multiline.cpp:75-89
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilineemptylines() -> Result<(), SimpleIniError>
{
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data("[section]\nkey = <<<END\n\ncontent\n\nEND\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "\ncontent\n"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineSpecialChars
// Source: tests/ts_multiline.cpp:92-110
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilinespecialchars(
) -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result  = ini.load_data("[section]\nkey = <<<END\nLine with = equals\nLine with # hash\nLine with ; semicolon\nLine with [brackets]\nEND\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "Line with = equals\nLine with # hash\nLine with ; semicolon\nLine with [brackets]"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineEndTagInContent
// Source: tests/ts_multiline.cpp:113-130
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilineendtagincontent(
) -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result  = ini.load_data("[section]\nkey = <<<END\nThis line has END in it\n  END with leading spaces\nEND with trailing text after\nEND\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "This line has END in it\n  END with leading spaces\nEND with trailing text after"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineRoundtrip
// Source: tests/ts_multiline.cpp:143-168
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilineroundtrip() -> Result<(), SimpleIniError>
{
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data("[section]\nkey = <<<END\nLine 1\nLine 2\nLine 3\nEND\n");
    assert!(matches!(_result, Ok(_)));

    let output = ini.save_string(false)?;

    let mut ini2 = SimpleIni::new(false, false, true).unwrap();
    ini2.set_unicode(true).unwrap();
    let _ret = ini2.load_data(&output);
    assert_eq!(
        ini2.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "Line 1\nLine 2\nLine 3"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultipleMultiline
// Source: tests/ts_multiline.cpp:171-187
// Assertion Count: 4
#[test]
fn test_translate_ts_multiline_testmultiline_testmultiplemultiline() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result  = ini.load_data("[section]\nkey1 = <<<END1\nContent 1\nEND1\nkey2 = regular value\nkey3 = <<<END3\nContent 3\nEND3\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "Content 1"
    );
    assert_eq!(
        ini.get_value("section", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "regular value"
    );
    assert_eq!(
        ini.get_value("section", "key3")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "Content 3"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineDisabled
// Source: tests/ts_multiline.cpp:190-208
// Assertion Count: 1
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilinedisabled() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini2 = SimpleIni::new(false, false, false).unwrap();
    ini2.set_unicode(true).unwrap();
    let _ret = ini2.load_data("[section]\nkey = <<<END\nLine 1\nEND\n");
    let (value, _) = ini2.get_value("section", "key").expect("key should exist");
    assert!(
        value.contains("<<<"),
        "Value should contain <<<, got: {value}"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineWhitespace
// Source: tests/ts_multiline.cpp:211-225
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilinewhitespace() -> Result<(), SimpleIniError>
{
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data(
        "[section]\nkey = <<<END\n\tTabbed line\n    Spaced line\nMixed\t \twhitespace\nEND\n",
    );
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "\tTabbed line\n    Spaced line\nMixed\t \twhitespace"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineUnicode
// Source: tests/ts_multiline.cpp:228-242
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilineunicode() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let input = "[section]\nkey = <<<END\n日本語\n한국어\n中文\nEND\n";
    let _result = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "日本語\n한국어\n中文"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestVeryLongMultiline
// Source: tests/ts_multiline.cpp:245-259
// Assertion Count: 1
#[test]
fn test_translate_ts_multiline_testmultiline_testverylongmultiline() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let mut long_content = vec![];
    for i in 0..1000 {
        long_content.extend_from_slice(format!("Line {i}\n").as_bytes());
    }
    long_content.pop();
    let long_content = std::str::from_utf8(&long_content).unwrap().to_string();
    let _set_result = ini.set_value("section", Some("key"), Some(&long_content));
    let _ = _set_result.unwrap();
    // C++: ASSERT_STREQ(value, longContent.c_str())
    let (val, _) = ini.get_value("section", "key").expect("key should exist");
    assert_eq!(val, long_content);
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineTagSpaces
// Source: tests/ts_multiline.cpp:262-273
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilinetagspaces() -> Result<(), SimpleIniError>
{
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data("[section]\nkey = <<<END\ncontent\nEND  \n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "content"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineEmptySection
// Source: tests/ts_multiline.cpp:276-286
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilineemptysection(
) -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data("key = <<<END\ncontent\nEND\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("", "key").map(|(v, _)| v).unwrap_or(""),
        "content"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineWindowsNewlines
// Source: tests/ts_multiline.cpp:289-303
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilinewindowsnewlines(
) -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data("[section]\r\nkey = <<<END\r\nLine 1\r\nLine 2\r\nEND\r\n");
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "Line 1\nLine 2"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineBeforeSection
// Source: tests/ts_multiline.cpp:306-321
// Assertion Count: 3
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilinebeforesection(
) -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data(
        "[section1]\nkey = <<<END\nmultiline\ncontent\nEND\n\n[section2]\nkey2 = value2\n",
    );
    assert!(matches!(_result, Ok(_)));

    assert_eq!(
        ini.get_value("section1", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "multiline\ncontent"
    );
    assert_eq!(
        ini.get_value("section2", "key2")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value2"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMalformedMultilineMissingEnd
// Source: tests/ts_multiline.cpp:324-335
// Assertion Count: 3
#[test]
fn test_translate_ts_multiline_testmultiline_testmalformedmultilinemissingend(
) -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data("[section]\nkey = <<<END\ncontent\n[section2]\n");
    assert!(matches!(_result, Ok(_)));

    assert!(
        ini.get_section("section2")?.is_empty(),
        "section2 should not exist"
    );
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "content\n[section2]\n"
    );
    Ok(())
}

// Translated from gtest: TestMultiline.TestMultilineEmptyTag
// Source: tests/ts_multiline.cpp:338-348
// Assertion Count: 1
#[test]
fn test_translate_ts_multiline_testmultiline_testmultilineemptytag() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = helper_setup().unwrap();
    let _result = ini.load_data("[section]\nkey = <<<\ncontent\n\n");
    assert!(matches!(_result, Ok(_)));

    Ok(())
}

// Translated from gtest: TestMultiline.TestSetValueMultiline
// Source: tests/ts_multiline.cpp:133-140
// Assertion Count: 2
#[test]
fn test_translate_ts_multiline_testmultiline_testsetvaluemultiline() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = SimpleIni::new(false, false, true).unwrap();
    ini.set_unicode(true).unwrap();
    let multiline = "Line 1\nLine 2\nLine 3";
    let ret = ini.set_value_rc("section", Some("key"), Some(multiline))?;
    assert_eq!(ret, SimpleIniError::INSERTED);
    assert_eq!(
        ini.get_value("section", "key")
            .map(|(v, _)| v)
            .unwrap_or(""),
        multiline
    );
    Ok(())
}
