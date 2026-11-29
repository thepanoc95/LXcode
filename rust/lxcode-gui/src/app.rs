//! Application state and message handling.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use iced::widget::text_editor;
use iced::{keyboard, Element, Subscription, Task};
use lxcode_core::build::{self, CheckOutcome, ConsoleLine, Severity};
use lxcode_core::git::{self, GitStatus};
use lxcode_core::language::Language;
use lxcode_core::project::{Node, Project, ProjectKind};
use lxcode_core::toolchain::Toolchains;
use lxcode_core::VERSION;

use crate::editor::OpenFile;
use crate::ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Project,
    Find,
    Issues,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleTab {
    Build,
    Problems,
    Debug,
}

#[derive(Debug, Clone)]
pub enum Message {
    ToggleNavigator,
    ToggleInspector,
    ToggleConsole,
    SelectNavTab(NavTab),
    SelectConsoleTab(ConsoleTab),
    ToggleGroup(String),
    SelectFile(PathBuf),
    ChangeFilter(Option<Language>),
    SearchChanged(String),
    SelectTab(usize),
    CloseTab(usize),
    EditorAction(text_editor::Action),
    Save,
    Check,
    CheckFinished(CheckOutcome),
    ClearConsole,
    OpenDialog,
    CloseDialog,
    DialogPathChanged(String),
    DialogSubmit,
    Keyboard(keyboard::Event),
}

pub fn theme(_app: &App) -> iced::Theme {
    iced::Theme::Dark
}

pub struct App {
    pub project: Option<Project>,
    pub project_path: Option<PathBuf>,
    pub project_error: Option<String>,
    pub expanded: HashSet<String>,
    pub tabs: Vec<OpenFile>,
    pub active: usize,
    pub active_path: Option<PathBuf>,
    pub console: Vec<ConsoleLine>,
    pub console_tab: ConsoleTab,
    pub outcome: Option<CheckOutcome>,
    pub checking: bool,
    pub toolchains: Toolchains,
    pub git: Option<GitStatus>,
    pub filter: Option<Language>,
    pub search: String,
    pub nav_tab: NavTab,
    pub show_navigator: bool,
    pub show_inspector: bool,
    pub show_console: bool,
    pub open_dialog: bool,
    pub dialog_path: String,
    pub dialog_error: Option<String>,
    pub status: String,
}

impl App {
    pub fn bootstrap() -> Self {
        let path = std::env::args()
            .nth(1)
            .map(PathBuf::from)
            .or_else(default_project)
            .unwrap_or_else(|| PathBuf::from("."));
        Self::with_project(path, Toolchains::detect())
    }

    /// Builds the application for a project without creating a window.
    pub fn with_project(path: PathBuf, toolchains: Toolchains) -> Self {
        let mut app = Self {
            project: None,
            project_path: None,
            project_error: None,
            expanded: HashSet::new(),
            tabs: Vec::new(),
            active: 0,
            active_path: None,
            console: Vec::new(),
            console_tab: ConsoleTab::Build,
            outcome: None,
            checking: false,
            toolchains,
            git: None,
            filter: None,
            search: String::new(),
            nav_tab: NavTab::Project,
            show_navigator: true,
            show_inspector: true,
            show_console: true,
            open_dialog: false,
            dialog_path: String::new(),
            dialog_error: None,
            status: "Ready".to_owned(),
        };

        app.open_project(path);
        app.push_welcome_output();
        app
    }

    pub fn title(&self) -> String {
        match &self.project {
            Some(project) => format!("{} — LXcode", project.name),
            None => "LXcode".to_owned(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        ui::root(self)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        iced::keyboard::listen().map(Message::Keyboard)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleNavigator => {
                self.show_navigator = !self.show_navigator;
            }
            Message::ToggleInspector => {
                self.show_inspector = !self.show_inspector;
            }
            Message::ToggleConsole => {
                self.show_console = !self.show_console;
            }
            Message::SelectNavTab(tab) => {
                self.nav_tab = tab;
            }
            Message::SelectConsoleTab(tab) => {
                self.console_tab = tab;
            }
            Message::ToggleGroup(key) => {
                if !self.expanded.remove(&key) {
                    self.expanded.insert(key);
                }
            }
            Message::SelectFile(path) => {
                self.open_file(path);
            }
            Message::ChangeFilter(filter) => {
                self.filter = filter;
            }
            Message::SearchChanged(value) => {
                self.search = value;
            }
            Message::SelectTab(index) => {
                if index < self.tabs.len() {
                    self.active = index;
                    self.active_path = Some(self.tabs[index].path.clone());
                }
            }
            Message::CloseTab(index) => {
                if let Some(file) = self.tabs.get(index) {
                    if file.dirty {
                        self.status = format!(
                            "{} has unsaved changes — save it before closing",
                            file.name()
                        );
                        return Task::none();
                    }
                }
                if index < self.tabs.len() {
                    self.tabs.remove(index);
                    if self.tabs.is_empty() {
                        self.active = 0;
                    } else if index < self.active {
                        self.active -= 1;
                    } else if self.active >= self.tabs.len() {
                        self.active = self.tabs.len() - 1;
                    }
                    self.active_path = self.tabs.get(self.active).map(|file| file.path.clone());
                }
            }
            Message::EditorAction(action) => {
                if let Some(file) = self.tabs.get_mut(self.active) {
                    file.content.perform(action);
                    file.dirty = file.content.text() != file.saved_text;
                }
            }
            Message::Save => {
                self.save_active();
            }
            Message::Check => {
                return self.start_check();
            }
            Message::CheckFinished(outcome) => {
                self.checking = false;
                self.status = if outcome.success {
                    format!("Build succeeded in {} ms", outcome.duration_ms)
                } else {
                    format!(
                        "Build failed — {} error(s), {} warning(s)",
                        outcome.error_count(),
                        outcome.warning_count()
                    )
                };
                self.push_console(ConsoleLine {
                    severity: Severity::Info,
                    text: String::new(),
                });
                for line in &outcome.lines {
                    self.console.push(line.clone());
                }
                self.console_tab = if outcome.success {
                    ConsoleTab::Build
                } else {
                    ConsoleTab::Problems
                };
                self.outcome = Some(outcome);
                self.refresh_git();
            }
            Message::ClearConsole => {
                self.console.clear();
                self.outcome = None;
            }
            Message::OpenDialog => {
                self.open_dialog = true;
                self.dialog_error = None;
                self.dialog_path = self
                    .project_path
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .or_else(|| {
                        std::env::current_dir()
                            .ok()
                            .map(|path| path.display().to_string())
                    })
                    .unwrap_or_default();
            }
            Message::CloseDialog => {
                self.open_dialog = false;
                self.dialog_error = None;
            }
            Message::DialogPathChanged(value) => {
                self.dialog_path = value;
            }
            Message::DialogSubmit => {
                let path = PathBuf::from(self.dialog_path.trim());
                if path.as_os_str().is_empty() {
                    self.dialog_error = Some("Enter a project or folder path.".to_owned());
                } else if let Err(error) = Project::open(&path) {
                    self.dialog_error = Some(error.to_string());
                } else {
                    self.open_dialog = false;
                    self.open_project(path);
                }
            }
            Message::Keyboard(event) => {
                return self.handle_keyboard(event);
            }
        }
        Task::none()
    }

    fn handle_keyboard(&mut self, event: keyboard::Event) -> Task<Message> {
        let keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
            return Task::none();
        };
        if !modifiers.command() {
            return Task::none();
        }
        let keyboard::Key::Character(character) = key else {
            return Task::none();
        };
        match character.to_lowercase().as_str() {
            "s" => {
                self.save_active();
                Task::none()
            }
            "b" => self.start_check(),
            "o" => self.update(Message::OpenDialog),
            "w" => {
                let index = self.active;
                self.update(Message::CloseTab(index))
            }
            _ => Task::none(),
        }
    }

    pub fn open_project(&mut self, path: PathBuf) {
        match Project::open(&path) {
            Ok(project) => {
                self.expanded = collect_groups(&project.tree);
                self.project_error = None;
                self.tabs.clear();
                self.active = 0;
                self.active_path = None;
                self.console.clear();
                self.outcome = None;
                self.status = match project.kind {
                    ProjectKind::XcodeProject => format!(
                        "Opened {} · {} target(s)",
                        project.name,
                        project.targets.len()
                    ),
                    ProjectKind::Folder => {
                        format!(
                            "Opened folder {} · {} files",
                            project.name,
                            project.tree.file_count()
                        )
                    }
                };
                self.git = git::status(&project.root);
                self.project_path = Some(path);
                let first = starting_file(&project);
                self.project = Some(project);
                if let Some(first) = first {
                    self.open_file(first);
                }
            }
            Err(error) => {
                self.project_error = Some(error.to_string());
                self.status = error.to_string();
                self.open_dialog = true;
                self.dialog_error = Some(error.to_string());
                self.dialog_path = path.display().to_string();
            }
        }
    }

    pub fn open_file(&mut self, path: PathBuf) {
        if let Some(index) = self.tabs.iter().position(|file| file.path == path) {
            self.active = index;
            self.active_path = Some(path);
            return;
        }
        match OpenFile::load(path.clone()) {
            Ok(file) => {
                self.status = format!("Opened {}", file.name());
                self.tabs.push(file);
                self.active = self.tabs.len() - 1;
                self.active_path = Some(path);
            }
            Err(error) => {
                self.status = error;
            }
        }
    }

    fn save_active(&mut self) {
        let Some(file) = self.tabs.get_mut(self.active) else {
            self.status = "No file is open".to_owned();
            return;
        };
        let name = file.name();
        match file.save() {
            Ok(()) => {
                self.status = format!("Saved {name}");
                self.refresh_git();
            }
            Err(error) => {
                self.status = error;
            }
        }
    }

    fn start_check(&mut self) -> Task<Message> {
        if self.checking {
            return Task::none();
        }
        let Some(file) = self.tabs.get(self.active) else {
            self.status = "Open a source file to build".to_owned();
            return Task::none();
        };
        let path = file.path.clone();
        let language = file.language;
        if !language.is_compilable() {
            self.status = format!("{} is not a compilable source file", file.name());
            return Task::none();
        }
        let tool_hint = self
            .toolchains
            .for_language(language)
            .map(|tool| tool.summary())
            .unwrap_or_else(|| "no local toolchain".to_owned());
        self.checking = true;
        self.console_tab = ConsoleTab::Build;
        self.status = format!("Building {} · {tool_hint}", file.name());
        let toolchains = self.toolchains.clone();
        Task::perform(
            async move { build::check_file(&path, language, &toolchains) },
            Message::CheckFinished,
        )
    }

    fn push_welcome_output(&mut self) {
        self.console.push(ConsoleLine {
            severity: Severity::Command,
            text: format!("LXcode {VERSION} · Xcode-compatible development on Linux"),
        });
        let tools = self.toolchains.clone();
        for tool in tools.all() {
            self.console.push(ConsoleLine {
                severity: if tool.available() {
                    Severity::Success
                } else {
                    Severity::Info
                },
                text: format!(
                    "{}: {}",
                    tool.name,
                    if tool.available() {
                        tool.summary()
                    } else {
                        "not installed".to_owned()
                    }
                ),
            });
        }
        self.console.push(ConsoleLine {
            severity: Severity::Info,
            text: "Build checks the active file with its local compiler (Ctrl+B).".to_owned(),
        });
    }

    fn push_console(&mut self, line: ConsoleLine) {
        self.console.push(line);
        if self.console.len() > 2_000 {
            self.console.drain(0..500);
        }
    }

    fn refresh_git(&mut self) {
        if let Some(project) = &self.project {
            self.git = git::status(&project.root);
        }
    }

    pub fn active_file(&self) -> Option<&OpenFile> {
        self.tabs.get(self.active)
    }

    pub fn git_code(&self, path: &Path) -> Option<&str> {
        self.git.as_ref().and_then(|status| {
            status
                .changes
                .iter()
                .find(|change| change.path == path)
                .map(|change| change.code.as_str())
        })
    }

    pub fn relative_path(&self, path: &Path) -> String {
        let root = self
            .project
            .as_ref()
            .map(|project| project.root.as_path())
            .unwrap_or(Path::new("."));
        path.strip_prefix(root)
            .unwrap_or(path)
            .display()
            .to_string()
    }

    pub fn error_count(&self) -> usize {
        self.outcome
            .as_ref()
            .map(CheckOutcome::error_count)
            .unwrap_or(0)
    }

    pub fn warning_count(&self) -> usize {
        self.outcome
            .as_ref()
            .map(CheckOutcome::warning_count)
            .unwrap_or(0)
    }

    pub fn target_name(&self) -> String {
        self.project
            .as_ref()
            .and_then(|project| project.targets.first())
            .map(|target| target.name.clone())
            .unwrap_or_else(|| "No Scheme".to_owned())
    }

    pub fn target_kind(&self) -> &'static str {
        self.project
            .as_ref()
            .and_then(|project| project.targets.first())
            .map(|target| target.kind.label())
            .unwrap_or("Folder")
    }
}

fn collect_groups(root: &Node) -> HashSet<String> {
    let mut groups = HashSet::new();
    root.walk(&mut |node| {
        if node.is_group {
            groups.insert(node_key(node));
        }
    });
    groups
}

pub fn node_key(node: &Node) -> String {
    node.path
        .as_ref()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| node.name.clone())
}

fn starting_file(project: &Project) -> Option<PathBuf> {
    let files = project.supported_files();
    for preferred in [
        "App.swift",
        "main.swift",
        "main.cpp",
        "main.c",
        "main.rs",
        "lib.rs",
    ] {
        if let Some(node) = files
            .iter()
            .find(|node| node.name == preferred && !node.missing)
        {
            if let Some(path) = &node.path {
                return Some(path.clone());
            }
        }
    }
    files
        .iter()
        .find(|node| !node.missing)
        .and_then(|node| node.path.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn showcase() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples/LanguageShowcase.xcodeproj")
    }

    #[test]
    fn builds_the_view_for_the_showcase_project() {
        let app = App::with_project(showcase(), Toolchains::detect());
        assert!(app.active_file().is_some(), "a source file should open");
        assert_eq!(
            app.active_file().map(|file| file.name()),
            Some("App.swift".to_owned())
        );
        let project = app.project.as_ref().expect("project loaded");
        assert_eq!(project.language_counts().len(), 4);

        // Construct the entire widget tree without a display server. This
        // catches index and widget-composition regressions in the UI code.
        let _view = app.view();
    }
}

fn default_project() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("samples/LanguageShowcase.xcodeproj"),
        PathBuf::from("../samples/LanguageShowcase.xcodeproj"),
        PathBuf::from("TestProject.xcodeproj"),
        PathBuf::from("../TestProject.xcodeproj"),
    ];
    candidates.into_iter().find(|path| path.exists())
}
