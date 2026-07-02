// tests/translated_cases/tests/ts_deletion_translated.rs
// Translated from legacy test file: tests/ts_deletion.cpp

use simpleini_sys::{SimpleIni, SimpleIniError};

// Translated from gtest: TestDeletion.TestDeleteSection
// Source: tests/ts_deletion.cpp:15-37
// Assertion Count: 6
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletesection() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    let input = "[section1]\nkey1 = value1\nkey2 = value2\n\n[section2]\nkey3 = value3\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert!(ini.section_exists("section1"));
    assert!(ini.delete("section1", None, false));
    assert!(!ini.section_exists("section1"));
    assert!(ini.section_exists("section2"));
    assert!(!ini.delete("section1", None, false));
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteKey
// Source: tests/ts_deletion.cpp:40-61
// Assertion Count: 8
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletekey() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    let input = "[section]\nkey1 = value1\nkey2 = value2\nkey3 = value3\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert!(ini.key_exists("section", "key2"));
    assert!(ini.delete("section", Some("key2"), false));
    assert!(!ini.key_exists("section", "key2"));
    assert!(ini.key_exists("section", "key1"));
    assert!(ini.key_exists("section", "key3"));
    assert!(ini.section_exists("section"));
    assert_eq!(ini.get_section_size("section")?, 2);
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteKeyRemoveEmpty
// Source: tests/ts_deletion.cpp:64-79
// Assertion Count: 4
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletekeyremoveempty() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    let input = "[section]\nkey1 = value1\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert!(ini.section_exists("section"));
    assert!(ini.delete("section", Some("key1"), true));
    assert!(!ini.section_exists("section"));
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteKeyKeepEmpty
// Source: tests/ts_deletion.cpp:82-96
// Assertion Count: 4
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletekeykeepempty() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    let input = "[section]\nkey1 = value1\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert!(ini.delete("section", Some("key1"), false));
    assert!(ini.section_exists("section"));
    assert_eq!(ini.get_section_size("section")?, 0);
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteMissing
// Source: tests/ts_deletion.cpp:99-111
// Assertion Count: 3
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletemissing() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    let input = "[section]\nkey = value\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert!(!ini.delete("section", Some("missing"), false));
    assert!(!ini.delete("missing_section", None, false));
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteValueMultikey
// Source: tests/ts_deletion.cpp:114-147
// Assertion Count: 5
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletevaluemultikey() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_multi_key(true).unwrap();

    let input = "[section]\nkey = value1\nkey = value2\nkey = value3\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    let values = ini.get_all_values("section", "key")?;
    assert_eq!(values.len(), 3);

    assert!(ini.delete_value("section", "key", "value2", false));

    let values = ini.get_all_values("section", "key")?;
    assert_eq!(values.len(), 2);
    assert!(!values.contains(&"value2".to_string()));
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteValueNull
// Source: tests/ts_deletion.cpp:150-166
// Assertion Count: 3
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletevaluenull() -> Result<(), SimpleIniError> {
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_multi_key(true).unwrap();

    let input = "[section]\nkey = value1\nkey = value2\nkey = value3\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    // Delete all values for key (C++: DeleteValue with nullptr → same as Delete the key)
    assert!(ini.delete("section", Some("key"), false));
    assert!(!ini.key_exists("section", "key"));
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteValueRemoveEmpty
// Source: tests/ts_deletion.cpp:169-184
// Assertion Count: 3
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletevalueremoveempty() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_multi_key(true).unwrap();

    let input = "[section]\nkey = value1\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert!(ini.delete_value("section", "key", "value1", true));
    assert!(!ini.section_exists("section"));
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteValueMissing
// Source: tests/ts_deletion.cpp:187-204
// Assertion Count: 3
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletevaluemissing() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_multi_key(true).unwrap();

    let input = "[section]\nkey = value1\nkey = value2\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert!(!ini.delete_value("section", "key", "value3", false));
    let values = ini.get_all_values("section", "key")?;
    assert_eq!(values.len(), 2);
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteAllKeys
// Source: tests/ts_deletion.cpp:207-229
// Assertion Count: 6
#[test]
fn test_translate_ts_deletion_testdeletion_testdeleteallkeys() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    let input = "[section]\nkey1 = value1\nkey2 = value2\nkey3 = value3\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert_eq!(ini.get_section_size("section")?, 3);
    ini.delete("section", Some("key1"), false);
    assert_eq!(ini.get_section_size("section")?, 2);
    ini.delete("section", Some("key2"), false);
    assert_eq!(ini.get_section_size("section")?, 1);
    ini.delete("section", Some("key3"), false);
    assert_eq!(ini.get_section_size("section")?, 0);
    assert!(ini.section_exists("section"));
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeletePreservesOthers
// Source: tests/ts_deletion.cpp:232-256
// Assertion Count: 6
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletepreservesothers() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    let input = "[section1]\nkey1 = value1\nkey2 = value2\n\n[section2]\nkey3 = value3\nkey4 = value4\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    ini.delete("section1", Some("key1"), false);
    assert!(ini.key_exists("section1", "key2"));
    let (v, _) = ini.get_value("section1", "key2").expect("key2 should exist");
    assert_eq!(v, "value2");
    assert!(ini.key_exists("section2", "key3"));
    assert!(ini.key_exists("section2", "key4"));
    let (v, _) = ini.get_value("section2", "key3").expect("key3 should exist");
    assert_eq!(v, "value3");
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteRoundtrip
// Source: tests/ts_deletion.cpp:259-285
// Assertion Count: 4
#[test]
fn test_translate_ts_deletion_testdeletion_testdeleteroundtrip() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    let input = "[section1]\nkey1 = value1\nkey2 = value2\n\n[section2]\nkey3 = value3\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    ini.delete("section1", Some("key1"), false);

    let output  = ini.save_string(false)?;

    let mut ini2 = simpleini_sys::SimpleIni::new(false, false, false)?;
    ini2.set_unicode(true).unwrap();
    let _ret = ini2.load_data(&output);

    assert!(!ini2.key_exists("section1", "key1"));
    assert!(ini2.key_exists("section1", "key2"));
    assert!(ini2.key_exists("section2", "key3"));
    Ok(())
}

// Translated from gtest: TestDeletion.TestDeleteValueExactMatch
// Source: tests/ts_deletion.cpp:288-319
// Assertion Count: 6
#[test]
fn test_translate_ts_deletion_testdeletion_testdeletevalueexactmatch() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_multi_key(true).unwrap();

    let input = "[section]\nkey = value\nkey = value123\nkey = 123value\n";
    let _result  = ini.load_data(input);
    assert!(matches!(_result, Ok(_)));

    assert!(ini.delete_value("section", "key", "value", false));

    let values = ini.get_all_values("section", "key")?;
    assert_eq!(values.len(), 2);
    assert!(values.contains(&"value123".to_string()));
    assert!(values.contains(&"123value".to_string()));
    assert!(!values.contains(&"value".to_string()));
    Ok(())
}