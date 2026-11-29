//! OpenStep property-list reader and writer for Xcode `project.pbxproj` files.
//!
//! The parser keeps dictionary key order, unknown keys, and object classes. The
//! writer produces a canonical, Xcode-friendly representation of the same tree,
//! so editing a value never drops data LXcode does not understand.

use std::fmt;
use std::ops::Range;

/// A value in an OpenStep property list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    String(String),
    Array(Vec<Value>),
    Dict(Dict),
    Data(Vec<u8>),
}

/// An insertion-ordered dictionary.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dict {
    pub entries: Vec<(String, Value)>,
}

impl Dict {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.entries
            .iter_mut()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Value::as_str)
    }

    pub fn get_dict(&self, key: &str) -> Option<&Dict> {
        self.get(key).and_then(Value::as_dict)
    }

    pub fn get_array(&self, key: &str) -> Option<&[Value]> {
        self.get(key).and_then(Value::as_array)
    }

    pub fn insert(&mut self, key: impl Into<String>, value: Value) {
        let key = key.into();
        if let Some((_, existing)) = self.entries.iter_mut().find(|(name, _)| *name == key) {
            *existing = value;
        } else {
            self.entries.push((key, value));
        }
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_dict(&self) -> Option<&Dict> {
        match self {
            Self::Dict(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Self::Array(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_strings(&self) -> Vec<&str> {
        self.as_array()
            .map(|items| items.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

/// Parses an OpenStep property list.
pub fn parse(source: &str) -> Result<Value, ParseError> {
    let mut parser = Parser {
        chars: source.chars().collect(),
        position: 0,
        line: 1,
    };
    parser.skip_trivia()?;
    let value = parser.parse_value()?;
    parser.skip_trivia()?;
    if parser.position < parser.chars.len() {
        return Err(parser.error("unexpected trailing content"));
    }
    Ok(value)
}

/// Serializes a property list using Xcode's tab-indented style.
pub fn write(value: &Value) -> String {
    let mut output = String::new();
    write_value(value, 0, &mut output);
    output.push('\n');
    output
}

/// Parses a raw-byte plist, rejecting files that are not valid UTF-8.
pub fn parse_bytes(bytes: &[u8]) -> Result<Value, ParseError> {
    let source = std::str::from_utf8(bytes).map_err(|_| ParseError {
        line: 1,
        message: "project file is not valid UTF-8".into(),
    })?;
    parse(source)
}

fn write_value(value: &Value, depth: usize, output: &mut String) {
    match value {
        Value::String(text) => output.push_str(&quote(text)),
        Value::Data(bytes) => {
            output.push('<');
            for byte in bytes {
                output.push_str(&format!("{byte:02X}"));
            }
            output.push('>');
        }
        Value::Array(items) => {
            if items.is_empty() {
                output.push_str("(\n");
                write_tabs(depth, output);
                output.push(')');
                return;
            }
            output.push_str("(\n");
            for item in items {
                write_tabs(depth + 1, output);
                write_value(item, depth + 1, output);
                output.push_str(",\n");
            }
            write_tabs(depth, output);
            output.push(')');
        }
        Value::Dict(dict) => {
            if dict.entries.is_empty() {
                output.push_str("{\n");
                write_tabs(depth, output);
                output.push('}');
                return;
            }
            output.push_str("{\n");
            for (key, child) in &dict.entries {
                write_tabs(depth + 1, output);
                output.push_str(&quote(key));
                output.push_str(" = ");
                write_value(child, depth + 1, output);
                output.push_str(";\n");
            }
            write_tabs(depth, output);
            output.push('}');
        }
    }
}

fn write_tabs(depth: usize, output: &mut String) {
    for _ in 0..depth {
        output.push('\t');
    }
}

fn quote(text: &str) -> String {
    let needs_quotes = text.is_empty()
        || !text
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '/' | '$' | ':'));

    if !needs_quotes {
        return text.to_owned();
    }

    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for ch in text.chars() {
        match ch {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            '\r' => quoted.push_str("\\r"),
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

struct Parser {
    chars: Vec<char>,
    position: usize,
    line: usize,
}

impl Parser {
    fn error(&self, message: impl Into<String>) -> ParseError {
        ParseError {
            line: self.line,
            message: message.into(),
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.position + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.position += 1;
        if ch == '\n' {
            self.line += 1;
        }
        Some(ch)
    }

    fn skip_trivia(&mut self) -> Result<(), ParseError> {
        loop {
            match self.peek() {
                Some(ch) if ch.is_whitespace() => {
                    self.bump();
                }
                Some('/') if self.peek_at(1) == Some('/') => {
                    while let Some(ch) = self.peek() {
                        self.bump();
                        if ch == '\n' {
                            break;
                        }
                    }
                }
                Some('/') if self.peek_at(1) == Some('*') => {
                    let start = self.line;
                    self.bump();
                    self.bump();
                    loop {
                        match self.peek() {
                            None => {
                                return Err(ParseError {
                                    line: start,
                                    message: "unterminated comment".into(),
                                })
                            }
                            Some('*') if self.peek_at(1) == Some('/') => {
                                self.bump();
                                self.bump();
                                break;
                            }
                            _ => {
                                self.bump();
                            }
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn parse_value(&mut self) -> Result<Value, ParseError> {
        self.skip_trivia()?;
        match self.peek() {
            Some('{') => self.parse_dict(),
            Some('(') => self.parse_array(),
            Some('"') => Ok(Value::String(self.parse_quoted()?)),
            Some('<') => self.parse_data(),
            Some(_) => Ok(Value::String(self.parse_bare()?)),
            None => Err(self.error("unexpected end of input")),
        }
    }

    fn parse_dict(&mut self) -> Result<Value, ParseError> {
        self.expect('{')?;
        let mut dict = Dict::new();
        loop {
            self.skip_trivia()?;
            match self.peek() {
                Some('}') => {
                    self.bump();
                    return Ok(Value::Dict(dict));
                }
                None => return Err(self.error("unterminated dictionary")),
                _ => {}
            }

            let key = match self.peek() {
                Some('"') => self.parse_quoted()?,
                _ => self.parse_bare()?,
            };
            self.skip_trivia()?;
            self.expect('=')?;
            let value = self.parse_value()?;
            self.skip_trivia()?;
            self.expect(';')?;
            dict.insert(key, value);
        }
    }

    fn parse_array(&mut self) -> Result<Value, ParseError> {
        self.expect('(')?;
        let mut items = Vec::new();
        loop {
            self.skip_trivia()?;
            match self.peek() {
                Some(')') => {
                    self.bump();
                    return Ok(Value::Array(items));
                }
                None => return Err(self.error("unterminated array")),
                _ => {}
            }
            items.push(self.parse_value()?);
            self.skip_trivia()?;
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(')') => {
                    self.bump();
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.error("expected ',' or ')' in array")),
            }
        }
    }

    fn parse_quoted(&mut self) -> Result<String, ParseError> {
        self.expect('"')?;
        let mut text = String::new();
        loop {
            match self.bump() {
                None => return Err(self.error("unterminated string")),
                Some('"') => return Ok(text),
                Some('\\') => match self.bump() {
                    None => return Err(self.error("unterminated escape")),
                    Some('n') => text.push('\n'),
                    Some('t') => text.push('\t'),
                    Some('r') => text.push('\r'),
                    Some('"') => text.push('"'),
                    Some('\\') => text.push('\\'),
                    Some('U') | Some('u') => {
                        let mut hex = String::new();
                        for _ in 0..4 {
                            if let Some(ch) = self.bump() {
                                hex.push(ch);
                            }
                        }
                        if let Ok(code) = u32::from_str_radix(&hex, 16) {
                            if let Some(ch) = char::from_u32(code) {
                                text.push(ch);
                            }
                        }
                    }
                    Some(other) => text.push(other),
                },
                Some(ch) => text.push(ch),
            }
        }
    }

    fn parse_data(&mut self) -> Result<Value, ParseError> {
        self.expect('<')?;
        let mut digits = String::new();
        loop {
            match self.bump() {
                None => return Err(self.error("unterminated data literal")),
                Some('>') => break,
                Some(ch) if ch.is_whitespace() => {}
                Some(ch) if ch.is_ascii_hexdigit() => digits.push(ch),
                Some(ch) => return Err(self.error(format!("invalid data digit '{ch}'"))),
            }
        }
        if digits.len() % 2 != 0 {
            return Err(self.error("data literal has an odd number of digits"));
        }
        let mut bytes = Vec::with_capacity(digits.len() / 2);
        let chars: Vec<char> = digits.chars().collect();
        for pair in chars.chunks(2) {
            let value = u8::from_str_radix(&format!("{}{}", pair[0], pair[1]), 16)
                .map_err(|_| self.error("invalid data literal"))?;
            bytes.push(value);
        }
        Ok(Value::Data(bytes))
    }

    fn parse_bare(&mut self) -> Result<String, ParseError> {
        let start = self.position;
        while let Some(ch) = self.peek() {
            if ch.is_whitespace()
                || matches!(
                    ch,
                    '{' | '}' | '(' | ')' | '=' | ';' | ',' | '<' | '>' | '"'
                )
            {
                break;
            }
            if ch == '/' && matches!(self.peek_at(1), Some('/') | Some('*')) {
                break;
            }
            self.bump();
        }
        if self.position == start {
            return Err(self.error("expected a value"));
        }
        Ok(self.chars[start..self.position].iter().collect())
    }

    fn expect(&mut self, expected: char) -> Result<(), ParseError> {
        match self.peek() {
            Some(ch) if ch == expected => {
                self.bump();
                Ok(())
            }
            Some(ch) => Err(self.error(format!("expected '{expected}', found '{ch}'"))),
            None => Err(self.error(format!("expected '{expected}', found end of input"))),
        }
    }
}

/// Byte ranges of a top-level object section, used for diagnostics.
pub fn dict_entry_ranges(dict: &Dict) -> Vec<(String, Range<usize>)> {
    let mut ranges = Vec::with_capacity(dict.entries.len());
    let mut offset = 0;
    for (name, _) in &dict.entries {
        let length = name.len();
        ranges.push((name.clone(), offset..offset + length));
        offset += length + 1;
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"// !$*UTF8*$!
{
	archiveVersion = 1;
	classes = {
	};
	objects = {
		AAAA = {
			isa = PBXFileReference;
			lastKnownFileType = sourcecode.swift;
			path = "My App.swift";
			sourceTree = "<group>";
			customFlag = "preserved";
		};
	};
	rootObject = AAAA /* Project object */;
}
"#;

    #[test]
    fn parses_and_round_trips() {
        let value = parse(SAMPLE).expect("valid plist");
        let dict = value.as_dict().expect("root dictionary");
        assert_eq!(dict.get_str("rootObject"), Some("AAAA"));
        assert_eq!(dict.get_dict("classes").map(Dict::is_empty), Some(true));

        let objects = dict.get_dict("objects").unwrap();
        let file = objects.get_dict("AAAA").unwrap();
        assert_eq!(file.get_str("path"), Some("My App.swift"));
        assert_eq!(file.get_str("customFlag"), Some("preserved"));

        let written = write(&value);
        let reparsed = parse(&written).expect("writer output is valid");
        assert_eq!(value, reparsed);
    }

    #[test]
    fn preserves_entry_order() {
        let value = parse("{\n\tz = 1;\n\ta = 2;\n\tm = 3;\n}").unwrap();
        let keys: Vec<&str> = value
            .as_dict()
            .unwrap()
            .entries
            .iter()
            .map(|(key, _)| key.as_str())
            .collect();
        assert_eq!(keys, ["z", "a", "m"]);
    }

    #[test]
    fn handles_comments_and_escapes() {
        let value =
            parse("{ /* before */ a = \"line\\nbreak\"; // after\n b = (one, \"two\", 3,); }")
                .unwrap();
        let dict = value.as_dict().unwrap();
        assert_eq!(dict.get_str("a"), Some("line\nbreak"));
        assert_eq!(dict.get_array("b").unwrap().len(), 3);
    }

    #[test]
    fn rejects_truncated_input() {
        assert!(parse("{\n\ta = 1;\n").is_err());
        assert!(parse("{\n\ta = ;\n}").is_err());
    }
}
