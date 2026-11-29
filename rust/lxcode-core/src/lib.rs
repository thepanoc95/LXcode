//! Core library for the Rust edition of LXcode.
//!
//! It is UI-independent: the iced desktop front end and any future command-line
//! front end share the same Xcode project model, language services, compiler
//! checks, and Git integration.

pub mod build;
pub mod git;
pub mod highlight;
pub mod language;
pub mod pbxproj;
pub mod project;
pub mod toolchain;

pub use language::Language;
pub use project::{Project, ProjectKind, Target, TargetKind};

/// Version string shared by the GUI and CLI.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
