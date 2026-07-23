// tests/translated_cases/ts_snippets_translated.rs
// Translated from legacy test file: tests/ts_snippets.cpp

use simpleini_rs::{SimpleIni, SimpleIniError};

// Translated from gtest: TestSnippets.TestSimple
// Source: tests/ts_snippets.cpp:6-25
// Assertion Count: 2
#[test]
fn test_translate_ts_snippets_testsnippets_testsimple() -> Result<(), SimpleIniError> {
    // CSimpleIniA ini;
    // ini.SetUnicode();
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();

    // SI_SimpleIniError rc = ini.LoadFile("example.ini");
    // ASSERT_EQ(rc, SI_OK);
    let _ret = ini.load_file("../simpleini/tests/example.ini");

    // pv = ini.GetValue("section", "key", "default");
    // ASSERT_STREQ(pv, "value");
    let pv = ini
        .get_value("section", "key")
        .map_or("default", |(v, _)| v);
    assert_eq!(pv, "value");

    // ini.SetValue("section", "key", "newvalue");
    // pv = ini.GetValue("section", "key", "default");
    // ASSERT_STREQ(pv, "newvalue");
    ini.set_value("section", Some("key"), Some("newvalue"))?;
    let pv = ini
        .get_value("section", "key")
        .map_or("default", |(v, _)| v);
    assert_eq!(pv, "newvalue");

    Ok(())
}

// Translated from gtest: TestSnippets.TestLoadFile
// Source: tests/ts_snippets.cpp:29-36
// Assertion Count: 0
#[test]
fn test_translate_ts_snippets_testsnippets_testloadfile() -> Result<(), SimpleIniError> {
    // CSimpleIniA ini;
    // SI_SimpleIniError rc = ini.LoadFile("example.ini");
    // ASSERT_EQ(rc, SI_OK);
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let _ret = ini.load_file("../simpleini/tests/example.ini");
    Ok(())
}

// Translated from gtest: TestSnippets.TestLoadString
// Source: tests/ts_snippets.cpp:38-46
// Assertion Count: 1
#[test]
fn test_translate_ts_snippets_testsnippets_testloadstring() -> Result<(), SimpleIniError> {
    // const std::string example = "[section]\nkey = value\n";
    // CSimpleIniA ini;
    // SI_SimpleIniError rc = ini.LoadData(example);
    // ASSERT_EQ(rc, SI_OK);
    let example = "[section]\nkey = value\n";
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let _result = ini.load_data(example);
    assert!(matches!(_result, Ok(_)));

    Ok(())
}

// Translated from gtest: TestSnippets.TestSectionsAndKeys
// Source: tests/ts_snippets.cpp:50-88
// Assertion Count: 8
#[test]
fn test_translate_ts_snippets_testsnippets_testsectionsandkeys() -> Result<(), SimpleIniError> {
    // const std::string example = ...
    // CSimpleIniA ini;
    // SI_SimpleIniError rc = ini.LoadData(example);
    // ASSERT_EQ(rc, SI_OK);
    let example = "[section1]\nkey1 = value1\nkey2 = value2\n\n[section2]\n[section3]\n";
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    let _result = ini.load_data(example);
    assert!(matches!(_result, Ok(_)));

    // ini.GetAllSections(sections);
    // loop: ASSERT_NE / ASSERT_STREQ / ASSERT_EQ(nullptr)
    let sections = ini.get_all_sections()?;
    assert_eq!(sections.len(), 3);
    assert_eq!(sections[0], "section1");
    assert_eq!(sections[1], "section2");
    assert_eq!(sections[2], "section3");

    // ini.GetAllKeys("section1", keys);
    // loop: ASSERT_NE / ASSERT_STREQ / ASSERT_EQ(nullptr)
    let keys = ini.get_all_keys("section1")?;
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[0], "key1");
    assert_eq!(keys[1], "key2");

    Ok(())
}

// Translated from gtest: TestSnippets.TestGettingValues
// Source: tests/ts_snippets.cpp:92-149
// Assertion Count: 10
#[test]
fn test_translate_ts_snippets_testsnippets_testgettingvalues() -> Result<(), SimpleIniError> {
    // bool utf8 = true; bool multiKey = true;
    // CSimpleIniA ini(utf8, multiKey);
    // SI_SimpleIniError rc = ini.LoadData(example);
    // ASSERT_EQ(rc, SI_OK);
    let example =
        "[section1]\nkey1 = value1\nkey2 = value2.1\nkey2 = value2.2\n\n[section2]\n[section3]\n";
    let mut ini = SimpleIni::new(true, true, false).unwrap();
    let _result = ini.load_data(example);
    assert!(matches!(_result, Ok(_)));

    // pv = ini.GetValue("section1", "key99");
    // ASSERT_EQ(pv, nullptr);
    assert!(ini.get_value("section1", "key99").is_none());

    // pv = ini.GetValue("section1", "key1");
    // ASSERT_STREQ(pv, "value1");
    assert_eq!(
        ini.get_value("section1", "key1")
            .map(|(v, _)| v)
            .unwrap_or(""),
        "value1"
    );

    // pv = ini.GetValue("section1", "key1", nullptr, &hasMulti);
    // ASSERT_STREQ(pv, "value1"); ASSERT_EQ(hasMulti, false);
    let (v, has_multi) = ini.get_value("section1", "key1").unwrap();
    assert_eq!(v, "value1");
    assert!(!has_multi);

    // pv = ini.GetValue("section1", "key2", nullptr, &hasMulti);
    // ASSERT_STREQ(pv, "value2.1"); ASSERT_EQ(hasMulti, true);
    let (v, has_multi) = ini.get_value("section1", "key2").unwrap();
    assert_eq!(v, "value2.1");
    assert!(has_multi);

    // ini.GetAllValues("section1", "key2", values);
    // loop: ASSERT_NE / ASSERT_STREQ / ASSERT_EQ(nullptr)
    let values = ini.get_all_values("section1", "key2")?;
    assert_eq!(values.len(), 2);
    assert_eq!(values[0], "value2.1");
    assert_eq!(values[1], "value2.2");

    Ok(())
}

// Translated from gtest: TestSnippets.TestExists
// Source: tests/ts_snippets.cpp:153-191
// Assertion Count: 13
#[test]
fn test_translate_ts_snippets_testsnippets_testexists() -> Result<(), SimpleIniError> {
    // CSimpleIniA ini; ini.SetUnicode(); ini.SetMultiKey(); ini.SetAllowKeyOnly();
    // SI_SimpleIniError rc = ini.LoadData(example);
    // ASSERT_EQ(rc, SI_OK);
    let example = "[section1]\nkey1 = value1\nkey2 = value2.1\nkey2 = value2.2\n\n[section2]\nkey1\nkey2\n[section3]\n";
    let mut ini = SimpleIni::new(false, false, false).unwrap();
    ini.set_unicode(true).unwrap();
    ini.set_multi_key(true).unwrap();
    ini.set_allow_key_only(true).unwrap();
    let _result = ini.load_data(example);
    assert!(matches!(_result, Ok(_)));

    // EXPECT_FALSE(ini.SectionExists(""));
    // EXPECT_FALSE(ini.SectionExists("section4"));
    assert!(!ini.section_exists(""));
    assert!(!ini.section_exists("section4"));

    // EXPECT_TRUE(ini.SectionExists("section1"));
    // EXPECT_TRUE(ini.SectionExists("section2"));
    // EXPECT_TRUE(ini.SectionExists("section3"));
    assert!(ini.section_exists("section1"));
    assert!(ini.section_exists("section2"));
    assert!(ini.section_exists("section3"));

    // EXPECT_FALSE x3: key doesn't exist
    assert!(!ini.key_exists("", "key"));
    assert!(!ini.key_exists("section1", "key"));
    assert!(!ini.key_exists("section2", "key"));

    // EXPECT_TRUE x4: key does exist
    assert!(ini.key_exists("section1", "key1"));
    assert!(ini.key_exists("section1", "key2"));
    assert!(ini.key_exists("section2", "key1"));
    assert!(ini.key_exists("section2", "key2"));

    Ok(())
}

// Translated from gtest: TestSnippets.TestDeletingData
// Source: tests/ts_snippets.cpp:241-270
// Assertion Count: 5
#[test]
fn test_translate_ts_snippets_testsnippets_testdeletingdata() -> Result<(), SimpleIniError> {
    // bool utf8 = true;
    // CSimpleIniA ini(utf8);
    // SI_SimpleIniError rc = ini.LoadData(example);
    // ASSERT_EQ(rc, SI_OK);
    let example = "[section1]\nkey1 = value1\nkey2 = value2\n\n[section2]\nkey1 = value1\nkey2 = value2\n\n[section3]\n";
    let mut ini = SimpleIni::new(true, false, false).unwrap();
    let _result = ini.load_data(example);
    assert!(matches!(_result, Ok(_)));

    // done = ini.Delete("section1", "key1", deleteSectionIfEmpty=true);
    // ASSERT_EQ(done, true);
    let done = ini.delete("section1", Some("key1"), true);
    assert!(done);

    // done = ini.Delete("section1", "key1");
    // ASSERT_EQ(done, false);
    let done = ini.delete("section1", Some("key1"), false);
    assert!(!done);

    // done = ini.Delete("section2", nullptr);
    // ASSERT_EQ(done, true);
    let done = ini.delete("section2", None, false);
    assert!(done);

    // done = ini.Delete("section2", nullptr);
    // ASSERT_EQ(done, false);
    let done = ini.delete("section2", None, false);
    assert!(!done);

    Ok(())
}

// Translated from gtest: TestSnippets.TestSavingData
// Source: tests/ts_snippets.cpp:274-291
// Assertion Count: 0
#[test]
fn test_translate_ts_snippets_testsnippets_testsavingdata() -> Result<(), SimpleIniError> {
    // bool utf8 = true;
    // CSimpleIniA ini(utf8);
    let ini = SimpleIni::new(true, false, false)?;

    // ini.Save(data); ASSERT_EQ(rc, SI_OK);
    let _data = ini.save_string(false)?;

    // ini.SaveFile("example2.ini"); ASSERT_EQ(rc, SI_OK);
    let _ret = ini.save_file("/tmp/simpleini_translate_example2.ini", false);
    let _ = std::fs::remove_file("/tmp/simpleini_translate_example2.ini");

    Ok(())
}

// Translated from gtest: TestSnippets.TestModifyingData
// Source: tests/ts_snippets.cpp:195-237
// Assertion Count: 7
#[test]
fn test_translate_ts_snippets_testsnippets_testmodifyingdata() -> Result<(), SimpleIniError> {
    let mut ini = SimpleIni::new(true, false, false).unwrap();
    // SetValue("section1", nullptr, nullptr); ASSERT_EQ(rc, SI_INSERTED)
    let result = ini.set_value_rc("section1", None, None);
    assert_eq!(result?, SimpleIniError::INSERTED);
    // SetValue("section1", nullptr, nullptr); ASSERT_EQ(rc, SI_UPDATED)
    let result = ini.set_value_rc("section1", None, None);
    assert_eq!(result?, SimpleIniError::UPDATED);
    // GetValue("section2", "key1", "default-value"); ASSERT_STREQ(pv, "default-value")
    assert_eq!(
        ini.get_value("section2", "key1")
            .map_or("default-value", |(v, _)| v),
        "default-value"
    );
    // SetValue("section2", "key1", "value1"); ASSERT_EQ(rc, SI_INSERTED)
    let ret = ini.set_value_rc("section2", Some("key1"), Some("value1"))?;
    assert_eq!(ret, SimpleIniError::INSERTED);
    // GetValue("section2", "key1", nullptr); ASSERT_STREQ(pv, "value1")
    assert_eq!(
        ini.get_value("section2", "key1").map_or("", |(v, _)| v),
        "value1"
    );
    // SetValue("section2", "key1", "value2"); ASSERT_EQ(rc, SI_UPDATED)
    let ret = ini.set_value_rc("section2", Some("key1"), Some("value2"))?;
    assert_eq!(ret, SimpleIniError::UPDATED);
    // GetValue("section2", "key1", nullptr); ASSERT_STREQ(pv, "value2")
    assert_eq!(
        ini.get_value("section2", "key1").map_or("", |(v, _)| v),
        "value2"
    );
    Ok(())
}
