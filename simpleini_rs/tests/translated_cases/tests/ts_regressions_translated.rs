// tests/translated_cases/tests/ts_regressions_translated.rs
// Translated from legacy test file: tests/ts_regressions.cpp

use simpleini_sys::{SimpleIni, SimpleIniError};

// Translated from gtest: ResetRegression.RestoresLoadOrderCounter
// Source: tests/ts_regressions.cpp:208-220
// Assertion Count: 2
// NOTE: nOrder field not exposed in safe binding; translated as functional check
// Translated from gtest: ResetRegression.RestoresLoadOrderCounter
// Source: tests/ts_regressions.cpp
// Assertion Count: 2
#[test]
fn test_translate_ts_regressions_resetregression_restoresloadordercounter() -> Result<(), SimpleIniError> {
    // C++ translation
    let mut ini = simpleini_sys::SimpleIni::new(false, false, false).unwrap();
    ini.set_value("section", Some("key"), Some("value"))?;

    ini.reset();
    ini.set_value("section", Some("key"), Some("value"))?;
    let sections = ini.get_all_sections()?;
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0], "section");
    Ok(())
}