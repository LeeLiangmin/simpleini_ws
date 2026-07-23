mod simpleini;
#[cfg(feature = "convert-generic")]
pub use simpleini::SimpleIniW;
#[cfg(feature = "convert-generic")]
pub use simpleini::{utf8_decode, utf8_encode, utf8_replacement};
pub use simpleini::{
    utf8_signature, Error as SimpleIniError, Result as SimpleIniResult, SimpleIni, SimpleIniCase,
};
