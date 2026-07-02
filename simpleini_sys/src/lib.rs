// simpleini_sys — FFI bindings for SimpleIni

mod simpleini;

pub use simpleini::{Error as SimpleIniError, Result as SimpleIniResult, SimpleIni, SimpleIniCase, utf8_signature,
    coverage_set_add_entry_fail_after, coverage_get_add_entry_fail_after, coverage_set_converter_fail_after};

#[cfg(feature = "convert-generic")]
pub use simpleini::SimpleIniW;
#[cfg(feature = "convert-generic")]
pub use simpleini::{utf8_decode, utf8_encode, utf8_replacement};
