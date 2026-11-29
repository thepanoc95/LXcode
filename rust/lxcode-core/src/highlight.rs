//! Small, dependency-free tokenizers for the languages LXcode edits.
//!
//! Tokenizers are line-oriented and carry just enough state for multi-line
//! comments and strings, which is what the iced text editor's highlighter hook
//! requires. They intentionally model Xcode's dark-theme categories rather than
//! every grammar production.

use std::ops::Range;

use crate::language::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind {
    Plain,
    Keyword,
    Type,
    String,
    Comment,
    Number,
    Preprocessor,
    Attribute,
    Constant,
    Lifetime,
    Function,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LexState {
    /// Nesting depth of an open `/* ... */` comment.
    pub block_comment_depth: u16,
    /// Set while inside a Swift `"""` literal.
    pub multiline_string: bool,
}

/// Tokenizes one line, starting from the state produced by the previous line.
pub fn highlight_line(
    language: Language,
    line: &str,
    state: &mut LexState,
) -> Vec<(Range<usize>, TokenKind)> {
    match language {
        Language::Swift => swift(line, state),
        Language::Rust => rust(line, state),
        Language::C
        | Language::Cpp
        | Language::ObjectiveC
        | Language::ObjectiveCpp
        | Language::CHeader
        | Language::CppHeader
        | Language::Metal => c_family(line, state),
        _ => Vec::new(),
    }
}

fn push_spans(
    spans: &mut Vec<(Range<usize>, TokenKind)>,
    start: usize,
    end: usize,
    kind: TokenKind,
) {
    if start < end {
        spans.push((start..end, kind));
    }
}

fn ident_start(ch: char) -> bool {
    ch == '_' || ch.is_alphabetic()
}

fn ident_continue(ch: char) -> bool {
    ch == '_' || ch.is_alphanumeric()
}

fn scan_while(line: &str, start: usize, predicate: impl Fn(char) -> bool) -> usize {
    let mut end = start;
    for (offset, ch) in line[start..].char_indices() {
        if !predicate(ch) {
            return start + offset;
        }
        end = start + offset + ch.len_utf8();
    }
    end
}

/// Consumes a quoted literal beginning at `start` (the opening quote) and
/// returns the end offset, or `None` when the literal continues past the line.
fn quoted_literal(line: &str, start: usize, quote: char, escapes: bool) -> (usize, bool) {
    let mut escapes_next = false;
    let mut end = start + quote.len_utf8();
    while end < line.len() {
        let ch = line[end..].chars().next().unwrap();
        end += ch.len_utf8();
        if escapes_next {
            escapes_next = false;
            continue;
        }
        if escapes && ch == '\\' {
            escapes_next = true;
            continue;
        }
        if ch == quote {
            return (end, true);
        }
    }
    (end, false)
}

fn consume_block_comment(
    line: &str,
    mut index: usize,
    state: &mut LexState,
    spans: &mut Vec<(Range<usize>, TokenKind)>,
    start: usize,
) -> usize {
    while index < line.len() {
        if line[index..].starts_with("*/") {
            index += 2;
            state.block_comment_depth = state.block_comment_depth.saturating_sub(1);
            if state.block_comment_depth == 0 {
                push_spans(spans, start, index, TokenKind::Comment);
                return index;
            }
        } else if line[index..].starts_with("/*") {
            index += 2;
            state.block_comment_depth += 1;
        } else {
            let ch = line[index..].chars().next().unwrap();
            index += ch.len_utf8();
        }
    }
    push_spans(spans, start, line.len(), TokenKind::Comment);
    line.len()
}

fn c_family(line: &str, state: &mut LexState) -> Vec<(Range<usize>, TokenKind)> {
    const KEYWORDS: &[&str] = &[
        "auto",
        "break",
        "case",
        "catch",
        "class",
        "const",
        "constexpr",
        "continue",
        "default",
        "delete",
        "do",
        "else",
        "enum",
        "explicit",
        "export",
        "extern",
        "final",
        "for",
        "friend",
        "goto",
        "if",
        "inline",
        "mutable",
        "namespace",
        "new",
        "noexcept",
        "operator",
        "override",
        "private",
        "protected",
        "public",
        "register",
        "return",
        "sizeof",
        "static",
        "struct",
        "switch",
        "template",
        "this",
        "throw",
        "try",
        "typedef",
        "typename",
        "union",
        "using",
        "virtual",
        "volatile",
        "while",
        "concept",
        "consteval",
        "constinit",
        "co_await",
        "co_return",
        "co_yield",
        "decltype",
        "requires",
        "static_assert",
        "alignas",
        "alignof",
        "nullptr",
        "true",
        "false",
        "import",
        "module",
    ];
    const TYPES: &[&str] = &[
        "bool",
        "char",
        "double",
        "float",
        "int",
        "long",
        "short",
        "signed",
        "unsigned",
        "void",
        "wchar_t",
        "char8_t",
        "char16_t",
        "char32_t",
        "size_t",
        "ptrdiff_t",
        "int8_t",
        "int16_t",
        "int32_t",
        "int64_t",
        "uint8_t",
        "uint16_t",
        "uint32_t",
        "uint64_t",
        "id",
        "BOOL",
        "NSInteger",
        "NSUInteger",
        "CGFloat",
        "instancetype",
    ];
    const CONSTANTS: &[&str] = &["NULL", "nil", "Nil", "YES", "NO", "std", "self", "super"];

    let mut spans = Vec::new();
    let mut index = 0;
    let mut at_line_start = true;

    if state.block_comment_depth > 0 {
        index = consume_block_comment(line, 0, state, &mut spans, 0);
    }

    while index < line.len() {
        let ch = line[index..].chars().next().unwrap();
        let next = line[index + ch.len_utf8()..].chars().next();

        if ch.is_whitespace() {
            at_line_start = false;
            index += ch.len_utf8();
            continue;
        }

        if line[index..].starts_with("//") {
            push_spans(&mut spans, index, line.len(), TokenKind::Comment);
            break;
        }

        if line[index..].starts_with("/*") {
            let start = index;
            index += 2;
            state.block_comment_depth = 1;
            index = consume_block_comment(line, index, state, &mut spans, start);
            at_line_start = false;
            continue;
        }

        if at_line_start && ch == '#' {
            push_spans(&mut spans, index, line.len(), TokenKind::Preprocessor);
            break;
        }
        at_line_start = false;

        if ch == 'L' || ch == 'u' || ch == 'U' {
            if matches!(next, Some('"') | Some('\'')) {
                let quote_at = index + ch.len_utf8();
                let quote = line[quote_at..].chars().next().unwrap();
                let (end, closed) = quoted_literal(line, quote_at, quote, true);
                push_spans(&mut spans, index, end, TokenKind::String);
                index = end;
                if !closed {
                    break;
                }
                continue;
            }
        }

        if ch == '"' || ch == '\'' {
            let (end, _closed) = quoted_literal(line, index, ch, true);
            push_spans(&mut spans, index, end, TokenKind::String);
            index = end;
            continue;
        }

        if ch.is_ascii_digit()
            || (ch == '.' && next.map(|next| next.is_ascii_digit()).unwrap_or(false))
        {
            let start = index;
            index = scan_while(line, index, |ch| {
                ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '\'')
            });
            push_spans(&mut spans, start, index, TokenKind::Number);
            continue;
        }

        if ch == '@' && next.map(ident_start).unwrap_or(false) {
            let start = index;
            index += 1;
            index = scan_while(line, index, ident_continue);
            push_spans(&mut spans, start, index, TokenKind::Attribute);
            continue;
        }

        if ident_start(ch) {
            let start = index;
            index = scan_while(line, index, ident_continue);
            let word = &line[start..index];
            let kind = if KEYWORDS.contains(&word) {
                TokenKind::Keyword
            } else if TYPES.contains(&word) || CONSTANTS.contains(&word) {
                if CONSTANTS.contains(&word) {
                    TokenKind::Constant
                } else {
                    TokenKind::Type
                }
            } else if word.chars().next().map(char::is_uppercase).unwrap_or(false) {
                TokenKind::Type
            } else {
                let following = line[index..].trim_start();
                if following.starts_with('(') && !KEYWORDS.contains(&word) {
                    TokenKind::Function
                } else {
                    continue;
                }
            };
            push_spans(&mut spans, start, index, kind);
            continue;
        }

        index += ch.len_utf8();
    }

    spans
}

fn swift(line: &str, state: &mut LexState) -> Vec<(Range<usize>, TokenKind)> {
    const KEYWORDS: &[&str] = &[
        "associatedtype",
        "class",
        "deinit",
        "enum",
        "extension",
        "fileprivate",
        "func",
        "import",
        "init",
        "inout",
        "internal",
        "let",
        "open",
        "operator",
        "private",
        "precedencegroup",
        "protocol",
        "public",
        "rethrows",
        "static",
        "struct",
        "subscript",
        "typealias",
        "var",
        "break",
        "case",
        "catch",
        "continue",
        "default",
        "defer",
        "do",
        "else",
        "fallthrough",
        "for",
        "guard",
        "if",
        "in",
        "repeat",
        "return",
        "throw",
        "switch",
        "where",
        "while",
        "as",
        "any",
        "await",
        "false",
        "is",
        "nil",
        "self",
        "Self",
        "super",
        "throws",
        "true",
        "try",
        "async",
        "actor",
        "some",
        "mutating",
        "nonmutating",
        "convenience",
        "dynamic",
        "final",
        "indirect",
        "lazy",
        "optional",
        "override",
        "required",
        "unowned",
        "weak",
        "willSet",
        "didSet",
        "get",
        "set",
        "consume",
        "borrowing",
        "isolated",
        "nonisolated",
    ];
    const TYPES: &[&str] = &[
        "Int",
        "Int8",
        "Int16",
        "Int32",
        "Int64",
        "UInt",
        "UInt8",
        "UInt16",
        "UInt32",
        "UInt64",
        "Float",
        "Double",
        "Bool",
        "String",
        "Character",
        "Array",
        "Dictionary",
        "Set",
        "Optional",
        "Any",
        "AnyObject",
        "Void",
        "Never",
        "Result",
        "Error",
        "Codable",
    ];

    let mut spans = Vec::new();
    let mut index = 0;

    if state.block_comment_depth > 0 {
        index = consume_block_comment(line, 0, state, &mut spans, 0);
    }

    if state.multiline_string {
        if let Some(end) = line.find("\"\"\"") {
            push_spans(&mut spans, 0, end + 3, TokenKind::String);
            state.multiline_string = false;
            index = end + 3;
        } else {
            push_spans(&mut spans, 0, line.len(), TokenKind::String);
            return spans;
        }
    }

    while index < line.len() {
        let ch = line[index..].chars().next().unwrap();
        let next = line[index + ch.len_utf8()..].chars().next();

        if ch.is_whitespace() {
            index += ch.len_utf8();
            continue;
        }

        if line[index..].starts_with("//") {
            push_spans(&mut spans, index, line.len(), TokenKind::Comment);
            break;
        }

        if line[index..].starts_with("/*") {
            let start = index;
            index += 2;
            state.block_comment_depth = 1;
            index = consume_block_comment(line, index, state, &mut spans, start);
            continue;
        }

        if line[index..].starts_with("\"\"\"") {
            let start = index;
            index += 3;
            if let Some(end) = line[index..].find("\"\"\"") {
                index += end + 3;
                push_spans(&mut spans, start, index, TokenKind::String);
            } else {
                push_spans(&mut spans, start, line.len(), TokenKind::String);
                state.multiline_string = true;
                break;
            }
            continue;
        }

        if ch == '"' {
            let (end, _closed) = quoted_literal(line, index, '"', true);
            push_spans(&mut spans, index, end, TokenKind::String);
            index = end;
            continue;
        }

        if ch == '@' && next.map(ident_start).unwrap_or(false) {
            let start = index;
            index += 1;
            index = scan_while(line, index, ident_continue);
            push_spans(&mut spans, start, index, TokenKind::Attribute);
            continue;
        }

        if ch == '#' && next.map(ident_start).unwrap_or(false) {
            let start = index;
            index += 1;
            index = scan_while(line, index, ident_continue);
            push_spans(&mut spans, start, index, TokenKind::Attribute);
            continue;
        }

        if ch.is_ascii_digit() {
            let start = index;
            index = scan_while(line, index, |ch| {
                ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_')
            });
            push_spans(&mut spans, start, index, TokenKind::Number);
            continue;
        }

        if ident_start(ch) {
            let start = index;
            index = scan_while(line, index, ident_continue);
            let word = &line[start..index];
            if KEYWORDS.contains(&word) {
                push_spans(&mut spans, start, index, TokenKind::Keyword);
            } else if TYPES.contains(&word)
                || word.chars().next().map(char::is_uppercase).unwrap_or(false)
            {
                push_spans(&mut spans, start, index, TokenKind::Type);
            }
            continue;
        }

        index += ch.len_utf8();
    }

    spans
}

fn rust(line: &str, state: &mut LexState) -> Vec<(Range<usize>, TokenKind)> {
    const KEYWORDS: &[&str] = &[
        "as",
        "async",
        "await",
        "break",
        "const",
        "continue",
        "crate",
        "dyn",
        "else",
        "enum",
        "extern",
        "false",
        "fn",
        "for",
        "if",
        "impl",
        "in",
        "let",
        "loop",
        "match",
        "mod",
        "move",
        "mut",
        "pub",
        "ref",
        "return",
        "self",
        "Self",
        "static",
        "struct",
        "super",
        "trait",
        "true",
        "type",
        "unsafe",
        "use",
        "where",
        "while",
        "union",
        "macro_rules",
        "yield",
        "try",
        "box",
    ];
    const TYPES: &[&str] = &[
        "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32",
        "u64", "u128", "usize", "f32", "f64", "String", "Vec", "Option", "Result", "Box", "Rc",
        "Arc", "Cow", "HashMap", "HashSet", "BTreeMap", "Path", "PathBuf",
    ];

    let mut spans = Vec::new();
    let mut index = 0;

    if state.block_comment_depth > 0 {
        index = consume_block_comment(line, 0, state, &mut spans, 0);
    }

    while index < line.len() {
        let ch = line[index..].chars().next().unwrap();
        let next = line[index + ch.len_utf8()..].chars().next();

        if ch.is_whitespace() {
            index += ch.len_utf8();
            continue;
        }

        if line[index..].starts_with("//") {
            push_spans(&mut spans, index, line.len(), TokenKind::Comment);
            break;
        }

        if line[index..].starts_with("/*") {
            let start = index;
            index += 2;
            state.block_comment_depth = 1;
            index = consume_block_comment(line, index, state, &mut spans, start);
            continue;
        }

        // Attributes: #[derive(Debug)] or #![allow(dead_code)]
        if ch == '#' && matches!(next, Some('[') | Some('!')) {
            let mut directive = index + 1;
            if line[directive..].starts_with('!') {
                directive += 1;
            }
            // Color just the `#[...]` marker plus its first path segment; the
            // remainder of the attribute is highlighted as code.
            let start = index;
            index = scan_while(line, directive + 1, |ch| {
                ident_continue(ch) || matches!(ch, ':' | '[' | '(' | ')' | ']')
            });
            push_spans(&mut spans, start, index, TokenKind::Attribute);
            continue;
        }

        // Raw and byte string prefixes: r"...", r#"..."#, b"..."
        let mut string_prefix = 0;
        if matches!(ch, 'r' | 'b') {
            if next == Some('"') {
                string_prefix = 1;
            } else if ch == 'r' && next == Some('#') {
                let mut hashes = 1;
                let mut probe = index + 2;
                while line[probe..].starts_with('#') {
                    hashes += 1;
                    probe += 1;
                }
                if line[probe..].starts_with('"') {
                    let start = index;
                    let closing = format!("\"{}", "#".repeat(hashes));
                    if let Some(end) = line[probe + 1..].find(&closing) {
                        let end = probe + 1 + end + closing.len();
                        push_spans(&mut spans, start, end, TokenKind::String);
                        index = end;
                        continue;
                    }
                    push_spans(&mut spans, start, line.len(), TokenKind::String);
                    break;
                }
            }
        }

        if ch == '"' || string_prefix > 0 {
            let (end, _closed) = quoted_literal(line, index + string_prefix, '"', true);
            push_spans(&mut spans, index, end, TokenKind::String);
            index = end;
            continue;
        }

        if ch == '\'' {
            // A lifetime (`'a`) versus a character literal (`'a'`).
            let after = line[index + 1..].chars().next();
            let closing = line[index + 1..]
                .find('\'')
                .map(|offset| index + 1 + offset);
            if let (Some(after_char), Some(close)) = (after, closing) {
                if close == index + 2 && line[close..].starts_with('\'') {
                    push_spans(&mut spans, index, close + 1, TokenKind::String);
                    index = close + 1;
                    continue;
                }
                if ident_start(after_char) {
                    let end = scan_while(line, index + 1, ident_continue);
                    push_spans(&mut spans, index, end, TokenKind::Lifetime);
                    index = end;
                    continue;
                }
            }
            index += 1;
            continue;
        }

        if ch.is_ascii_digit() {
            let start = index;
            index = scan_while(line, index, |ch| {
                ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_')
            });
            push_spans(&mut spans, start, index, TokenKind::Number);
            continue;
        }

        if ident_start(ch) {
            let start = index;
            index = scan_while(line, index, ident_continue);
            let word = &line[start..index];
            if KEYWORDS.contains(&word) {
                let kind = if matches!(word, "true" | "false" | "self" | "Self") {
                    TokenKind::Constant
                } else {
                    TokenKind::Keyword
                };
                push_spans(&mut spans, start, index, kind);
            } else if TYPES.contains(&word)
                || word.chars().next().map(char::is_uppercase).unwrap_or(false)
            {
                push_spans(&mut spans, start, index, TokenKind::Type);
            } else if line[index..].starts_with('!') {
                push_spans(&mut spans, start, index + 1, TokenKind::Function);
                index += 1;
            }
            continue;
        }

        index += ch.len_utf8();
    }

    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(language: Language, line: &str) -> Vec<TokenKind> {
        let mut state = LexState::default();
        highlight_line(language, line, &mut state)
            .into_iter()
            .map(|(_, kind)| kind)
            .collect()
    }

    fn has(language: Language, line: &str, kind: TokenKind) -> bool {
        kinds(language, line).contains(&kind)
    }

    #[test]
    fn c_family_highlights() {
        assert!(has(
            Language::Cpp,
            "int main() { return 0; }",
            TokenKind::Type
        ));
        assert!(has(
            Language::Cpp,
            "class Engine final {",
            TokenKind::Keyword
        ));
        assert!(has(
            Language::C,
            "#include <stdio.h>",
            TokenKind::Preprocessor
        ));
        assert!(has(
            Language::C,
            "const char *name = \"lxcode\";",
            TokenKind::String
        ));
        assert!(has(Language::Cpp, "// a comment", TokenKind::Comment));
        assert!(has(Language::Cpp, "auto n = 42;", TokenKind::Number));
    }

    #[test]
    fn swift_highlights() {
        assert!(has(
            Language::Swift,
            "import Foundation",
            TokenKind::Keyword
        ));
        assert!(has(
            Language::Swift,
            "let title: String = \"Hello\"",
            TokenKind::Type
        ));
        assert!(has(
            Language::Swift,
            "@available(macOS 14, *)",
            TokenKind::Attribute
        ));
        assert!(has(
            Language::Swift,
            "// MARK: - Lifecycle",
            TokenKind::Comment
        ));
        assert!(has(
            Language::Swift,
            "struct ContentView: View {",
            TokenKind::Keyword
        ));
    }

    #[test]
    fn rust_highlights() {
        assert!(has(Language::Rust, "pub fn main() {", TokenKind::Keyword));
        assert!(has(
            Language::Rust,
            "let count: usize = 3;",
            TokenKind::Type
        ));
        assert!(has(
            Language::Rust,
            "println!(\"hi\");",
            TokenKind::Function
        ));
        assert!(has(
            Language::Rust,
            "#[derive(Debug)]",
            TokenKind::Attribute
        ));
        assert!(has(
            Language::Rust,
            "let name = r#\"raw\"#;",
            TokenKind::String
        ));
        assert!(has(
            Language::Rust,
            "fn borrow<'a>(value: &'a str)",
            TokenKind::Lifetime
        ));
    }

    #[test]
    fn block_comments_carry_across_lines() {
        let mut state = LexState::default();
        let first = highlight_line(Language::Cpp, "/* start", &mut state);
        assert_eq!(
            first.iter().map(|(_, kind)| *kind).collect::<Vec<_>>(),
            [TokenKind::Comment]
        );
        assert_eq!(state.block_comment_depth, 1);
        let second = highlight_line(Language::Cpp, "   still comment", &mut state);
        assert!(second.iter().all(|(_, kind)| *kind == TokenKind::Comment));
        let third = highlight_line(Language::Cpp, "end */ int value;", &mut state);
        assert_eq!(third[0].1, TokenKind::Comment);
        assert!(third.iter().any(|(_, kind)| *kind == TokenKind::Type));
        assert_eq!(state.block_comment_depth, 0);
    }

    #[test]
    fn spans_are_within_bounds() {
        let line = "let value = \"hello \\\"world\\\"\" // trailing";
        let mut state = LexState::default();
        for (range, _) in highlight_line(Language::Swift, line, &mut state) {
            assert!(range.start < range.end && range.end <= line.len());
            assert!(line.is_char_boundary(range.start) && line.is_char_boundary(range.end));
        }
    }
}
