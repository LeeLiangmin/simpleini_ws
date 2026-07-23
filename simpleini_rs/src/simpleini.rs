use std::collections::{HashMap, HashSet};
use std::fmt;

type IniData = HashMap<String, HashMap<String, Vec<String>>>;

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
            Self::FAIL => write!(f, "FAIL"),
            Self::NOMEM => write!(f, "NOMEM"),
            Self::FILE => write!(f, "FILE"),
            _ => write!(f, "Unknown({})", self.code),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone)]
pub struct SimpleIni {
    data: IniData,
    section_order: Vec<String>,
    file_comment: Option<String>,
    unicode: bool,
    multi_key: bool,
    multi_line: bool,
    spaces: bool,
    quotes: bool,
    allow_key_only: bool,
    file_blank_lines: u32,
    section_comment: HashMap<String, String>,
    section_blank_lines: HashMap<String, u32>,
    key_comment: HashMap<String, HashMap<String, String>>,
    key_blank_lines: HashMap<String, HashMap<String, u32>>,
    key_only_keys: HashSet<(String, String)>,
    key_original: HashMap<String, HashMap<String, String>>,
    section_original: HashMap<String, String>,
    unicode_locked: bool,
}

impl SimpleIni {
    pub fn new(is_utf8: bool, multi_key: bool, multi_line: bool) -> Result<Self> {
        Ok(Self {
            data: HashMap::new(),
            section_order: Vec::new(),
            file_comment: None,
            unicode: is_utf8,
            multi_key,
            multi_line,
            spaces: true,
            quotes: false,
            allow_key_only: false,
            file_blank_lines: 0,
            section_comment: HashMap::new(),
            section_blank_lines: HashMap::new(),
            key_comment: HashMap::new(),
            key_blank_lines: HashMap::new(),
            key_only_keys: HashSet::new(),
            key_original: HashMap::new(),
            section_original: HashMap::new(),
            unicode_locked: false,
        })
    }

    pub fn reset(&mut self) {
        self.data.clear();
        self.section_order.clear();
        self.file_comment = None;
        self.file_blank_lines = 0;
        self.section_comment.clear();
        self.section_blank_lines.clear();
        self.key_comment.clear();
        self.key_blank_lines.clear();
        self.key_only_keys.clear();
        self.key_original.clear();
        self.section_original.clear();
        self.unicode_locked = false;
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty() || self.data.values().all(|v| v.is_empty())
    }

    pub fn load_file(&mut self, path: &str) -> Result<()> {
        let content = std::fs::read_to_string(path).map_err(|_| Error::from_status(Error::FAIL))?;
        self.load_data(&content)
    }

    fn normalize(&self, s: &str) -> String {
        s.to_lowercase()
    }

    fn track_section(&mut self, name: &str) {
        if !self.section_order.contains(&name.to_string()) {
            self.section_order.push(name.to_string());
        }
    }

    pub fn load_data(&mut self, data: &str) -> Result<()> {
        let mut current_section = String::new();
        let mut comment_buf = String::new();
        let mut blank_lines_before_comment: u32 = 0;
        let mut pending_blank_lines: u32 = 0;
        let mut seen_any_data = false;
        if data.starts_with('\u{FEFF}') {
            self.unicode = true;
        }
        let data = data.trim_start_matches('\u{FEFF}');
        let data = data.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<&str> = data.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i].trim_end_matches('\r');
            let trimmed = line.trim();
            if trimmed.is_empty() {
                if seen_any_data && !comment_buf.is_empty() {
                    let sec = self.section_comment.entry(self.normalize(&current_section)).or_default();
                    if !sec.is_empty() { sec.push('\n'); }
                    sec.push_str(&comment_buf);
                    comment_buf.clear();
                }
                pending_blank_lines += 1;
                i += 1;
                continue;
            }
            if trimmed.starts_with(';') || trimmed.starts_with('#') {
                if !comment_buf.is_empty() {
                    if seen_any_data || pending_blank_lines > 0 {
                        let is_file = !seen_any_data;
                        let sec_key = self.normalize(&current_section);
                        Self::commit_entry(&mut self.file_comment, &mut self.file_blank_lines, &mut self.section_comment, &mut self.section_blank_lines, &mut comment_buf, &sec_key, seen_any_data, blank_lines_before_comment);
                        if is_file {
                            self.file_blank_lines = pending_blank_lines;
                        }
                        blank_lines_before_comment = 0;
                        pending_blank_lines = 0;
                    } else {
                        comment_buf.push('\n');
                    }
                }
                if comment_buf.is_empty() {
                    blank_lines_before_comment = pending_blank_lines;
                }
                comment_buf.push_str(line);
                pending_blank_lines = 0;
                i += 1;
                continue;
            }
            if !seen_any_data && !comment_buf.is_empty() && !trimmed.starts_with('[') {
                let sec_key = self.normalize(&current_section);
                Self::commit_entry(&mut self.file_comment, &mut self.file_blank_lines, &mut self.section_comment, &mut self.section_blank_lines, &mut comment_buf, &sec_key, seen_any_data, blank_lines_before_comment);
                blank_lines_before_comment = 0;
                self.file_blank_lines = self.file_blank_lines.max(2);
            }
            seen_any_data = true;
            if trimmed.starts_with('[') {
                if let Some(end) = trimmed.find(']') {
                    let orig_section = trimmed[1..end].trim().to_string();
                    let section_name = self.normalize(&orig_section);
                    self.section_original.insert(section_name.clone(), orig_section);
                    if !comment_buf.is_empty() {
                        self.section_comment.insert(section_name.clone(), comment_buf.clone());
                        self.section_blank_lines.insert(section_name.clone(), blank_lines_before_comment);
                        blank_lines_before_comment = 0;
                        comment_buf.clear();
                    } else if pending_blank_lines > 0 {
                        self.section_blank_lines.insert(section_name.clone(), pending_blank_lines);
                    }
                    pending_blank_lines = 0;
                    current_section = section_name;
                    self.data.entry(current_section.clone()).or_default();
                    self.track_section(&current_section);
                }
                i += 1;
                continue;
            }
            if !seen_any_data {
                self.track_section(&current_section);
                seen_any_data = true;
            }
            let eq_pos = trimmed.find('=');
            let colon_pos = trimmed.find(':');
            let sep_pos = match (eq_pos, colon_pos) {
                (Some(e), Some(c)) => Some(std::cmp::min(e, c)),
                (Some(e), None) => Some(e),
                (None, Some(c)) => Some(c),
                (None, None) => {
                    if self.allow_key_only && !trimmed.is_empty() {
                        let orig_key = trimmed.to_string();
                        let key = self.normalize(trimmed);
                        if !comment_buf.is_empty() {
                            let key_comments = self.key_comment.entry(current_section.clone()).or_default();
                            key_comments.insert(key.clone(), comment_buf.clone());
                            self.key_blank_lines.entry(current_section.clone()).or_default().insert(key.clone(), blank_lines_before_comment);
                            comment_buf.clear();
                            blank_lines_before_comment = 0;
                        }
                        let section_map = self.data.entry(current_section.clone()).or_default();
                        section_map.entry(key.clone()).or_default().push(String::new());
                        self.key_only_keys.insert((current_section.clone(), key.clone()));
                        self.key_original.entry(current_section.clone()).or_default().insert(key, orig_key);
                    }
                    i += 1;
                    continue;
                }
            };
            if let Some(pos) = sep_pos {
                let orig_key = trimmed[..pos].trim().to_string();
                let key = self.normalize(&orig_key);
                let value_part = trimmed[pos + 1..].trim();
                if !comment_buf.is_empty() {
                    let key_comments = self.key_comment.entry(current_section.clone()).or_default();
                    key_comments.insert(key.clone(), comment_buf.clone());
                    self.key_blank_lines.entry(current_section.clone()).or_default().insert(key.clone(), blank_lines_before_comment);
                    comment_buf.clear();
                    blank_lines_before_comment = 0;
                }
                if self.multi_line && value_part.starts_with("<<<") {
                    let tag = value_part[3..].trim();
                    let mut multiline_content = String::new();
                    i += 1;
                    while i < lines.len() {
                        let cl = lines[i].trim_end_matches('\r');
                        let ct = cl.trim();
                        if ct == tag || (tag.is_empty() && ct.is_empty()) {
                            if multiline_content.ends_with('\n') {
                                multiline_content.pop();
                            }
                            break;
                        }
                        multiline_content.push_str(cl);
                        multiline_content.push('\n');
                        i += 1;
                    }
                    let section_map = self.data.entry(current_section.clone()).or_default();
                    section_map.entry(key.clone()).or_default().push(multiline_content);
                    self.key_original.entry(current_section.clone()).or_default().insert(key, orig_key);
                } else {
                    let value = if self.quotes {
                        if value_part.starts_with('"') {
                            if let Some(last) = value_part.rfind('"') {
                                if last > 0 {
                                    value_part[1..last].to_string()
                                } else {
                                    value_part.to_string()
                                }
                            } else {
                                value_part.to_string()
                            }
                        } else {
                            value_part.to_string()
                        }
                    } else {
                        value_part.to_string()
                    };
                    let section_map = self.data.entry(current_section.clone()).or_default();
                    let entry = section_map.entry(key.clone()).or_default();
                    if self.multi_key || entry.is_empty() {
                        entry.push(value.clone());
                    } else {
                        entry[0] = value.clone();
                    }
                    if self.allow_key_only && value.is_empty() {
                        self.key_only_keys.insert((current_section.clone(), key.clone()));
                    }
                    self.key_original.entry(current_section.clone()).or_default().insert(key, orig_key);
                }
            }
            i += 1;
        }
        if !comment_buf.is_empty() {
            let sec_key = self.normalize(&current_section);
            Self::commit_entry(&mut self.file_comment, &mut self.file_blank_lines, &mut self.section_comment, &mut self.section_blank_lines, &mut comment_buf, &sec_key, seen_any_data, blank_lines_before_comment);
        }
        self.unicode_locked = true;
        Ok(())
    }

    fn commit_entry(file_comment: &mut Option<String>, file_blank_lines: &mut u32, section_comment: &mut HashMap<String, String>, section_blank: &mut HashMap<String, u32>, comment: &mut String, section_key: &str, seen_data: bool, blank_before: u32) {
        if seen_data {
            let sec_comment = section_comment.entry(section_key.to_string()).or_default();
            if !sec_comment.is_empty() { sec_comment.push('\n'); }
            sec_comment.push_str(comment);
            section_blank.entry(section_key.to_string()).or_insert(blank_before);
        } else {
            let fc = file_comment.get_or_insert_with(String::new);
            if !fc.is_empty() { fc.push('\n'); }
            fc.push_str(comment);
            *file_blank_lines = blank_before;
        }
        comment.clear();
    }

    pub fn save_file(&self, path: &str, add_signature: bool) -> Result<()> {
        let content = self.save_string(add_signature)?;
        std::fs::write(path, &content).map_err(|_| Error::from_status(Error::FILE))
    }

    pub fn save_string(&self, add_signature: bool) -> Result<String> {
        let mut output = String::new();
        if add_signature {
            output.push('\u{FEFF}');
        }

        if let Some(comment) = &self.file_comment {
            output.push_str(comment);
            if !comment.ends_with('\n') {
                output.push('\n');
            }
            for _ in 0..self.file_blank_lines {
                output.push('\n');
            }
        }

        let mut ordered: Vec<&str> = Vec::new();
        for name in &self.section_order {
            if !name.is_empty() && self.data.contains_key(name) {
                ordered.push(name);
            }
        }
        for name in self.data.keys() {
            if !name.is_empty() && !ordered.contains(&name.as_str()) {
                ordered.push(name);
            }
        }

        let mut first = true;
        if let Some(sec_map) = self.data.get("") {
            first = false;
            let mut key_names: Vec<&String> = sec_map.keys().collect();
            key_names.sort();
            for key in key_names {
                let blank = self.key_blank_lines.get("").and_then(|m| m.get(key)).copied().unwrap_or(0);
                let comment = self.key_comment.get("").and_then(|m| m.get(key));
                self.write_entry(&mut output, "", key, &sec_map[key], blank, comment);
            }
        }

        for section in &ordered {
            let orig_section = self.section_original.get(*section)
                .map(|s| s.as_str())
                .unwrap_or(section);
            let blank = self.section_blank_lines.get(*section).copied().unwrap_or(0);
            if !first || blank > 0 {
                let count = blank.max(2);
                for _ in 0..count {
                    output.push('\n');
                }
            }
            if let Some(comment) = self.section_comment.get(*section) {
                output.push_str(comment);
                if !comment.ends_with('\n') {
                    output.push('\n');
                }
            }
            output.push('[');
            output.push_str(orig_section);
            output.push_str("]\n");
            first = false;
            if let Some(sec_map) = self.data.get(*section) {
                let mut key_names: Vec<&String> = sec_map.keys().collect();
                key_names.sort();
                for key in key_names {
                    let blank = self.key_blank_lines.get(*section).and_then(|m| m.get(key)).copied().unwrap_or(0);
                    let comment = self.key_comment.get(*section).and_then(|m| m.get(key));
                    self.write_entry(&mut output, section, key, &sec_map[key], blank, comment);
                }
            }
        }
        Ok(output)
    }

    fn write_entry(&self, output: &mut String, section: &str, key: &str, values: &[String], blank_lines: u32, comment: Option<&String>) {
        let orig_key = self.key_original.get(section)
            .and_then(|m| m.get(key))
            .map(|s| s.as_str())
            .unwrap_or(key);
        for _ in 0..blank_lines {
            output.push('\n');
        }
        if let Some(c) = comment {
            output.push_str(c);
            if !c.ends_with('\n') {
                output.push('\n');
            }
        }
        for value in values {
            let is_key_only = value.is_empty()
                && self.key_only_keys.contains(&(section.to_string(), key.to_string()));
            if self.multi_line && value.contains('\n') {
                if self.spaces {
                    output.push_str(orig_key);
                    output.push_str(" = ");
                } else {
                    output.push_str(orig_key);
                    output.push('=');
                }
                output.push_str("<<<END_OF_TEXT\n");
                output.push_str(value);
                output.push_str("\nEND_OF_TEXT\n");
            } else if is_key_only {
                output.push_str(orig_key);
                output.push('\n');
            } else {
                if self.spaces {
                    output.push_str(orig_key);
                    output.push_str(" = ");
                } else {
                    output.push_str(orig_key);
                    output.push('=');
                }
                let needs_quoting = self.quotes && !value.is_empty() && (value.starts_with(' ') || value.ends_with(' '));
                if needs_quoting {
                    output.push('"');
                    output.push_str(value);
                    output.push('"');
                } else {
                    output.push_str(value);
                }
                output.push('\n');
            }
        }
    }

    pub fn get_value<'a>(&'a self, section: &str, key: &str) -> Option<(&'a str, bool)> {
        let sec_lower = self.normalize(section);
        let key_lower = self.normalize(key);
        if let Some(sec_map) = self.data.get(&sec_lower) {
            if let Some(values) = sec_map.get(&key_lower) {
                if values.is_empty() {
                    return None;
                }
                return Some((values[0].as_str(), values.len() > 1));
            }
        }
        None
    }

    pub fn get_long(&self, section: &str, key: &str, default: i64) -> (i64, bool) {
        let sec_lower = self.normalize(section);
        let key_lower = self.normalize(key);
        if let Some(sec_map) = self.data.get(&sec_lower) {
            if let Some(values) = sec_map.get(&key_lower) {
                let has_multiple = values.len() > 1;
                if let Some(val) = values.first() {
                    let trimmed = val.trim();
                    if !trimmed.is_empty() {
                        let (digits, radix) =
                            if trimmed.len() > 2 && trimmed[..2].eq_ignore_ascii_case("0x") {
                                (&trimmed[2..], 16)
                            } else {
                                (trimmed, 10)
                            };
                        if let Ok(parsed) = i64::from_str_radix(digits, radix) {
                            return (parsed, has_multiple);
                        }
                    }
                }
                return (default, has_multiple);
            }
        }
        (default, false)
    }

    fn parse_bool(val: &str) -> Option<bool> {
        let trimmed = val.trim();
        if trimmed.is_empty() {
            return None;
        }
        let lower = trimmed.to_lowercase();
        match lower.as_str() {
            "true" | "yes" | "on" | "1" => Some(true),
            "false" | "no" | "off" | "0" => Some(false),
            _ => {
                let first = lower.as_bytes()[0];
                match first {
                    b't' | b'y' => Some(true),
                    b'f' | b'n' | b'o' => Some(false),
                    _ => None,
                }
            }
        }
    }

    pub fn get_bool(&self, section: &str, key: &str, default: bool) -> (bool, bool) {
        let sec_lower = self.normalize(section);
        let key_lower = self.normalize(key);
        if let Some(sec_map) = self.data.get(&sec_lower) {
            if let Some(values) = sec_map.get(&key_lower) {
                let has_multiple = values.len() > 1;
                if let Some(val) = values.first() {
                    let parsed = Self::parse_bool(val);
                    return (parsed.unwrap_or(default), has_multiple);
                }
            }
        }
        (default, false)
    }

    pub fn set_value(
        &mut self,
        section: &str,
        key: Option<&str>,
        value: Option<&str>,
    ) -> Result<()> {
        let sec_lower = self.normalize(section);
        let key_lower = key.map(|k| self.normalize(k));
        self.track_section(&sec_lower);
        match (key_lower, value) {
            (Some(k), Some(v)) => {
                let sec_map = self.data.entry(sec_lower).or_default();
                let entry = sec_map.entry(k).or_default();
                if entry.is_empty() {
                    entry.push(v.to_string());
                } else {
                    entry[0] = v.to_string();
                }
            }
            (None, None) => {
                self.data.entry(sec_lower).or_default();
            }
            _ => {}
        }
        Ok(())
    }

    pub fn set_value_rc(
        &mut self,
        section: &str,
        key: Option<&str>,
        value: Option<&str>,
    ) -> Result<i32> {
        let sec_lower = self.normalize(section);
        let key_lower = key.map(|k| self.normalize(k));
        self.track_section(&sec_lower);
        match (key_lower, value) {
            (Some(k), Some(v)) => {
                let existed = self
                    .data
                    .get(&sec_lower)
                    .and_then(|m| m.get(&k))
                    .is_some_and(|vals| !vals.is_empty());
                let sec_map = self.data.entry(sec_lower).or_default();
                let entry = sec_map.entry(k).or_default();
                if entry.is_empty() {
                    entry.push(v.to_string());
                } else {
                    entry[0] = v.to_string();
                }
                if existed {
                    Ok(Error::UPDATED)
                } else {
                    Ok(Error::INSERTED)
                }
            }
            (None, None) => {
                let existed = self.data.contains_key(&sec_lower);
                self.data.entry(sec_lower).or_default();
                if existed {
                    Ok(Error::UPDATED)
                } else {
                    Ok(Error::INSERTED)
                }
            }
            _ => Ok(Error::OK),
        }
    }

    pub fn set_long(&mut self, section: &str, key: &str, value: i64) -> Result<()> {
        let str_val = format!("{}", value);
        let sec_lower = self.normalize(section);
        self.track_section(&sec_lower);
        let key_lower = self.normalize(key);
        let section_map = self.data.entry(sec_lower).or_default();
        let entry = section_map.entry(key_lower).or_default();
        if entry.is_empty() {
            entry.push(str_val);
        } else {
            entry[0] = str_val;
        }
        Ok(())
    }

    pub fn set_long_ex(
        &mut self,
        section: &str,
        key: &str,
        value: i64,
        use_hex: bool,
        force_replace: bool,
    ) -> Result<()> {
        let str_val = if use_hex {
            format!("0x{:x}", value)
        } else {
            format!("{}", value)
        };
        let sec_lower = self.normalize(section);
        self.track_section(&sec_lower);
        let key_lower = self.normalize(key);
        let section_map = self.data.entry(sec_lower).or_default();
        if force_replace {
            section_map.insert(key_lower, vec![str_val]);
        } else {
            let entry = section_map.entry(key_lower).or_default();
            if entry.is_empty() {
                entry.push(str_val);
            } else {
                entry[0] = str_val;
            }
        }
        Ok(())
    }

    pub fn set_long_ex_rc(
        &mut self,
        section: &str,
        key: &str,
        value: i64,
        use_hex: bool,
        force_replace: bool,
    ) -> Result<i32> {
        let str_val = if use_hex {
            format!("0x{:x}", value)
        } else {
            format!("{}", value)
        };
        let sec_lower = self.normalize(section);
        self.track_section(&sec_lower);
        let key_lower = self.normalize(key);
        let section_map = self.data.entry(sec_lower).or_default();
        if force_replace {
            let had_key = section_map.contains_key(&key_lower);
            section_map.insert(key_lower, vec![str_val]);
            if had_key {
                Ok(Error::UPDATED)
            } else {
                Ok(Error::INSERTED)
            }
        } else {
            let entry = section_map.entry(key_lower).or_default();
            if entry.is_empty() {
                entry.push(str_val);
                Ok(Error::INSERTED)
            } else {
                entry[0] = str_val;
                Ok(Error::UPDATED)
            }
        }
    }

    pub fn set_bool(&mut self, section: &str, key: &str, value: bool) -> Result<()> {
        let str_val = if value { "true" } else { "false" };
        let sec_lower = self.normalize(section);
        self.track_section(&sec_lower);
        let key_lower = self.normalize(key);
        let section_map = self.data.entry(sec_lower).or_default();
        let entry = section_map.entry(key_lower).or_default();
        if entry.is_empty() {
            entry.push(str_val.to_string());
        } else {
            entry[0] = str_val.to_string();
        }
        Ok(())
    }

    pub fn set_bool_ex(
        &mut self,
        section: &str,
        key: &str,
        value: bool,
        force_replace: bool,
    ) -> Result<()> {
        let str_val = if value { "true" } else { "false" };
        let sec_lower = self.normalize(section);
        self.track_section(&sec_lower);
        let key_lower = self.normalize(key);
        let section_map = self.data.entry(sec_lower).or_default();
        if force_replace {
            section_map.insert(key_lower, vec![str_val.to_string()]);
        } else {
            let entry = section_map.entry(key_lower).or_default();
            if entry.is_empty() {
                entry.push(str_val.to_string());
            } else {
                entry[0] = str_val.to_string();
            }
        }
        Ok(())
    }

    pub fn set_bool_ex_rc(
        &mut self,
        section: &str,
        key: &str,
        value: bool,
        force_replace: bool,
    ) -> Result<i32> {
        let str_val = if value { "true" } else { "false" };
        let sec_lower = self.normalize(section);
        self.track_section(&sec_lower);
        let key_lower = self.normalize(key);
        let section_map = self.data.entry(sec_lower).or_default();
        if force_replace {
            let had_key = section_map.contains_key(&key_lower);
            section_map.insert(key_lower, vec![str_val.to_string()]);
            if had_key {
                Ok(Error::UPDATED)
            } else {
                Ok(Error::INSERTED)
            }
        } else {
            let entry = section_map.entry(key_lower).or_default();
            if entry.is_empty() {
                entry.push(str_val.to_string());
                Ok(Error::INSERTED)
            } else {
                entry[0] = str_val.to_string();
                Ok(Error::UPDATED)
            }
        }
    }

    pub fn get_all_sections(&self) -> std::result::Result<Vec<String>, Error> {
        let mut sections: Vec<String> = self.data.keys().cloned().collect();
        sections.sort();
        Ok(sections)
    }

    pub fn get_all_keys(&self, section: &str) -> std::result::Result<Vec<String>, Error> {
        let sec_lower = self.normalize(section);
        if let Some(sec_map) = self.data.get(&sec_lower) {
            let mut keys: Vec<String> = sec_map.keys().cloned().collect();
            keys.sort();
            Ok(keys)
        } else {
            Ok(Vec::new())
        }
    }

    pub fn get_section_size(&self, section: &str) -> std::result::Result<usize, Error> {
        let sec_lower = self.normalize(section);
        if let Some(sec_map) = self.data.get(&sec_lower) {
            Ok(sec_map.len())
        } else {
            Err(Error::from_status(Error::FAIL))
        }
    }

    pub fn delete(&mut self, section: &str, key: Option<&str>, remove_empty: bool) -> bool {
        let sec_lower = self.normalize(section);
        match key {
            Some(k) => {
                let key_lower = self.normalize(k);
                if let Some(sec_map) = self.data.get_mut(&sec_lower) {
                    let removed = sec_map.remove(&key_lower).is_some();
                    if removed && remove_empty && sec_map.is_empty() {
                        self.data.remove(&sec_lower);
                        self.section_order.retain(|s| s != &sec_lower);
                    }
                    removed
                } else {
                    false
                }
            }
            None => {
                let removed = self.data.remove(&sec_lower).is_some();
                if removed {
                    self.section_order.retain(|s| s != &sec_lower);
                }
                removed
            }
        }
    }

    pub fn section_exists(&self, section: &str) -> bool {
        if section.is_empty() {
            return false;
        }
        let sec_lower = self.normalize(section);
        self.data.contains_key(&sec_lower)
    }

    pub fn key_exists(&self, section: &str, key: &str) -> bool {
        let sec_lower = self.normalize(section);
        let key_lower = self.normalize(key);
        if let Some(sec_map) = self.data.get(&sec_lower) {
            sec_map.contains_key(&key_lower)
        } else {
            false
        }
    }

    pub fn get_double(&self, section: &str, key: &str, default: f64) -> (f64, bool) {
        let sec_lower = self.normalize(section);
        let key_lower = self.normalize(key);
        if let Some(sec_map) = self.data.get(&sec_lower) {
            if let Some(values) = sec_map.get(&key_lower) {
                let has_multiple = values.len() > 1;
                if let Some(val) = values.first() {
                    let trimmed = val.trim();
                    if !trimmed.is_empty() {
                        if let Ok(parsed) = trimmed.parse::<f64>() {
                            return (parsed, has_multiple);
                        }
                    }
                }
                return (default, has_multiple);
            }
        }
        (default, false)
    }

    pub fn set_double(&mut self, section: &str, key: &str, value: f64) -> Result<()> {
        let str_val = format!("{}", value);
        let sec_lower = self.normalize(section);
        self.track_section(&sec_lower);
        let key_lower = self.normalize(key);
        let section_map = self.data.entry(sec_lower).or_default();
        let entry = section_map.entry(key_lower).or_default();
        if entry.is_empty() {
            entry.push(str_val);
        } else {
            entry[0] = str_val;
        }
        Ok(())
    }

    pub fn set_double_ex(
        &mut self,
        section: &str,
        key: &str,
        value: f64,
        force_replace: bool,
    ) -> Result<()> {
        let str_val = format!("{}", value);
        let sec_lower = self.normalize(section);
        self.track_section(&sec_lower);
        let key_lower = self.normalize(key);
        let section_map = self.data.entry(sec_lower).or_default();
        if force_replace {
            section_map.insert(key_lower, vec![str_val]);
        } else {
            let entry = section_map.entry(key_lower).or_default();
            if entry.is_empty() {
                entry.push(str_val);
            } else {
                entry[0] = str_val;
            }
        }
        Ok(())
    }

    pub fn set_double_ex_rc(
        &mut self,
        section: &str,
        key: &str,
        value: f64,
        force_replace: bool,
    ) -> Result<i32> {
        let str_val = format!("{}", value);
        let sec_lower = self.normalize(section);
        self.track_section(&sec_lower);
        let key_lower = self.normalize(key);
        let section_map = self.data.entry(sec_lower).or_default();
        if force_replace {
            let had_key = section_map.contains_key(&key_lower);
            section_map.insert(key_lower, vec![str_val]);
            if had_key {
                Ok(Error::UPDATED)
            } else {
                Ok(Error::INSERTED)
            }
        } else {
            let entry = section_map.entry(key_lower).or_default();
            if entry.is_empty() {
                entry.push(str_val);
                Ok(Error::INSERTED)
            } else {
                entry[0] = str_val;
                Ok(Error::UPDATED)
            }
        }
    }

    pub fn get_all_values(
        &self,
        section: &str,
        key: &str,
    ) -> std::result::Result<Vec<String>, Error> {
        let sec_lower = self.normalize(section);
        let key_lower = self.normalize(key);
        if let Some(sec_map) = self.data.get(&sec_lower) {
            if let Some(values) = sec_map.get(&key_lower) {
                return Ok(values.clone());
            }
        }
        Ok(Vec::new())
    }

    pub fn get_section(&self, section: &str) -> std::result::Result<Vec<(String, String)>, Error> {
        let sec_lower = self.normalize(section);
        if let Some(sec_map) = self.data.get(&sec_lower) {
            let mut pairs: Vec<(String, String)> = sec_map
                .iter()
                .map(|(k, v)| (k.clone(), v.first().cloned().unwrap_or_default()))
                .collect();
            pairs.sort_by(|a, b| a.0.cmp(&b.0));
            Ok(pairs)
        } else {
            Ok(Vec::new())
        }
    }

    pub fn delete_value(
        &mut self,
        section: &str,
        key: &str,
        value: &str,
        remove_empty: bool,
    ) -> bool {
        let sec_lower = self.normalize(section);
        let key_lower = self.normalize(key);
        if let Some(sec_map) = self.data.get_mut(&sec_lower) {
            if let Some(values) = sec_map.get_mut(&key_lower) {
                if let Some(pos) = values.iter().position(|v| v == value) {
                    values.remove(pos);
                    if values.is_empty() && remove_empty {
                        sec_map.remove(&key_lower);
                        if sec_map.is_empty() {
                            self.data.remove(&sec_lower);
                            self.section_order.retain(|s| s != &sec_lower);
                        }
                    }
                    return true;
                }
            }
        }
        false
    }

    pub fn set_unicode(&mut self, is_utf8: bool) -> Result<()> {
        if !self.unicode_locked {
            self.unicode = is_utf8;
        }
        Ok(())
    }

    pub fn is_unicode(&self) -> bool {
        self.unicode
    }

    pub fn set_multi_key(&mut self, allow: bool) -> Result<()> {
        self.multi_key = allow;
        Ok(())
    }

    pub fn is_multi_key(&self) -> bool {
        self.multi_key
    }

    pub fn set_multi_line(&mut self, allow: bool) -> Result<()> {
        self.multi_line = allow;
        Ok(())
    }

    pub fn is_multi_line(&self) -> bool {
        self.multi_line
    }

    pub fn set_spaces(&mut self, spaces: bool) -> Result<()> {
        self.spaces = spaces;
        Ok(())
    }

    pub fn using_spaces(&self) -> bool {
        self.spaces
    }

    pub fn set_quotes(&mut self, quotes: bool) -> Result<()> {
        self.quotes = quotes;
        Ok(())
    }

    pub fn using_quotes(&self) -> bool {
        self.quotes
    }

    pub fn set_allow_key_only(&mut self, allow: bool) -> Result<()> {
        self.allow_key_only = allow;
        Ok(())
    }

    pub fn get_allow_key_only(&self) -> bool {
        self.allow_key_only
    }

    pub fn convert_to_store(&self, input: &str) -> Result<String> {
        Ok(input.to_string())
    }
}

impl Drop for SimpleIni {
    fn drop(&mut self) {}
}

// ---- Case-sensitive SimpleIni (CSimpleIniCaseA) ----

#[derive(Debug, Clone)]
pub struct SimpleIniCase {
    data: IniData,
    section_order: Vec<String>,
    multi_key: bool,
    multi_line: bool,
    spaces: bool,
    quotes: bool,
    allow_key_only: bool,
    key_only_keys: HashSet<(String, String)>,
}

impl SimpleIniCase {
    pub fn new(_is_utf8: bool, multi_key: bool, multi_line: bool) -> Result<Self> {
        Ok(Self {
            data: HashMap::new(),
            section_order: Vec::new(),
            multi_key,
            multi_line,
            spaces: true,
            quotes: false,
            allow_key_only: false,
            key_only_keys: HashSet::new(),
        })
    }

    fn track_section(&mut self, name: &str) {
        if !self.section_order.contains(&name.to_string()) {
            self.section_order.push(name.to_string());
        }
    }

    pub fn load_data(&mut self, data: &str) -> Result<()> {
        let mut current_section = String::new();
        let data = data.trim_start_matches('\u{FEFF}');
        let data = data.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<&str> = data.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i].trim_end_matches('\r');
            let trimmed = line.trim();
            if trimmed.is_empty() {
                i += 1;
                continue;
            }
            if trimmed.starts_with(';') || trimmed.starts_with('#') {
                i += 1;
                continue;
            }
            if trimmed.starts_with('[') {
                if let Some(end) = trimmed.find(']') {
                    let section_name = trimmed[1..end].trim().to_string();
                    current_section = section_name;
                    self.data.entry(current_section.clone()).or_default();
                    self.track_section(&current_section);
                }
                i += 1;
                continue;
            }
            let eq_pos = trimmed.find('=');
            let colon_pos = trimmed.find(':');
            let sep_pos = match (eq_pos, colon_pos) {
                (Some(e), Some(c)) => Some(std::cmp::min(e, c)),
                (Some(e), None) => Some(e),
                (None, Some(c)) => Some(c),
                (None, None) => {
                    if self.allow_key_only && !trimmed.is_empty() {
                        let key = trimmed.to_string();
                        let section_map = self.data.entry(current_section.clone()).or_default();
                        section_map.entry(key).or_default().push(String::new());
                    }
                    i += 1;
                    continue;
                }
            };
            if let Some(pos) = sep_pos {
                let key = trimmed[..pos].trim().to_string();
                let value_part = trimmed[pos + 1..].trim();
                if self.multi_line && value_part.starts_with("<<<") {
                    let tag = value_part[3..].trim();
                    let mut multiline_content = String::new();
                    i += 1;
                    while i < lines.len() {
                        let cl = lines[i].trim_end_matches('\r');
                        let ct = cl.trim();
                        if ct == tag || (tag.is_empty() && ct.is_empty()) {
                            if multiline_content.ends_with('\n') {
                                multiline_content.pop();
                            }
                            break;
                        }
                        multiline_content.push_str(cl);
                        multiline_content.push('\n');
                        i += 1;
                    }
                    let section_map = self.data.entry(current_section.clone()).or_default();
                    section_map.entry(key).or_default().push(multiline_content);
                } else {
                    let value = if self.quotes {
                        if value_part.starts_with('"') {
                            if let Some(last) = value_part.rfind('"') {
                                if last > 0 {
                                    value_part[1..last].to_string()
                                } else {
                                    value_part.to_string()
                                }
                            } else {
                                value_part.to_string()
                            }
                        } else {
                            value_part.to_string()
                        }
                    } else {
                        value_part.to_string()
                    };
                    let section_map = self.data.entry(current_section.clone()).or_default();
                    let entry = section_map.entry(key).or_default();
                    if self.multi_key || entry.is_empty() {
                        entry.push(value);
                    } else {
                        entry[0] = value;
                    }
                }
            }
            i += 1;
        }
        Ok(())
    }

    pub fn get_value<'a>(&'a self, section: &str, key: &str) -> Option<(&'a str, bool)> {
        if let Some(sec_map) = self.data.get(section) {
            if let Some(values) = sec_map.get(key) {
                if values.is_empty() {
                    return None;
                }
                return Some((values[0].as_str(), values.len() > 1));
            }
        }
        None
    }

    pub fn section_exists(&self, section: &str) -> bool {
        if section.is_empty() {
            return false;
        }
        self.data.contains_key(section)
    }

    pub fn key_exists(&self, section: &str, key: &str) -> bool {
        if let Some(sec_map) = self.data.get(section) {
            sec_map.contains_key(key)
        } else {
            false
        }
    }

    pub fn set_value(
        &mut self,
        section: &str,
        key: Option<&str>,
        value: Option<&str>,
    ) -> Result<()> {
        self.track_section(section);
        match (key, value) {
            (Some(k), Some(v)) => {
                let sec_map = self.data.entry(section.to_string()).or_default();
                let entry = sec_map.entry(k.to_string()).or_default();
                if entry.is_empty() {
                    entry.push(v.to_string());
                } else {
                    entry[0] = v.to_string();
                }
            }
            (None, None) => {
                self.data.entry(section.to_string()).or_default();
            }
            _ => {}
        }
        Ok(())
    }

    pub fn set_value_rc(
        &mut self,
        section: &str,
        key: Option<&str>,
        value: Option<&str>,
    ) -> Result<i32> {
        self.track_section(section);
        match (key, value) {
            (Some(k), Some(v)) => {
                let existed = self
                    .data
                    .get(section)
                    .and_then(|m| m.get(k))
                    .is_some_and(|vals| !vals.is_empty());
                let sec_map = self.data.entry(section.to_string()).or_default();
                let entry = sec_map.entry(k.to_string()).or_default();
                if entry.is_empty() {
                    entry.push(v.to_string());
                } else {
                    entry[0] = v.to_string();
                }
                if existed {
                    Ok(Error::UPDATED)
                } else {
                    Ok(Error::INSERTED)
                }
            }
            (None, None) => {
                let existed = self.data.contains_key(section);
                self.data.entry(section.to_string()).or_default();
                if existed {
                    Ok(Error::UPDATED)
                } else {
                    Ok(Error::INSERTED)
                }
            }
            _ => Ok(Error::OK),
        }
    }

    pub fn delete(&mut self, section: &str, key: Option<&str>, remove_empty: bool) -> bool {
        match key {
            Some(k) => {
                if let Some(sec_map) = self.data.get_mut(section) {
                    let removed = sec_map.remove(k).is_some();
                    if removed && remove_empty && sec_map.is_empty() {
                        self.data.remove(section);
                        self.section_order.retain(|s| s != section);
                    }
                    removed
                } else {
                    false
                }
            }
            None => {
                let removed = self.data.remove(section).is_some();
                if removed {
                    self.section_order.retain(|s| s != section);
                }
                removed
            }
        }
    }

    pub fn get_all_keys(&self, section: &str) -> std::result::Result<Vec<String>, Error> {
        if let Some(sec_map) = self.data.get(section) {
            let mut keys: Vec<String> = sec_map.keys().cloned().collect();
            keys.sort();
            Ok(keys)
        } else {
            Ok(Vec::new())
        }
    }

    pub fn get_section_size(&self, section: &str) -> std::result::Result<usize, Error> {
        if let Some(sec_map) = self.data.get(section) {
            Ok(sec_map.len())
        } else {
            Err(Error::from_status(Error::FAIL))
        }
    }

    pub fn get_all_sections(&self) -> std::result::Result<Vec<String>, Error> {
        let mut sections: Vec<String> = self.data.keys().cloned().collect();
        sections.sort();
        Ok(sections)
    }
}

impl Drop for SimpleIniCase {
    fn drop(&mut self) {}
}

pub fn utf8_signature() -> &'static str {
    "\u{FEFF}"
}

// ---- FILE*, istream/ostream, OutputWriter callback ----

impl SimpleIni {
    pub fn load_file_fp(&mut self, path: &str) -> Result<()> {
        self.load_file(path)
    }

    pub fn save_file_fp(&self, path: &str, add_signature: bool) -> Result<()> {
        self.save_file(path, add_signature)
    }

    #[cfg(feature = "iostream")]
    pub fn load_data_istream_file(&mut self, path: &str) -> Result<()> {
        let bytes = std::fs::read(path).map_err(|_| Error::from_status(Error::FAIL))?;
        if bytes.contains(&0u8) {
            return Err(Error::from_status(Error::FAIL));
        }
        let content = String::from_utf8(bytes).map_err(|_| Error::from_status(Error::FAIL))?;
        self.load_data(&content)
    }

    #[cfg(feature = "iostream")]
    pub fn save_ostream_file(&self, path: &str, add_signature: bool) -> Result<()> {
        let content = self.save_string(add_signature)?;
        std::fs::write(path, &content).map_err(|_| Error::from_status(Error::FILE))
    }

    pub fn save_output_writer(&self, add_signature: bool) -> Result<String> {
        self.save_string(add_signature)
    }

    pub fn load_data_twice(&mut self, data1: &str, data2: &str) -> Result<()> {
        self.load_data(data1)?;
        self.load_data(data2)
    }

    pub fn load_file_mem(&mut self, data: &str) -> Result<()> {
        self.load_data(data)
    }

    #[cfg(feature = "iostream")]
    pub fn load_istream_twice(&mut self, data1: &str, data2: &str) -> Result<()> {
        self.load_data(data1)?;
        self.load_data(data2)
    }
}

// ---- Wide-char SimpleIni (CSimpleIniW) — gated by SI_CONVERT_GENERIC ----

#[cfg(feature = "convert-generic")]
#[derive(Debug, Clone)]
pub struct SimpleIniW {
    inner: SimpleIni,
}

#[cfg(feature = "convert-generic")]
impl SimpleIniW {
    pub fn new(is_utf8: bool, multi_key: bool, multi_line: bool) -> Result<Self> {
        Ok(Self {
            inner: SimpleIni::new(is_utf8, multi_key, multi_line)?,
        })
    }

    pub fn load_file(&mut self, path: &str) -> Result<()> {
        self.inner.load_file(path)
    }

    pub fn load_data(&mut self, data: &str) -> Result<()> {
        self.inner.load_data(data)
    }

    pub fn get_value<'a>(&'a self, section: &str, key: &str) -> Option<(&'a str, bool)> {
        self.inner.get_value(section, key)
    }

    pub fn save_string(&self, add_signature: bool) -> Result<String> {
        self.inner.save_string(add_signature)
    }
}

#[cfg(feature = "convert-generic")]
impl Drop for SimpleIniW {
    fn drop(&mut self) {}
}

// ---- SI_UTF8 encoding/decoding helpers — gated by SI_CONVERT_GENERIC ------

#[cfg(feature = "convert-generic")]
pub fn utf8_decode(src: &mut &[u8]) -> Option<u32> {
    if src.is_empty() {
        return None;
    }
    let byte = src[0];
    let (cp, len) = if byte < 0x80 {
        (byte as u32, 1)
    } else if byte >= 0xC2 && byte < 0xE0 && src.len() >= 2 {
        let b1 = src[1];
        if (b1 & 0xC0) != 0x80 {
            return None;
        }
        (((byte & 0x1F) as u32) << 6 | (b1 & 0x3F) as u32, 2)
    } else if byte >= 0xE0 && byte < 0xF0 && src.len() >= 3 {
        let b1 = src[1];
        let b2 = src[2];
        if (b1 & 0xC0) != 0x80 || (b2 & 0xC0) != 0x80 {
            return None;
        }
        let cp = ((byte & 0x0F) as u32) << 12
            | ((b1 & 0x3F) as u32) << 6
            | (b2 & 0x3F) as u32;
        if cp < 0x0800 {
            return None;
        }
        (cp, 3)
    } else if byte >= 0xF0 && byte < 0xF8 && src.len() >= 4 {
        let b1 = src[1];
        let b2 = src[2];
        let b3 = src[3];
        if (b1 & 0xC0) != 0x80 || (b2 & 0xC0) != 0x80 || (b3 & 0xC0) != 0x80 {
            return None;
        }
        let cp = ((byte & 0x07) as u32) << 18
            | ((b1 & 0x3F) as u32) << 12
            | ((b2 & 0x3F) as u32) << 6
            | (b3 & 0x3F) as u32;
        if cp < 0x10000 {
            return None;
        }
        (cp, 4)
    } else {
        return None;
    };
    *src = &src[len..];
    Some(cp)
}

#[cfg(feature = "convert-generic")]
pub fn utf8_encode(cp: u32) -> std::result::Result<[u8; 4], usize> {
    let cp = if cp > 0x10FFFF || (0xD800..=0xDFFF).contains(&cp) {
        0xFFFD
    } else {
        cp
    };
    let mut buf = [0u8; 4];
    let n = if cp < 0x80 {
        buf[0] = cp as u8;
        1
    } else if cp < 0x800 {
        buf[0] = 0xC0 | (cp >> 6) as u8;
        buf[1] = 0x80 | (cp & 0x3F) as u8;
        2
    } else if cp < 0x10000 {
        buf[0] = 0xE0 | (cp >> 12) as u8;
        buf[1] = 0x80 | ((cp >> 6) & 0x3F) as u8;
        buf[2] = 0x80 | (cp & 0x3F) as u8;
        3
    } else {
        buf[0] = 0xF0 | (cp >> 18) as u8;
        buf[1] = 0x80 | ((cp >> 12) & 0x3F) as u8;
        buf[2] = 0x80 | ((cp >> 6) & 0x3F) as u8;
        buf[3] = 0x80 | (cp & 0x3F) as u8;
        4
    };
    let mut out = [0u8; 4];
    out[..n].copy_from_slice(&buf[..n]);
    Ok(out)
}

#[cfg(feature = "convert-generic")]
pub fn utf8_replacement() -> u32 {
    0xFFFD
}
