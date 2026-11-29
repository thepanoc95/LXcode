//! Source-language detection shared by the navigator, editor, and build system.

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Swift,
    C,
    Cpp,
    ObjectiveC,
    ObjectiveCpp,
    CHeader,
    CppHeader,
    Rust,
    Metal,
    Assembly,
    PlainText,
    Other,
}

impl Language {
    pub fn from_extension(extension: &str) -> Self {
        match extension.to_ascii_lowercase().as_str() {
            "swift" => Self::Swift,
            "c" => Self::C,
            "cc" | "cpp" | "cxx" | "c++" => Self::Cpp,
            "m" => Self::ObjectiveC,
            "mm" => Self::ObjectiveCpp,
            "h" => Self::CHeader,
            "hh" | "hpp" | "hxx" | "h++" | "ipp" => Self::CppHeader,
            "rs" => Self::Rust,
            "metal" => Self::Metal,
            "s" | "asm" => Self::Assembly,
            "md" | "txt" | "json" | "plist" | "xcconfig" | "pbxproj" | "yml" | "yaml" | "toml"
            | "sh" | "xml" | "entitlements" => Self::PlainText,
            _ => Self::Other,
        }
    }

    pub fn from_path(path: &Path) -> Self {
        path.extension()
            .and_then(|extension| extension.to_str())
            .map(Self::from_extension)
            .unwrap_or(Self::Other)
    }

    /// Maps an Xcode `lastKnownFileType` / `explicitFileType` to a language.
    pub fn from_xcode_file_type(file_type: &str) -> Option<Self> {
        Some(match file_type {
            "sourcecode.swift" => Self::Swift,
            "sourcecode.c.c" => Self::C,
            "sourcecode.cpp.cpp" => Self::Cpp,
            "sourcecode.c.h" => Self::CHeader,
            "sourcecode.cpp.h" => Self::CppHeader,
            "sourcecode.c.objc" => Self::ObjectiveC,
            "sourcecode.cpp.objcpp" => Self::ObjectiveCpp,
            "sourcecode.metal" => Self::Metal,
            "sourcecode.asm" => Self::Assembly,
            "text" => Self::PlainText,
            _ => return None,
        })
    }

    /// The language name shown in the inspector and status bar.
    pub fn name(self) -> &'static str {
        match self {
            Self::Swift => "Swift",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::ObjectiveC => "Objective-C",
            Self::ObjectiveCpp => "Objective-C++",
            Self::CHeader => "C Header",
            Self::CppHeader => "C++ Header",
            Self::Rust => "Rust",
            Self::Metal => "Metal",
            Self::Assembly => "Assembly",
            Self::PlainText => "Plain Text",
            Self::Other => "Other",
        }
    }

    /// Xcode's file inspector label.
    pub fn kind_description(self) -> &'static str {
        match self {
            Self::Swift => "Swift Source",
            Self::C => "C Source",
            Self::Cpp => "C++ Source",
            Self::ObjectiveC => "Objective-C Source",
            Self::ObjectiveCpp => "Objective-C++ Source",
            Self::CHeader => "C Header",
            Self::CppHeader => "C++ Header",
            Self::Rust => "Rust Source",
            Self::Metal => "Metal Source",
            Self::Assembly => "Assembly Source",
            Self::PlainText => "Text",
            Self::Other => "File",
        }
    }

    /// Short badge drawn next to files in the navigator.
    pub fn badge(self) -> &'static str {
        match self {
            Self::Swift => "S",
            Self::C => "C",
            Self::Cpp => "C+",
            Self::ObjectiveC => "O",
            Self::ObjectiveCpp => "O+",
            Self::CHeader => "H",
            Self::CppHeader => "H+",
            Self::Rust => "R",
            Self::Metal => "M",
            Self::Assembly => "A",
            Self::PlainText => "T",
            Self::Other => "",
        }
    }

    /// Xcode-style accent used for the navigator badge.
    pub fn color_hex(self) -> u32 {
        match self {
            Self::Swift => 0xF05138,
            Self::C => 0x5B9BD5,
            Self::Cpp => 0x2F74C0,
            Self::ObjectiveC => 0x3B8ED0,
            Self::ObjectiveCpp => 0x2F74C0,
            Self::CHeader => 0x7C9CBF,
            Self::CppHeader => 0x5B8FC9,
            Self::Rust => 0xD97757,
            Self::Metal => 0xA37BDD,
            Self::Assembly => 0x9AA0A6,
            Self::PlainText => 0x8E8E93,
            Self::Other => 0x6E6E73,
        }
    }

    /// Whether LXcode can syntax-check this language with a local compiler.
    pub fn is_compilable(self) -> bool {
        matches!(
            self,
            Self::Swift
                | Self::C
                | Self::Cpp
                | Self::ObjectiveC
                | Self::ObjectiveCpp
                | Self::CHeader
                | Self::CppHeader
                | Self::Rust
        )
    }

    /// Whether the file is a first-class language supported by the editor.
    pub fn is_supported_source(self) -> bool {
        matches!(
            self,
            Self::Swift | Self::C | Self::Cpp | Self::ObjectiveC | Self::ObjectiveCpp | Self::Rust
        )
    }

    pub fn is_header(self) -> bool {
        matches!(self, Self::CHeader | Self::CppHeader)
    }

    pub fn all_supported() -> [Self; 4] {
        [Self::Swift, Self::C, Self::Cpp, Self::Rust]
    }
}

/// Human-readable byte size, as shown in Xcode's file inspector.
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["bytes", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} bytes")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn detects_all_supported_languages() {
        let cases = [
            ("App.swift", Language::Swift),
            ("main.c", Language::C),
            ("engine.cpp", Language::Cpp),
            ("engine.cc", Language::Cpp),
            ("include/engine.hpp", Language::CppHeader),
            ("include/engine.h", Language::CHeader),
            ("bridge.mm", Language::ObjectiveCpp),
            ("lib.rs", Language::Rust),
            ("shader.metal", Language::Metal),
        ];
        for (path, expected) in cases {
            assert_eq!(
                Language::from_path(&PathBuf::from(path)),
                expected,
                "{path}"
            );
        }
    }

    #[test]
    fn xcode_file_types_map_to_languages() {
        assert_eq!(
            Language::from_xcode_file_type("sourcecode.swift"),
            Some(Language::Swift)
        );
        assert_eq!(
            Language::from_xcode_file_type("sourcecode.cpp.cpp"),
            Some(Language::Cpp)
        );
        assert_eq!(Language::from_xcode_file_type("image.png"), None);
    }

    #[test]
    fn formats_sizes() {
        assert_eq!(format_size(512), "512 bytes");
        assert_eq!(format_size(2048), "2.0 KB");
    }
}
