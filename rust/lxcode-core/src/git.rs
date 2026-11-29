//! Read-only Git working-copy information shown in the source editor chrome.

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitChange {
    pub path: PathBuf,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitStatus {
    pub branch: String,
    pub upstream: Option<String>,
    pub ahead: usize,
    pub behind: usize,
    pub changes: Vec<GitChange>,
}

/// Queries Git for the branch and working-copy status. Returns `None` when the
/// directory is not a repository or Git is not installed.
pub fn status(root: &Path) -> Option<GitStatus> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["status", "--porcelain=v1", "-b"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Some(parse_status(root, &text))
}

pub fn parse_status(root: &Path, text: &str) -> GitStatus {
    let mut status = GitStatus {
        branch: "detached".to_owned(),
        upstream: None,
        ahead: 0,
        behind: 0,
        changes: Vec::new(),
    };

    for line in text.lines() {
        if let Some(header) = line.strip_prefix("## ") {
            parse_head(header, &mut status);
            continue;
        }
        if line.len() < 3 {
            continue;
        }
        let code = line[..2].trim().to_owned();
        let mut path = line[3..].to_owned();
        if let Some((_, new_path)) = path.rsplit_once(" -> ") {
            path = new_path.to_owned();
        }
        let path = path.trim_matches('"');
        status.changes.push(GitChange {
            path: root.join(path),
            code,
        });
    }

    status
}

fn parse_head(header: &str, status: &mut GitStatus) {
    let (branch_part, rest) = match header.split_once(" [") {
        Some((branch, rest)) => (branch, Some(rest.trim_end_matches(']'))),
        None => (header, None),
    };
    let branch = branch_part.split("...").next().unwrap_or(branch_part);
    if !branch.is_empty() {
        status.branch = branch.to_owned();
    }
    if let Some(upstream) = branch_part.split_once("...").map(|(_, upstream)| upstream) {
        if !upstream.is_empty() {
            status.upstream = Some(upstream.to_owned());
        }
    }
    if let Some(rest) = rest {
        for part in rest.split(',') {
            let part = part.trim();
            if let Some(value) = part.strip_prefix("ahead ") {
                status.ahead = value.parse().unwrap_or(0);
            } else if let Some(value) = part.strip_prefix("behind ") {
                status.behind = value.parse().unwrap_or(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_porcelain_output() {
        let text = "## main...origin/main [ahead 2, behind 1]\n M Sources/App.swift\n?? Notes.md\nA  main.cpp\n";
        let status = parse_status(Path::new("/repo"), text);
        assert_eq!(status.branch, "main");
        assert_eq!(status.upstream.as_deref(), Some("origin/main"));
        assert_eq!(status.ahead, 2);
        assert_eq!(status.behind, 1);
        assert_eq!(status.changes.len(), 3);
        assert!(status.changes[0].path.ends_with("Sources/App.swift"));
        assert_eq!(status.changes[1].code, "??");
    }

    #[test]
    fn parses_initial_branch() {
        let status = parse_status(Path::new("/repo"), "## No commits yet on main\n");
        assert_eq!(status.branch, "No commits yet on main");
    }
}
