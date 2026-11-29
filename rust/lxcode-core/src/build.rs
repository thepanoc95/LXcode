//! Runs language syntax checks and turns compiler output into console lines.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use crate::language::Language;
use crate::toolchain::Toolchains;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Command,
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct ConsoleLine {
    pub severity: Severity,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct CheckOutcome {
    pub command: String,
    pub cwd: PathBuf,
    pub success: bool,
    pub lines: Vec<ConsoleLine>,
    pub duration_ms: u128,
}

impl CheckOutcome {
    pub fn error(file: &Path, message: impl Into<String>) -> Self {
        Self {
            command: String::new(),
            cwd: file.parent().unwrap_or(Path::new(".")).to_path_buf(),
            success: false,
            lines: vec![ConsoleLine {
                severity: Severity::Error,
                text: message.into(),
            }],
            duration_ms: 0,
        }
    }

    pub fn error_count(&self) -> usize {
        self.lines
            .iter()
            .filter(|line| line.severity == Severity::Error)
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.lines
            .iter()
            .filter(|line| line.severity == Severity::Warning)
            .count()
    }
}

/// Runs the appropriate compiler in check-only mode for a single file.
pub fn check_file(file: &Path, language: Language, toolchains: &Toolchains) -> CheckOutcome {
    let invocation = match toolchains.check_invocation(file, language) {
        Ok(invocation) => invocation,
        Err(message) => return CheckOutcome::error(file, message),
    };

    let cwd = invocation
        .cwd
        .clone()
        .or_else(|| file.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    let command_line = invocation.command_line();
    let started = Instant::now();

    let mut command = Command::new(&invocation.program);
    command
        .args(&invocation.arguments)
        .current_dir(&cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("CLICOLOR", "0")
        .env("NO_COLOR", "1");

    let mut lines = vec![ConsoleLine {
        severity: Severity::Command,
        text: format!("$ {command_line}"),
    }];

    let output = command.output();
    let duration_ms = started.elapsed().as_millis();

    match output {
        Ok(output) => {
            let mut combined = String::new();
            combined.push_str(&String::from_utf8_lossy(&output.stdout));
            combined.push_str(&String::from_utf8_lossy(&output.stderr));
            let cleaned = strip_ansi(&combined);
            let mut count = 0;
            for raw in cleaned.lines() {
                let text = raw.trim_end();
                if text.trim().is_empty() {
                    continue;
                }
                count += 1;
                if count > 500 {
                    lines.push(ConsoleLine {
                        severity: Severity::Info,
                        text: "… output truncated after 500 lines".to_owned(),
                    });
                    break;
                }
                lines.push(ConsoleLine {
                    severity: classify(text),
                    text: text.to_owned(),
                });
            }
            if count == 0 {
                lines.push(ConsoleLine {
                    severity: Severity::Info,
                    text: "(no diagnostics)".to_owned(),
                });
            }
            lines.push(ConsoleLine {
                severity: if output.status.success() {
                    Severity::Success
                } else {
                    Severity::Error
                },
                text: if output.status.success() {
                    format!("Check succeeded in {} ms", duration_ms)
                } else {
                    format!(
                        "Check failed in {} ms ({})",
                        duration_ms,
                        output
                            .status
                            .code()
                            .map(|code| format!("exit {code}"))
                            .unwrap_or_else(|| "terminated".into())
                    )
                },
            });
            CheckOutcome {
                command: command_line,
                cwd,
                success: output.status.success(),
                lines,
                duration_ms,
            }
        }
        Err(error) => {
            lines.push(ConsoleLine {
                severity: Severity::Error,
                text: format!("Could not launch compiler: {error}"),
            });
            CheckOutcome {
                command: command_line,
                cwd,
                success: false,
                lines,
                duration_ms,
            }
        }
    }
}

fn classify(line: &str) -> Severity {
    let lower = line.to_ascii_lowercase();
    if lower.contains("error:") || lower.starts_with("error") {
        Severity::Error
    } else if lower.contains("warning:") || lower.starts_with("warning") {
        Severity::Warning
    } else if lower.contains("note:") || lower.starts_with("help") {
        Severity::Info
    } else {
        Severity::Info
    }
}

/// Removes ANSI SGR escape sequences so colors come from the console theme.
pub fn strip_ansi(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(next) = chars.next() {
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else if ch != '\r' {
            output.push(ch);
        }
    }
    output
}

/// Reads a text file with a size guard and NUL-byte detection.
pub fn read_source(path: &Path) -> Result<String, String> {
    let metadata = fs::metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if metadata.len() > 8 * 1024 * 1024 {
        return Err(format!(
            "{} is larger than 8 MB and is not opened in the editor",
            path.display()
        ));
    }
    let mut file = fs::File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.read_to_end(&mut bytes)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if bytes.iter().take(8_000).any(|byte| *byte == 0) {
        return Err(format!("{} appears to be a binary file", path.display()));
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_ansi_sequences() {
        let input = "\u{1b}[1;31merror:\u{1b}[0m something failed\r\n";
        assert_eq!(strip_ansi(input), "error: something failed\n");
    }

    #[test]
    fn classifies_diagnostics() {
        assert_eq!(classify("error: expected ';'"), Severity::Error);
        assert_eq!(classify("warning: unused variable"), Severity::Warning);
        assert_eq!(classify("note: declared here"), Severity::Info);
    }

    #[test]
    fn rejects_binary_files() {
        let path = std::env::temp_dir().join("lxcode-binary-test.bin");
        std::fs::write(&path, [0u8, 159, 146, 150]).unwrap();
        assert!(read_source(&path).is_err());
        let _ = std::fs::remove_file(path);
    }
}
