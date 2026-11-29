//! Editor tabs and the bridge between LXcode tokenizers and iced's text editor.

use std::ops::Range;
use std::path::PathBuf;

use iced::advanced::text::highlighter::{Format, Highlighter};
use iced::widget::text_editor;
use iced::{Font, Theme};
use lxcode_core::build;
use lxcode_core::highlight::{self, LexState, TokenKind};
use lxcode_core::language::Language;

use crate::theme;

pub struct OpenFile {
    pub path: PathBuf,
    pub content: text_editor::Content,
    pub language: Language,
    pub saved_text: String,
    pub dirty: bool,
    pub size: u64,
}

impl OpenFile {
    pub fn load(path: PathBuf) -> Result<Self, String> {
        let text = build::read_source(&path)?;
        let metadata =
            std::fs::metadata(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let language = Language::from_path(&path);
        Ok(Self {
            content: text_editor::Content::with_text(&text),
            language,
            saved_text: text,
            dirty: false,
            size: metadata.len(),
            path,
        })
    }

    pub fn name(&self) -> String {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Untitled")
            .to_owned()
    }

    pub fn save(&mut self) -> Result<(), String> {
        let text = self.content.text();
        std::fs::write(&self.path, text.as_bytes())
            .map_err(|error| format!("could not save {}: {error}", self.path.display()))?;
        self.saved_text = text;
        self.dirty = false;
        self.size = self.saved_text.len() as u64;
        Ok(())
    }
}

/// Stateful highlighter used by `text_editor::TextEditor::highlight_with`.
pub struct LxHighlighter {
    language: Language,
    state: LexState,
    line: usize,
}

impl Highlighter for LxHighlighter {
    type Settings = Language;
    type Highlight = TokenKind;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, TokenKind)>;

    fn new(settings: &Self::Settings) -> Self {
        Self {
            language: *settings,
            state: LexState::default(),
            line: 0,
        }
    }

    fn update(&mut self, new_settings: &Self::Settings) {
        if self.language != *new_settings {
            self.language = *new_settings;
            self.state = LexState::default();
            self.line = 0;
        }
    }

    fn change_line(&mut self, line: usize) {
        if line != self.line {
            // The editor jumped; block-comment state cannot be reconstructed
            // without rereading the document, so restart from a clean slate.
            self.state = LexState::default();
            self.line = line;
        }
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        let spans = highlight::highlight_line(self.language, line, &mut self.state);
        self.line += 1;
        spans.into_iter()
    }

    fn current_line(&self) -> usize {
        self.line
    }
}

pub fn format(kind: &TokenKind, _theme: &Theme) -> Format<Font> {
    Format {
        color: Some(theme::syntax_color(*kind)),
        font: Some(theme::mono()),
    }
}
