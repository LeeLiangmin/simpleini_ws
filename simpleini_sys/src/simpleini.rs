// Safe binding for SimpleIni (CSimpleIniA)
use std::{ffi::CString, fmt, ptr::NonNull};

mod ffi {
    #![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code)]
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error {
    pub code: i32,
}

impl Error {
    pub const OK: i32 = 0;
    pub const UPDATED: i32 = 1;
    pub const INSERTED: i32 = 2;
    pub const FAIL: i32 = -1;
    pub const NOMEM: i32 = -2;
    pub const FILE: i32 = -3;

    fn from_status(code: i32) -> Self {
        Self { code }
    }

    pub fn is_error(&self) -> bool {
        self.code < 0
    }

    pub fn is_ok(&self) -> bool {
        self.code >= 0
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Self::OK => write!(f, "OK"),
            Self::UPDATED => write!(f, "UPDATED"),
            Self::INSERTED => write!(f, "INSERTED"),
            Self::FAIL => {
                // SAFETY: returns a pointer to a thread-local null-terminated string.
                let msg = unsafe { std::ffi::CStr::from_ptr(ffi::simpleini_last_error_message()) };
                write!(f, "FAIL: {}", msg.to_string_lossy())
            }
            Self::NOMEM => write!(f, "NOMEM"),
            Self::FILE => write!(f, "FILE"),
            _ => write!(f, "Unknown({})", self.code),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub struct SimpleIni {
    raw: NonNull<ffi::simpleini_t>,
}

impl SimpleIni {
    /// Creates a new `SimpleIni` instance wrapping `CSimpleIniA`.
    ///
    /// # Arguments
    ///
    /// * `is_utf8` — assume UTF-8 encoding for the source.
    /// * `multi_key` — allow multiple identical keys.
    /// * `multi_line` — allow multi-line values.
    pub fn new(is_utf8: bool, multi_key: bool, multi_line: bool) -> Result<Self> {
        let mut raw = std::ptr::null_mut();
        // SAFETY: raw is a valid out-pointer for the create call.
        let status = unsafe {
            ffi::simpleini_create(
                &mut raw,
                is_utf8 as i32,
                multi_key as i32,
                multi_line as i32,
            )
        };
        check_status(status).map_err(|_| Error::from_status(status))?;
        NonNull::new(raw)
            .map(|raw| Self { raw })
            .ok_or_else(|| Error::from_status(status))
    }

    pub fn reset(&mut self) {
        // SAFETY: self.raw is valid and the call is idempotent.
        unsafe { ffi::simpleini_reset(self.raw.as_ptr()) }
    }

    pub fn is_empty(&self) -> bool {
        // SAFETY: self.raw is valid, the call is const.
        unsafe { ffi::simpleini_is_empty(self.raw.as_ptr()) != 0 }
    }

    pub fn load_file(&mut self, path: &str) -> Result<()> {
        let c_path = CString::new(path).map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: self.raw and c_path are valid for the duration of the call.
        let status = unsafe { ffi::simpleini_load_file(self.raw.as_ptr(), c_path.as_ptr()) };
        check_status(status)
    }

    pub fn load_data(&mut self, data: &str) -> Result<()> {
        // SAFETY: self.raw is valid, data pointer and len are valid.
        let status = unsafe { ffi::simpleini_load_data(self.raw.as_ptr(), data.as_ptr() as *const i8, data.len()) };
        check_status(status)
    }

    pub fn save_file(&self, path: &str, add_signature: bool) -> Result<()> {
        let c_path = CString::new(path).map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: self.raw and c_path are valid for the call.
        let status = unsafe { ffi::simpleini_save_file(self.raw.as_ptr(), c_path.as_ptr(), add_signature as i32) };
        check_status(status)
    }

    pub fn save_string(&self, add_signature: bool) -> Result<String> {
        let mut data = std::ptr::null_mut::<i8>();
        let mut len = 0usize;
        // SAFETY: self.raw is valid; out pointers are valid for the call.
        let status = unsafe { ffi::simpleini_save_string(self.raw.as_ptr(), &mut data, &mut len, add_signature as i32) };
        check_status(status)?;
        // SAFETY: on success, data points to len initialized bytes.
        let vec = unsafe { std::slice::from_raw_parts(data as *const u8, len) }.to_vec();
        // SAFETY: data was allocated by the shim's save_string and must be freed by the paired free.
        unsafe { ffi::simpleini_free_string(data) };
        String::from_utf8(vec).map_err(|_| Error::from_status(Error::FAIL))
    }

    pub fn get_value<'a>(
        &'a self,
        section: &str,
        key: &str,
    ) -> Option<(&'a str, bool)> {
        let c_section = CString::new(section).ok()?;
        let c_key = CString::new(key).ok()?;
        let mut has_multiple = 0i32;
        // SAFETY: all pointers are valid for the duration of the call; NULL default means return NULL on not-found.
        let raw_val = unsafe {
            ffi::simpleini_get_value(
                self.raw.as_ptr(),
                c_section.as_ptr(),
                c_key.as_ptr(),
                std::ptr::null(),
                &mut has_multiple,
            )
        };
        if raw_val.is_null() {
            return None;
        }
        // SAFETY: non-null pointer returned; memory owned by CSimpleIni instance.
        let val = unsafe { std::ffi::CStr::from_ptr(raw_val) };
        Some((val.to_str().unwrap_or(""), has_multiple != 0))
    }

    pub fn get_long(&self, section: &str, key: &str, default: i64) -> (i64, bool) {
        let c_section = match CString::new(section) { Ok(s) => s, Err(_) => return (default, false) };
        let c_key = match CString::new(key) { Ok(s) => s, Err(_) => return (default, false) };
        let mut has_multiple = 0i32;
        // SAFETY: all pointers valid for the call.
        let val = unsafe {
            ffi::simpleini_get_long_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), default, &mut has_multiple)
        };
        (val, has_multiple != 0)
    }

    pub fn get_bool(&self, section: &str, key: &str, default: bool) -> (bool, bool) {
        let c_section = match CString::new(section) { Ok(s) => s, Err(_) => return (default, false) };
        let c_key = match CString::new(key) { Ok(s) => s, Err(_) => return (default, false) };
        let mut has_multiple = 0i32;
        // SAFETY: all pointers valid for the call.
        let val = unsafe {
            ffi::simpleini_get_bool_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), default as i32, &mut has_multiple)
        };
        (val != 0, has_multiple != 0)
    }

    pub fn set_value(&mut self, section: &str, key: Option<&str>, value: Option<&str>) -> Result<()> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = key.map(|k| CString::new(k)).transpose().map_err(|_| Error::from_status(Error::FAIL))?;
        let c_value = value.map(|v| CString::new(v)).transpose().map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: all pointers valid for the call.
        let status = unsafe {
            ffi::simpleini_set_value(
                self.raw.as_ptr(),
                c_section.as_ptr(),
                c_key.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                c_value.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                std::ptr::null(),
            )
        };
        check_status(status)
    }

    /// Like set_value but returns the status code (SI_OK=0, SI_UPDATED=1, SI_INSERTED=2).
    pub fn set_value_rc(&mut self, section: &str, key: Option<&str>, value: Option<&str>) -> Result<i32> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = key.map(|k| CString::new(k)).transpose().map_err(|_| Error::from_status(Error::FAIL))?;
        let c_value = value.map(|v| CString::new(v)).transpose().map_err(|_| Error::from_status(Error::FAIL))?;
        let status = unsafe {
            ffi::simpleini_set_value(
                self.raw.as_ptr(),
                c_section.as_ptr(),
                c_key.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                c_value.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                std::ptr::null(),
            )
        };
        status_code(status)
    }

    pub fn set_long(&mut self, section: &str, key: &str, value: i64) -> Result<()> {
        self.set_long_ex(section, key, value, false, false)
    }

    pub fn set_long_ex(&mut self, section: &str, key: &str, value: i64, use_hex: bool, force_replace: bool) -> Result<()> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = CString::new(key).map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: all pointers valid for the call.
        let status = unsafe {
            ffi::simpleini_set_long_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), value, std::ptr::null(), use_hex as i32, force_replace as i32)
        };
        check_status(status)
    }

    /// Like set_long_ex but returns the status code (SI_OK=0, SI_UPDATED=1, SI_INSERTED=2).
    pub fn set_long_ex_rc(&mut self, section: &str, key: &str, value: i64, use_hex: bool, force_replace: bool) -> Result<i32> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = CString::new(key).map_err(|_| Error::from_status(Error::FAIL))?;
        let status = unsafe {
            ffi::simpleini_set_long_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), value, std::ptr::null(), use_hex as i32, force_replace as i32)
        };
        status_code(status)
    }

    pub fn set_bool(&mut self, section: &str, key: &str, value: bool) -> Result<()> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = CString::new(key).map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: all pointers valid for the call.
        let status = unsafe {
            ffi::simpleini_set_bool_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), value as i32, std::ptr::null(), 0)
        };
        check_status(status)
    }

    /// Like set_bool but allows force_replace.
    pub fn set_bool_ex(&mut self, section: &str, key: &str, value: bool, force_replace: bool) -> Result<()> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = CString::new(key).map_err(|_| Error::from_status(Error::FAIL))?;
        let status = unsafe {
            ffi::simpleini_set_bool_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), value as i32, std::ptr::null(), force_replace as i32)
        };
        check_status(status)
    }

    /// Returns status code: SI_OK=0, SI_UPDATED=1, SI_INSERTED=2.
    pub fn set_bool_ex_rc(&mut self, section: &str, key: &str, value: bool, force_replace: bool) -> Result<i32> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = CString::new(key).map_err(|_| Error::from_status(Error::FAIL))?;
        let status = unsafe {
            ffi::simpleini_set_bool_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), value as i32, std::ptr::null(), force_replace as i32)
        };
        status_code(status)
    }

    pub fn get_all_sections(&self) -> std::result::Result<Vec<String>, Error> {
        struct Collector { names: Vec<String> }
        unsafe extern "C" fn cb(name: *const i8, user_data: *mut std::ffi::c_void) {
            let c = &mut *(user_data as *mut Collector);
            if let Ok(s) = std::ffi::CStr::from_ptr(name).to_str() {
                c.names.push(s.to_owned());
            }
        }
        let mut collector = Collector { names: Vec::new() };
        // SAFETY: self.raw is valid; user_data points to collector for the call.
        unsafe { ffi::simpleini_get_all_sections(self.raw.as_ptr(), Some(cb), &mut collector as *mut _ as *mut std::ffi::c_void) };
        Ok(collector.names)
    }

    pub fn get_all_keys(&self, section: &str) -> std::result::Result<Vec<String>, Error> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        struct Collector { names: Vec<String> }
        unsafe extern "C" fn cb(name: *const i8, user_data: *mut std::ffi::c_void) {
            let c = &mut *(user_data as *mut Collector);
            if let Ok(s) = std::ffi::CStr::from_ptr(name).to_str() {
                c.names.push(s.to_owned());
            }
        }
        let mut collector = Collector { names: Vec::new() };
        // SAFETY: self.raw and c_section are valid for the call.
        unsafe { ffi::simpleini_get_all_keys(self.raw.as_ptr(), c_section.as_ptr(), Some(cb), &mut collector as *mut _ as *mut std::ffi::c_void) };
        Ok(collector.names)
    }

    pub fn get_section_size(&self, section: &str) -> std::result::Result<usize, Error> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: self.raw and c_section are valid for the call.
        let n = unsafe { ffi::simpleini_get_section_size(self.raw.as_ptr(), c_section.as_ptr()) };
        if n < 0 {
            Err(Error::from_status(Error::FAIL))
        } else {
            Ok(n as usize)
        }
    }

    pub fn delete(&mut self, section: &str, key: Option<&str>, remove_empty: bool) -> bool {
        let c_section = match CString::new(section) { Ok(s) => s, Err(_) => return false };
        let c_key = key.map(|k| CString::new(k).ok()).flatten();
        // SAFETY: self.raw, c_section, c_key are valid for the call.
        unsafe {
            ffi::simpleini_delete(
                self.raw.as_ptr(),
                c_section.as_ptr(),
                c_key.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                remove_empty as i32,
            ) != 0
        }
    }

    pub fn section_exists(&self, section: &str) -> bool {
        let c_section = match CString::new(section) { Ok(s) => s, Err(_) => return false };
        // SAFETY: self.raw and c_section valid.
        unsafe { ffi::simpleini_section_exists(self.raw.as_ptr(), c_section.as_ptr()) != 0 }
    }

    pub fn key_exists(&self, section: &str, key: &str) -> bool {
        let c_section = match CString::new(section) { Ok(s) => s, Err(_) => return false };
        let c_key = match CString::new(key) { Ok(s) => s, Err(_) => return false };
        // SAFETY: self.raw, c_section, c_key valid.
        unsafe { ffi::simpleini_key_exists(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr()) != 0 }
    }

    // ---- Numeric extensions (ffi-2) ----

    pub fn get_double(&self, section: &str, key: &str, default: f64) -> (f64, bool) {
        let c_section = match CString::new(section) { Ok(s) => s, Err(_) => return (default, false) };
        let c_key = match CString::new(key) { Ok(s) => s, Err(_) => return (default, false) };
        let mut has_multiple = 0i32;
        // SAFETY: all pointers valid for the call.
        let val = unsafe {
            ffi::simpleini_get_double_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), default, &mut has_multiple)
        };
        (val, has_multiple != 0)
    }

    pub fn set_double(&mut self, section: &str, key: &str, value: f64) -> Result<()> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = CString::new(key).map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: all pointers valid for the call.
        let status = unsafe {
            ffi::simpleini_set_double_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), value, std::ptr::null(), 0)
        };
        check_status(status)
    }

    /// Like set_double but allows force_replace.
    pub fn set_double_ex(&mut self, section: &str, key: &str, value: f64, force_replace: bool) -> Result<()> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = CString::new(key).map_err(|_| Error::from_status(Error::FAIL))?;
        let status = unsafe {
            ffi::simpleini_set_double_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), value, std::ptr::null(), force_replace as i32)
        };
        check_status(status)
    }

    /// Returns status code: SI_OK=0, SI_UPDATED=1, SI_INSERTED=2.
    pub fn set_double_ex_rc(&mut self, section: &str, key: &str, value: f64, force_replace: bool) -> Result<i32> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = CString::new(key).map_err(|_| Error::from_status(Error::FAIL))?;
        let status = unsafe {
            ffi::simpleini_set_double_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), value, std::ptr::null(), force_replace as i32)
        };
        status_code(status)
    }

    // ---- GetAllValues (callback-based) ----

    pub fn get_all_values(&self, section: &str, key: &str) -> std::result::Result<Vec<String>, Error> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = CString::new(key).map_err(|_| Error::from_status(Error::FAIL))?;
        struct Collector { values: Vec<String> }
        unsafe extern "C" fn cb(name: *const i8, user_data: *mut std::ffi::c_void) {
            let c = &mut *(user_data as *mut Collector);
            if let Ok(s) = std::ffi::CStr::from_ptr(name).to_str() {
                c.values.push(s.to_owned());
            }
        }
        let mut collector = Collector { values: Vec::new() };
        // SAFETY: self.raw, c_section, c_key are valid for the call.
        unsafe { ffi::simpleini_get_all_values(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), Some(cb), &mut collector as *mut _ as *mut std::ffi::c_void) };
        Ok(collector.values)
    }

    // ---- GetSection (callback-based, returns key-value pairs) ----

    pub fn get_section(&self, section: &str) -> std::result::Result<Vec<(String, String)>, Error> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        struct Collector { entries: Vec<(String, String)> }
        unsafe extern "C" fn cb(key: *const i8, value: *const i8, user_data: *mut std::ffi::c_void) {
            let c = &mut *(user_data as *mut Collector);
            let k = std::ffi::CStr::from_ptr(key).to_str().unwrap_or("").to_owned();
            let v = if value.is_null() { String::new() } else { std::ffi::CStr::from_ptr(value).to_str().unwrap_or("").to_owned() };
            c.entries.push((k, v));
        }
        let mut collector = Collector { entries: Vec::new() };
        // SAFETY: self.raw and c_section are valid for the call.
        unsafe { ffi::simpleini_get_section(self.raw.as_ptr(), c_section.as_ptr(), Some(cb), &mut collector as *mut _ as *mut std::ffi::c_void) };
        Ok(collector.entries)
    }

    // ---- DeleteValue ----

    pub fn delete_value(&mut self, section: &str, key: &str, value: &str, remove_empty: bool) -> bool {
        let c_section = match CString::new(section) { Ok(s) => s, Err(_) => return false };
        let c_key = match CString::new(key) { Ok(s) => s, Err(_) => return false };
        let c_value = match CString::new(value) { Ok(s) => s, Err(_) => return false };
        // SAFETY: self.raw and all C strings valid for the call.
        unsafe {
            ffi::simpleini_delete_value(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr(), c_value.as_ptr(), remove_empty as i32) != 0
        }
    }

    // ---- Configuration methods ----

    pub fn set_unicode(&mut self, is_utf8: bool) -> Result<()> {
        // SAFETY: self.raw is valid for the call.
        let status = unsafe { ffi::simpleini_set_unicode(self.raw.as_ptr(), is_utf8 as i32) };
        check_status(status)
    }

    pub fn is_unicode(&self) -> bool {
        // SAFETY: self.raw is valid, the call is const.
        unsafe { ffi::simpleini_is_unicode(self.raw.as_ptr()) != 0 }
    }

    pub fn set_multi_key(&mut self, allow: bool) -> Result<()> {
        // SAFETY: self.raw is valid for the call.
        let status = unsafe { ffi::simpleini_set_multi_key(self.raw.as_ptr(), allow as i32) };
        check_status(status)
    }

    pub fn is_multi_key(&self) -> bool {
        // SAFETY: self.raw is valid, the call is const.
        unsafe { ffi::simpleini_is_multi_key(self.raw.as_ptr()) != 0 }
    }

    pub fn set_multi_line(&mut self, allow: bool) -> Result<()> {
        // SAFETY: self.raw is valid for the call.
        let status = unsafe { ffi::simpleini_set_multi_line(self.raw.as_ptr(), allow as i32) };
        check_status(status)
    }

    pub fn is_multi_line(&self) -> bool {
        // SAFETY: self.raw is valid, the call is const.
        unsafe { ffi::simpleini_is_multi_line(self.raw.as_ptr()) != 0 }
    }

    pub fn set_spaces(&mut self, spaces: bool) -> Result<()> {
        // SAFETY: self.raw is valid for the call.
        let status = unsafe { ffi::simpleini_set_spaces(self.raw.as_ptr(), spaces as i32) };
        check_status(status)
    }

    pub fn using_spaces(&self) -> bool {
        // SAFETY: self.raw is valid, the call is const.
        unsafe { ffi::simpleini_using_spaces(self.raw.as_ptr()) != 0 }
    }

    pub fn set_quotes(&mut self, quotes: bool) -> Result<()> {
        // SAFETY: self.raw is valid for the call.
        let status = unsafe { ffi::simpleini_set_quotes(self.raw.as_ptr(), quotes as i32) };
        check_status(status)
    }

    pub fn using_quotes(&self) -> bool {
        // SAFETY: self.raw is valid, the call is const.
        unsafe { ffi::simpleini_using_quotes(self.raw.as_ptr()) != 0 }
    }

    pub fn set_allow_key_only(&mut self, allow: bool) -> Result<()> {
        // SAFETY: self.raw is valid for the call.
        let status = unsafe { ffi::simpleini_set_allow_key_only(self.raw.as_ptr(), allow as i32) };
        check_status(status)
    }

    pub fn get_allow_key_only(&self) -> bool {
        // SAFETY: self.raw is valid, the call is const.
        unsafe { ffi::simpleini_get_allow_key_only(self.raw.as_ptr()) != 0 }
    }

    // ---- Converter ----

    /// Converts `input` to the storage encoding using `GetConverter()` + `ConvertToStore`.
    pub fn convert_to_store(&self, input: &str) -> Result<String> {
        let c_input = CString::new(input).map_err(|_| Error::from_status(Error::FAIL))?;
        let mut data = std::ptr::null_mut::<i8>();
        let mut len = 0usize;
        // SAFETY: self.raw is valid; out pointers are valid for the call.
        let status = unsafe { ffi::simpleini_convert_to_store(self.raw.as_ptr(), c_input.as_ptr(), &mut data, &mut len) };
        check_status(status)?;
        // SAFETY: on success, data points to len initialized bytes.
        let vec = unsafe { std::slice::from_raw_parts(data as *const u8, len) }.to_vec();
        // SAFETY: data was allocated by the shim and must be freed by the paired free.
        unsafe { ffi::simpleini_free_string(data) };
        String::from_utf8(vec).map_err(|_| Error::from_status(Error::FAIL))
    }
}

impl Drop for SimpleIni {
    fn drop(&mut self) {
        // SAFETY: self.raw is owned and destroyed exactly once.
        unsafe { ffi::simpleini_destroy(self.raw.as_ptr()) }
    }
}

fn check_status(status: ffi::simpleini_status_t) -> Result<()> {
    if status >= 0 {
        Ok(())
    } else {
        Err(Error::from_status(status as i32))
    }
}

/// Like check_status but returns the status code on success (0=OK, 1=UPDATED, 2=INSERTED).
fn status_code(status: ffi::simpleini_status_t) -> Result<i32> {
    if status >= 0 {
        Ok(status as i32)
    } else {
        Err(Error::from_status(status as i32))
    }
}

// ---- Case-sensitive SimpleIni (CSimpleIniCaseA) ----

pub struct SimpleIniCase {
    raw: NonNull<ffi::simpleini_case_t>,
}

impl SimpleIniCase {
    /// Creates a new `SimpleIniCase` instance wrapping `CSimpleIniCaseA`.
    pub fn new(is_utf8: bool, multi_key: bool, multi_line: bool) -> Result<Self> {
        let mut raw = std::ptr::null_mut();
        // SAFETY: raw is a valid out-pointer for the create call.
        let status = unsafe {
            ffi::simpleini_case_create(&mut raw, is_utf8 as i32, multi_key as i32, multi_line as i32)
        };
        check_status(status).map_err(|_| Error::from_status(status))?;
        NonNull::new(raw)
            .map(|raw| Self { raw })
            .ok_or_else(|| Error::from_status(status))
    }

    pub fn load_data(&mut self, data: &str) -> Result<()> {
        // SAFETY: self.raw is valid, data pointer and len are valid.
        let status = unsafe { ffi::simpleini_case_load_data(self.raw.as_ptr(), data.as_ptr() as *const i8, data.len()) };
        check_status(status)
    }

    pub fn get_value<'a>(&'a self, section: &str, key: &str) -> Option<(&'a str, bool)> {
        let c_section = CString::new(section).ok()?;
        let c_key = CString::new(key).ok()?;
        let mut has_multiple = 0i32;
        // SAFETY: all pointers are valid for the duration of the call.
        let raw_val = unsafe {
            ffi::simpleini_case_get_value(
                self.raw.as_ptr(),
                c_section.as_ptr(),
                c_key.as_ptr(),
                std::ptr::null(),
                &mut has_multiple,
            )
        };
        if raw_val.is_null() {
            return None;
        }
        // SAFETY: non-null pointer returned; memory owned by CSimpleIniCase instance.
        let val = unsafe { std::ffi::CStr::from_ptr(raw_val) };
        Some((val.to_str().unwrap_or(""), has_multiple != 0))
    }

    pub fn section_exists(&self, section: &str) -> bool {
        let c_section = match CString::new(section) { Ok(s) => s, Err(_) => return false };
        // SAFETY: self.raw and c_section valid.
        unsafe { ffi::simpleini_case_section_exists(self.raw.as_ptr(), c_section.as_ptr()) != 0 }
    }

    // ---- Extension: key_exists, set_value, delete, get_all_keys ----

    pub fn key_exists(&self, section: &str, key: &str) -> bool {
        let c_section = match CString::new(section) { Ok(s) => s, Err(_) => return false };
        let c_key = match CString::new(key) { Ok(s) => s, Err(_) => return false };
        // SAFETY: self.raw and both C strings valid.
        unsafe { ffi::simpleini_case_key_exists(self.raw.as_ptr(), c_section.as_ptr(), c_key.as_ptr()) != 0 }
    }

    pub fn set_value(&mut self, section: &str, key: Option<&str>, value: Option<&str>) -> Result<()> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = key.map(|k| CString::new(k)).transpose().map_err(|_| Error::from_status(Error::FAIL))?;
        let c_value = value.map(|v| CString::new(v)).transpose().map_err(|_| Error::from_status(Error::FAIL))?;
        let status = unsafe {
            ffi::simpleini_case_set_value(
                self.raw.as_ptr(),
                c_section.as_ptr(),
                c_key.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                c_value.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                std::ptr::null(),
            )
        };
        check_status(status)
    }

    /// Returns status code (SI_OK=0, SI_UPDATED=1, SI_INSERTED=2).
    pub fn set_value_rc(&mut self, section: &str, key: Option<&str>, value: Option<&str>) -> Result<i32> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let c_key = key.map(|k| CString::new(k)).transpose().map_err(|_| Error::from_status(Error::FAIL))?;
        let c_value = value.map(|v| CString::new(v)).transpose().map_err(|_| Error::from_status(Error::FAIL))?;
        let status = unsafe {
            ffi::simpleini_case_set_value(
                self.raw.as_ptr(),
                c_section.as_ptr(),
                c_key.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                c_value.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                std::ptr::null(),
            )
        };
        status_code(status)
    }

    pub fn delete(&mut self, section: &str, key: Option<&str>, remove_empty: bool) -> bool {
        let c_section = match CString::new(section) { Ok(s) => s, Err(_) => return false };
        let c_key = key.map(|k| CString::new(k).ok()).flatten();
        unsafe {
            ffi::simpleini_case_delete(
                self.raw.as_ptr(),
                c_section.as_ptr(),
                c_key.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                remove_empty as i32,
            ) != 0
        }
    }

    pub fn get_all_keys(&self, section: &str) -> std::result::Result<Vec<String>, Error> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        struct Collector { names: Vec<String> }
        unsafe extern "C" fn cb(name: *const i8, user_data: *mut std::ffi::c_void) {
            let c = &mut *(user_data as *mut Collector);
            if let Ok(s) = std::ffi::CStr::from_ptr(name).to_str() {
                c.names.push(s.to_owned());
            }
        }
        let mut collector = Collector { names: Vec::new() };
        unsafe { ffi::simpleini_case_get_all_keys(self.raw.as_ptr(), c_section.as_ptr(), Some(cb), &mut collector as *mut _ as *mut std::ffi::c_void) };
        Ok(collector.names)
    }

    pub fn get_section_size(&self, section: &str) -> std::result::Result<usize, Error> {
        let c_section = CString::new(section).map_err(|_| Error::from_status(Error::FAIL))?;
        let n = unsafe { ffi::simpleini_case_get_section_size(self.raw.as_ptr(), c_section.as_ptr()) };
        if n < 0 { Err(Error::from_status(Error::FAIL)) } else { Ok(n as usize) }
    }

    pub fn get_all_sections(&self) -> std::result::Result<Vec<String>, Error> {
        struct Collector { names: Vec<String> }
        unsafe extern "C" fn cb(name: *const i8, user_data: *mut std::ffi::c_void) {
            let c = &mut *(user_data as *mut Collector);
            if let Ok(s) = std::ffi::CStr::from_ptr(name).to_str() {
                c.names.push(s.to_owned());
            }
        }
        let mut collector = Collector { names: Vec::new() };
        unsafe { ffi::simpleini_case_get_all_sections(self.raw.as_ptr(), Some(cb), &mut collector as *mut _ as *mut std::ffi::c_void) };
        Ok(collector.names)
    }
}

impl Drop for SimpleIniCase {
    fn drop(&mut self) {
        // SAFETY: self.raw is owned and destroyed exactly once.
        unsafe { ffi::simpleini_case_destroy(self.raw.as_ptr()) }
    }
}

/// Returns the UTF-8 BOM signature constant `SI_UTF8_SIGNATURE` ("\xEF\xBB\xBF").
pub fn utf8_signature() -> &'static str {
    // SAFETY: simpleini_utf8_signature returns a pointer to a static constant string.
    unsafe {
        std::ffi::CStr::from_ptr(ffi::simpleini_utf8_signature())
            .to_str()
            .unwrap_or("\u{FEFF}")
    }
}

// ---- ffi-4: FILE*, istream/ostream, OutputWriter callback ----

impl SimpleIni {
    /// Load INI data from a file via `FILE*`.
    /// Opens the file with `fopen(path, "rb")`, calls `LoadFile(FILE*)`, then closes.
    pub fn load_file_fp(&mut self, path: &str) -> Result<()> {
        let c_path = CString::new(path).map_err(|_| Error::from_status(Error::FAIL))?;
        let mode = CString::new("rb").map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: c_path and mode are valid NUL-terminated C strings.
        let fp = unsafe { libc::fopen(c_path.as_ptr(), mode.as_ptr()) };
        if fp.is_null() {
            return Err(Error::from_status(Error::FILE));
        }
        // SAFETY: fp is a valid FILE* from fopen; handle.raw is valid.
        let status = unsafe { ffi::simpleini_load_file_fp(self.raw.as_ptr(), fp.cast()) };
        // SAFETY: fp was opened by fopen above, we own it.
        unsafe { libc::fclose(fp) };
        check_status(status)
    }

    /// Save INI data to a file via `FILE*`.
    /// Opens the file with `fopen(path, "wb")`, calls `SaveFile(FILE*, bool)`, then closes.
    pub fn save_file_fp(&self, path: &str, add_signature: bool) -> Result<()> {
        let c_path = CString::new(path).map_err(|_| Error::from_status(Error::FAIL))?;
        let mode = CString::new("wb").map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: c_path and mode are valid NUL-terminated C strings.
        let fp = unsafe { libc::fopen(c_path.as_ptr(), mode.as_ptr()) };
        if fp.is_null() {
            return Err(Error::from_status(Error::FILE));
        }
        // SAFETY: fp is a valid FILE* from fopen; handle.raw is valid.
        let status = unsafe { ffi::simpleini_save_file_fp(self.raw.as_ptr(), fp.cast(), add_signature as i32) };
        // SAFETY: fp was opened by fopen above, we own it.
        unsafe { libc::fclose(fp) };
        check_status(status)
    }

    /// Load INI data from a file via `std::ifstream`.
    /// The C++ shim opens an ifstream from `path` and calls `LoadData(istream&)`.
    #[cfg(feature = "iostream")]
    pub fn load_data_istream_file(&mut self, path: &str) -> Result<()> {
        let c_path = CString::new(path).map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: c_path is a valid NUL-terminated string; handle.raw is valid.
        let status = unsafe { ffi::simpleini_load_data_istream_file(self.raw.as_ptr(), c_path.as_ptr()) };
        check_status(status)
    }

    /// Save INI data to a file via `std::ofstream`.
    /// The C++ shim opens an ofstream to `path` and calls `Save(ostream&, bool)`.
    #[cfg(feature = "iostream")]
    pub fn save_ostream_file(&self, path: &str, add_signature: bool) -> Result<()> {
        let c_path = CString::new(path).map_err(|_| Error::from_status(Error::FAIL))?;
        // SAFETY: c_path is a valid NUL-terminated string; handle.raw is valid.
        let status = unsafe { ffi::simpleini_save_ostream_file(self.raw.as_ptr(), c_path.as_ptr(), add_signature as i32) };
        check_status(status)
    }

    /// Save INI data using the `OutputWriter` callback pattern.
    /// The callback receives each chunk of output as a `&str`.
    pub fn save_output_writer(&self, add_signature: bool) -> Result<String> {
        struct Collector {
            data: String,
        }
        unsafe extern "C" fn write_cb(data: *const i8, user_data: *mut std::ffi::c_void) {
            let c = &mut *(user_data as *mut Collector);
            // SAFETY: data is a NUL-terminated string passed by the OutputWriter.
            let s = std::ffi::CStr::from_ptr(data).to_string_lossy();
            c.data.push_str(&s);
        }
        let mut collector = Collector { data: String::new() };
        // SAFETY: handle.raw is valid; collector is pinned by this call.
        let status = unsafe {
            ffi::simpleini_save_output_writer(
                self.raw.as_ptr(),
                Some(write_cb),
                &mut collector as *mut _ as *mut std::ffi::c_void,
                add_signature as i32,
            )
        };
        check_status(status)?;
        Ok(collector.data)
    }

    // ---- Coverage-targeted safe bindings ----

    /// Load data twice in sequence, exercising bCopyStrings=true internal path.
    pub fn load_data_twice(&mut self, data1: &str, data2: &str) -> Result<()> {
        let status = unsafe {
            ffi::simpleini_load_data_twice(
                self.raw.as_ptr(),
                data1.as_ptr() as *const i8,
                data1.len(),
                data2.as_ptr() as *const i8,
                data2.len(),
            )
        };
        check_status(status)
    }

    /// Load data via FILE* (in-memory), exercising LoadFile(FILE*) internal path.
    pub fn load_file_mem(&mut self, data: &str) -> Result<()> {
        let status = unsafe {
            ffi::simpleini_load_file_mem(
                self.raw.as_ptr(),
                data.as_ptr() as *const i8,
                data.len(),
            )
        };
        check_status(status)
    }

    /// Load data via istream twice, exercising NUL-detection and bCopyStrings.
    #[cfg(feature = "iostream")]
    pub fn load_istream_twice(&mut self, data1: &str, data2: &str) -> Result<()> {
        let status = unsafe {
            ffi::simpleini_load_istream_twice(
                self.raw.as_ptr(),
                data1.as_ptr() as *const i8,
                data1.len(),
                data2.as_ptr() as *const i8,
                data2.len(),
            )
        };
        check_status(status)
    }
}

// ---- Coverage hooks (controlled failure injection) ----

/// Set the AddEntry failure counter for the next LoadData call.
/// When `n >= 0`, the nth AddEntry inside the next LoadData/LoadFile/LoadData(istream)
/// will be forced to return SI_FAIL, triggering the incremental undo path.
/// Set to `-1` to disable (default).
pub fn coverage_set_add_entry_fail_after(n: i32) {
    unsafe { ffi::simpleini_coverage_set_add_entry_fail_after(n) }
}

pub fn coverage_get_add_entry_fail_after() -> i32 {
    unsafe { ffi::simpleini_coverage_get_add_entry_fail_after() }
}

/// Set the converter failure counter. When `n == 0`, the converter will
/// return an error, triggering the SI_FAIL converter error path.
pub fn coverage_set_converter_fail_after(n: i32) {
    unsafe { ffi::simpleini_coverage_set_converter_fail_after(n) }
}

// ---- Wide-char SimpleIni (CSimpleIniW) — gated by SI_CONVERT_GENERIC ----

#[cfg(feature = "convert-generic")]
pub struct SimpleIniW {
    raw: NonNull<ffi::simpleini_w_t>,
}

#[cfg(feature = "convert-generic")]
impl SimpleIniW {
    pub fn new(is_utf8: bool, multi_key: bool, multi_line: bool) -> Result<Self> {
        let mut raw = std::ptr::null_mut();
        let status = unsafe {
            ffi::simpleini_w_create(&mut raw, is_utf8 as i32, multi_key as i32, multi_line as i32)
        };
        check_status(status).map_err(|_| Error::from_status(status))?;
        NonNull::new(raw)
            .map(|raw| Self { raw })
            .ok_or_else(|| Error::from_status(status))
    }

    pub fn load_file(&mut self, path: &str) -> Result<()> {
        let c_path = CString::new(path).map_err(|_| Error::from_status(Error::FAIL))?;
        let status = unsafe { ffi::simpleini_w_load_file(self.raw.as_ptr(), c_path.as_ptr()) };
        check_status(status)
    }

    pub fn load_data(&mut self, data: &str) -> Result<()> {
        let status = unsafe {
            ffi::simpleini_w_load_data(self.raw.as_ptr(), data.as_ptr() as *const i8, data.len())
        };
        check_status(status)
    }

    pub fn get_value<'a>(&'a self, section: &str, key: &str) -> Option<(&'a str, bool)> {
        let c_section = CString::new(section).ok()?;
        let c_key = CString::new(key).ok()?;
        let mut has_multiple = 0i32;
        let raw_val = unsafe {
            ffi::simpleini_w_get_value(
                self.raw.as_ptr(),
                c_section.as_ptr(),
                c_key.as_ptr(),
                std::ptr::null(),
                &mut has_multiple,
            )
        };
        if raw_val.is_null() { return None; }
        let val = unsafe { std::ffi::CStr::from_ptr(raw_val) };
        Some((val.to_str().unwrap_or(""), has_multiple != 0))
    }

    pub fn save_string(&self, add_signature: bool) -> Result<String> {
        let mut data = std::ptr::null_mut::<i8>();
        let mut len = 0usize;
        let status = unsafe {
            ffi::simpleini_w_save_string(self.raw.as_ptr(), &mut data, &mut len, add_signature as i32)
        };
        check_status(status)?;
        let vec = unsafe { std::slice::from_raw_parts(data as *const u8, len) }.to_vec();
        unsafe { ffi::simpleini_free_string(data) };
        String::from_utf8(vec).map_err(|_| Error::from_status(Error::FAIL))
    }
}

#[cfg(feature = "convert-generic")]
impl Drop for SimpleIniW {
    fn drop(&mut self) {
        unsafe { ffi::simpleini_w_destroy(self.raw.as_ptr()) }
    }
}

// ---- SI_UTF8 encoding/decoding helpers — gated by SI_CONVERT_GENERIC ------

/// Decodes one UTF-8 code point. Returns `Some(cp)` on success, `None` on failure.
#[cfg(feature = "convert-generic")]
pub fn utf8_decode(src: &mut &[u8]) -> Option<u32> {
    let mut cp: u32 = 0;
    let mut ptr: *const i8 = src.as_ptr() as *const i8;
    let end: *const i8 = unsafe { ptr.add(src.len()) };
    let ok = unsafe { ffi::simpleini_utf8_decode(&mut ptr, end, &mut cp) };
    if ok == 0 { return None; }
    *src = unsafe { std::slice::from_raw_parts(ptr as *const u8, end as usize - ptr as usize) };
    Some(cp)
}

/// Encodes a code point as UTF-8. Returns the encoded bytes on success, or error on failure.
#[cfg(feature = "convert-generic")]
pub fn utf8_encode(cp: u32) -> std::result::Result<[u8; 4], usize> {
    let mut buf = [0u8; 4];
    let n = unsafe { ffi::simpleini_utf8_encode(cp, buf.as_mut_ptr() as *mut i8, 4) };
    if n < 1 { return Err(n as usize); }
    let mut out = [0u8; 4];
    out[..n as usize].copy_from_slice(&buf[..n as usize]);
    Ok(out)
}

/// Returns the Unicode replacement character U+FFFD.
#[cfg(feature = "convert-generic")]
pub fn utf8_replacement() -> u32 {
    unsafe { ffi::simpleini_utf8_replacement() }
}
