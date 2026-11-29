//! Discovery of local compilers used for syntax checks and language support.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::language::Language;

#[derive(Debug, Clone)]
pub struct Tool {
    pub name: &'static str,
    pub path: Option<PathBuf>,
    pub version: Option<String>,
}

impl Tool {
    fn detect(name: &'static str, binary: &str) -> Self {
        let path = find_in_path(binary);
        let version = path.as_ref().and_then(|path| version_of(path));
        Self {
            name,
            path,
            version,
        }
    }

    pub fn available(&self) -> bool {
        self.path.is_some()
    }

    pub fn summary(&self) -> String {
        match (&self.path, &self.version) {
            (Some(_), Some(version)) => version.clone(),
            (Some(path), None) => path.display().to_string(),
            (None, _) => "Not installed".to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Toolchains {
    pub clang: Tool,
    pub clangxx: Tool,
    pub swiftc: Tool,
    pub rustc: Tool,
    pub cargo: Tool,
}

impl Toolchains {
    pub fn detect() -> Self {
        Self {
            clang: Tool::detect("Clang", "clang"),
            clangxx: Tool::detect("Clang++", "clang++"),
            swiftc: Tool::detect("Swift", "swiftc"),
            rustc: Tool::detect("rustc", "rustc"),
            cargo: Tool::detect("Cargo", "cargo"),
        }
    }

    pub fn all(&self) -> [&Tool; 5] {
        [
            &self.clang,
            &self.clangxx,
            &self.swiftc,
            &self.rustc,
            &self.cargo,
        ]
    }

    pub fn available_count(&self) -> usize {
        self.all().iter().filter(|tool| tool.available()).count()
    }

    /// Returns the toolchain row relevant to a language.
    pub fn for_language(&self, language: Language) -> Option<&Tool> {
        match language {
            Language::Swift => Some(&self.swiftc),
            Language::C | Language::CHeader | Language::ObjectiveC => Some(&self.clang),
            Language::Cpp | Language::CppHeader | Language::ObjectiveCpp => Some(&self.clangxx),
            Language::Rust => Some(&self.rustc),
            _ => None,
        }
    }

    /// Builds the syntax-check invocation for a file.
    pub fn check_invocation(&self, file: &Path, language: Language) -> Result<Invocation, String> {
        let file_arg = file.display().to_string();
        let (program, arguments, cwd) = match language {
            Language::Swift => {
                let tool = require(&self.swiftc, "swiftc (install the Swift toolchain)")?;
                (
                    tool,
                    vec![
                        "-typecheck".to_owned(),
                        "-color-diagnostics".to_owned(),
                        file_arg,
                    ],
                    None,
                )
            }
            Language::C | Language::CHeader | Language::ObjectiveC => {
                let tool = require(&self.clang, "clang (install LLVM)")?;
                let mut arguments =
                    vec!["-fsyntax-only".to_owned(), "-fcolor-diagnostics".to_owned()];
                match language {
                    Language::CHeader => arguments.extend(["-x".into(), "c-header".into()]),
                    Language::ObjectiveC => arguments.push("-fobjc-arc".to_owned()),
                    _ => {}
                }
                arguments.push(file_arg);
                (tool, arguments, None)
            }
            Language::Cpp | Language::CppHeader | Language::ObjectiveCpp => {
                let tool = require(&self.clangxx, "clang++ (install LLVM)")?;
                let mut arguments = vec![
                    "-std=c++20".to_owned(),
                    "-fsyntax-only".to_owned(),
                    "-fcolor-diagnostics".to_owned(),
                ];
                match language {
                    Language::CppHeader => arguments.extend(["-x".into(), "c++-header".into()]),
                    Language::ObjectiveCpp => arguments.push("-fobjc-arc".to_owned()),
                    _ => {}
                }
                arguments.push(file_arg);
                (tool, arguments, None)
            }
            Language::Rust => {
                if let Some(crate_root) = find_cargo_manifest(file) {
                    let tool = require(&self.cargo, "cargo (install the Rust toolchain)")?;
                    (
                        tool,
                        vec!["check".to_owned(), "--quiet".to_owned()],
                        Some(crate_root),
                    )
                } else {
                    let tool = require(&self.rustc, "rustc (install the Rust toolchain)")?;
                    (
                        tool,
                        vec![
                            "--edition".to_owned(),
                            "2021".to_owned(),
                            "--emit".to_owned(),
                            "metadata".to_owned(),
                            "-o".to_owned(),
                            "/dev/null".to_owned(),
                            "--error-format".to_owned(),
                            "human".to_owned(),
                            "--color".to_owned(),
                            "always".to_owned(),
                            file_arg,
                        ],
                        None,
                    )
                }
            }
            _ => {
                return Err(format!(
                    "{} files are not compiled by LXcode",
                    language.name()
                ))
            }
        };

        Ok(Invocation {
            program: program.display().to_string(),
            arguments,
            cwd,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Invocation {
    pub program: String,
    pub arguments: Vec<String>,
    pub cwd: Option<PathBuf>,
}

impl Invocation {
    pub fn command_line(&self) -> String {
        let mut line = shell_quote(&self.program);
        for argument in &self.arguments {
            line.push(' ');
            line.push_str(&shell_quote(argument));
        }
        line
    }
}

fn require<'a>(tool: &'a Tool, hint: &str) -> Result<&'a PathBuf, String> {
    tool.path
        .as_ref()
        .ok_or_else(|| format!("{} is not available — {hint}", tool.name))
}

fn shell_quote(value: &str) -> String {
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '/' | '.' | '-' | '_' | '=' | ':'))
    {
        value.to_owned()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}

fn find_in_path(binary: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    for directory in env::split_paths(&paths) {
        let candidate = directory.join(binary);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn version_of(path: &Path) -> Option<String> {
    let output = Command::new(path).arg("--version").output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let first_line = text.lines().next().unwrap_or("").trim();
    if first_line.is_empty() {
        None
    } else {
        Some(first_line.to_owned())
    }
}

/// Walks up from a Rust file to the nearest directory with a `Cargo.toml`.
pub fn find_cargo_manifest(file: &Path) -> Option<PathBuf> {
    let mut directory = file.parent()?;
    for _ in 0..12 {
        if directory.join("Cargo.toml").is_file() {
            return Some(directory.to_path_buf());
        }
        directory = directory.parent()?;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_cargo_manifest_for_workspace_file() {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/language.rs");
        let root = find_cargo_manifest(&manifest).expect("cargo manifest");
        assert!(root.join("Cargo.toml").is_file());
    }

    #[test]
    fn builds_check_commands_for_each_language() {
        let tools = Toolchains::detect();
        let file = Path::new("/tmp/main.cpp");
        if tools.clangxx.available() {
            let invocation = tools.check_invocation(file, Language::Cpp).unwrap();
            assert!(invocation
                .arguments
                .iter()
                .any(|argument| argument == "-std=c++20"));
            assert!(invocation.command_line().contains("main.cpp"));
        }
        assert!(tools.check_invocation(file, Language::PlainText).is_err());
    }

    #[test]
    fn shell_quotes_paths_with_spaces() {
        assert_eq!(shell_quote("/tmp/My App.swift"), "'/tmp/My App.swift'");
        assert_eq!(shell_quote("/tmp/main.c"), "/tmp/main.c");
    }
}
