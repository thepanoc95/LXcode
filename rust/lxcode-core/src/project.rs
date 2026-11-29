//! Xcode project model: groups, file references, native targets, and build settings.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::language::Language;
use crate::pbxproj::{self, Dict, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectKind {
    XcodeProject,
    Folder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetKind {
    Application,
    CommandLineTool,
    Framework,
    StaticLibrary,
    DynamicLibrary,
    UnitTest,
    AppExtension,
    Bundle,
    Other,
}

impl TargetKind {
    fn from_product_type(product_type: &str) -> Self {
        match product_type {
            "com.apple.product-type.application" => Self::Application,
            "com.apple.product-type.tool" => Self::CommandLineTool,
            "com.apple.product-type.framework" => Self::Framework,
            "com.apple.product-type.library.static" => Self::StaticLibrary,
            "com.apple.product-type.library.dynamic" => Self::DynamicLibrary,
            "com.apple.product-type.bundle.unit-test" => Self::UnitTest,
            "com.apple.product-type.app-extension" => Self::AppExtension,
            "com.apple.product-type.bundle" => Self::Bundle,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Application => "Application",
            Self::CommandLineTool => "Command Line Tool",
            Self::Framework => "Framework",
            Self::StaticLibrary => "Static Library",
            Self::DynamicLibrary => "Dynamic Library",
            Self::UnitTest => "Unit Test Bundle",
            Self::AppExtension => "App Extension",
            Self::Bundle => "Bundle",
            Self::Other => "Target",
        }
    }
}

/// One row in the project navigator.
#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    /// Absolute path, when it can be resolved (products and SDK files cannot).
    pub path: Option<PathBuf>,
    pub language: Language,
    pub file_type: Option<String>,
    pub is_group: bool,
    pub missing: bool,
    pub object_id: Option<String>,
    pub children: Vec<Node>,
}

impl Node {
    pub fn file(name: impl Into<String>, path: Option<PathBuf>, language: Language) -> Self {
        Self {
            name: name.into(),
            path,
            language,
            file_type: None,
            is_group: false,
            missing: false,
            object_id: None,
            children: Vec::new(),
        }
    }

    pub fn group(name: impl Into<String>, path: Option<PathBuf>, children: Vec<Node>) -> Self {
        Self {
            name: name.into(),
            path,
            language: Language::Other,
            file_type: None,
            is_group: true,
            missing: false,
            object_id: None,
            children,
        }
    }

    pub fn walk<'a>(&'a self, visit: &mut impl FnMut(&'a Node)) {
        visit(self);
        for child in &self.children {
            child.walk(visit);
        }
    }

    pub fn file_count(&self) -> usize {
        let mut count = 0;
        self.walk(&mut |node| {
            if !node.is_group {
                count += 1;
            }
        });
        count
    }

    pub fn find(&self, path: &Path) -> Option<&Node> {
        if self.path.as_deref() == Some(path) {
            return Some(self);
        }
        self.children.iter().find_map(|child| child.find(path))
    }
}

#[derive(Debug, Clone)]
pub struct Target {
    pub name: String,
    pub kind: TargetKind,
    pub product_type: String,
    pub sources: Vec<PathBuf>,
    pub settings: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub struct Project {
    pub name: String,
    /// Directory containing the `.xcodeproj`, or the opened folder.
    pub root: PathBuf,
    pub kind: ProjectKind,
    pub tree: Node,
    pub targets: Vec<Target>,
    pub xcodeproj: Option<PathBuf>,
}

impl Project {
    /// Opens an `.xcodeproj`, a folder, or a source file.
    pub fn open(path: &Path) -> Result<Self, ProjectError> {
        let path = if path.as_os_str().is_empty() {
            Path::new(".")
        } else {
            path
        };

        if path.is_dir() {
            if path
                .extension()
                .and_then(|extension| extension.to_str())
                .map(|extension| extension.eq_ignore_ascii_case("xcodeproj"))
                .unwrap_or(false)
            {
                return Self::load_xcodeproj(path);
            }
            if let Some(bundle) = find_project_bundle(path) {
                return Self::load_xcodeproj(&bundle);
            }
            return Ok(Self::scan_folder(path));
        }

        if path.file_name().and_then(|name| name.to_str()) == Some("project.pbxproj") {
            return Self::load_xcodeproj(path.parent().and_then(Path::parent).ok_or_else(
                || ProjectError::Invalid("project.pbxproj is not inside an .xcodeproj".into()),
            )?);
        }

        if path.exists() {
            let parent = path.parent().unwrap_or(Path::new(".")).to_path_buf();
            let name = parent
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("Workspace")
                .to_owned();
            let file_name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("File")
                .to_owned();
            let language = Language::from_path(path);
            let mut node = Node::file(file_name, Some(path.to_path_buf()), language);
            node.object_id = None;
            return Ok(Self {
                name,
                root: parent,
                kind: ProjectKind::Folder,
                tree: Node::group("Workspace", None, vec![node]),
                targets: Vec::new(),
                xcodeproj: None,
            });
        }

        Err(ProjectError::NotFound(path.display().to_string()))
    }

    pub fn load_xcodeproj(bundle: &Path) -> Result<Self, ProjectError> {
        let pbx_path = if bundle.is_dir() {
            bundle.join("project.pbxproj")
        } else {
            bundle.to_path_buf()
        };
        let source = fs::read_to_string(&pbx_path).map_err(|error| ProjectError::Io {
            path: pbx_path.display().to_string(),
            message: error.to_string(),
        })?;
        let plist = pbxproj::parse(&source).map_err(ProjectError::Parse)?;
        let root_dict = plist
            .as_dict()
            .ok_or_else(|| ProjectError::Invalid("project root is not a dictionary".into()))?;
        let objects = root_dict
            .get_dict("objects")
            .ok_or_else(|| ProjectError::Invalid("missing objects dictionary".into()))?;
        let project_id = root_dict
            .get_str("rootObject")
            .ok_or_else(|| ProjectError::Invalid("missing rootObject".into()))?;
        let project_object = objects
            .get_dict(project_id)
            .ok_or_else(|| ProjectError::Invalid("missing PBXProject object".into()))?;
        let main_group_id = project_object
            .get_str("mainGroup")
            .ok_or_else(|| ProjectError::Invalid("missing mainGroup".into()))?;

        let project_dir = pbx_path
            .parent()
            .and_then(Path::parent)
            .unwrap_or(Path::new("."))
            .to_path_buf();
        let project_name = pbx_path
            .parent()
            .and_then(|bundle| bundle.file_stem())
            .and_then(|name| name.to_str())
            .unwrap_or("Project")
            .to_owned();

        let mut id_to_path: HashMap<String, PathBuf> = HashMap::new();
        let mut visited = Vec::new();
        let tree = build_group(
            objects,
            main_group_id,
            &project_dir,
            &project_dir,
            &mut visited,
            &mut id_to_path,
            &mut Vec::new(),
        )
        .unwrap_or_else(|| {
            Node::group(project_name.clone(), Some(project_dir.clone()), Vec::new())
        });

        let mut targets = Vec::new();
        for (id, value) in &objects.entries {
            let Some(object) = value.as_dict() else {
                continue;
            };
            if object.get_str("isa") != Some("PBXNativeTarget") {
                continue;
            }
            let name = object
                .get_str("name")
                .or_else(|| object.get_str("productName"))
                .unwrap_or(id)
                .to_owned();
            let product_type = object.get_str("productType").unwrap_or("").to_owned();
            let mut sources = Vec::new();
            for phase_id in object.get_array("buildPhases").unwrap_or_default() {
                let Some(phase_id) = phase_id.as_str() else {
                    continue;
                };
                let Some(phase) = objects.get_dict(phase_id) else {
                    continue;
                };
                if phase.get_str("isa") != Some("PBXSourcesBuildPhase") {
                    continue;
                }
                for build_file_id in phase.get_array("files").unwrap_or_default() {
                    let Some(build_file_id) = build_file_id.as_str() else {
                        continue;
                    };
                    let Some(build_file) = objects.get_dict(build_file_id) else {
                        continue;
                    };
                    let Some(file_ref) = build_file.get_str("fileRef") else {
                        continue;
                    };
                    if let Some(path) = id_to_path.get(file_ref) {
                        sources.push(path.clone());
                    }
                }
            }
            sources.sort();
            sources.dedup();

            let settings = read_target_settings(objects, object);
            targets.push(Target {
                name,
                kind: TargetKind::from_product_type(&product_type),
                product_type,
                sources,
                settings,
            });
        }
        targets.sort_by(|left, right| left.name.cmp(&right.name));

        let project_name = if project_name.is_empty() {
            "Project".to_owned()
        } else {
            project_name
        };

        Ok(Self {
            name: project_name,
            root: project_dir,
            kind: ProjectKind::XcodeProject,
            tree,
            targets,
            xcodeproj: Some(bundle.to_path_buf()),
        })
    }

    /// Scans a plain folder (including Cargo and CMake trees).
    pub fn scan_folder(directory: &Path) -> Self {
        let root = directory
            .canonicalize()
            .unwrap_or_else(|_| directory.to_path_buf());
        let name = root
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Workspace")
            .to_owned();
        let mut budget = 6_000usize;
        let children = scan_children(&root, 0, &mut budget);
        Self {
            name: name.clone(),
            root,
            kind: ProjectKind::Folder,
            tree: Node::group(name, None, children),
            targets: Vec::new(),
            xcodeproj: None,
        }
    }

    pub fn all_files(&self) -> Vec<&Node> {
        let mut files = Vec::new();
        self.tree.walk(&mut |node| {
            if !node.is_group {
                files.push(node);
            }
        });
        files
    }

    pub fn supported_files(&self) -> Vec<&Node> {
        self.all_files()
            .into_iter()
            .filter(|node| node.language.is_supported_source())
            .collect()
    }

    pub fn language_counts(&self) -> Vec<(Language, usize)> {
        let mut counts: HashMap<Language, usize> = HashMap::new();
        for file in self.supported_files() {
            *counts.entry(file.language).or_default() += 1;
        }
        let mut counts: Vec<(Language, usize)> = counts.into_iter().collect();
        counts.sort_by_key(|(language, _)| language.name());
        counts
    }

    pub fn target_for(&self, path: &Path) -> Option<&Target> {
        self.targets
            .iter()
            .find(|target| target.sources.iter().any(|source| source == path))
    }
}

fn find_project_bundle(directory: &Path) -> Option<PathBuf> {
    let mut bundles: Vec<PathBuf> = fs::read_dir(directory)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .map(|extension| extension.eq_ignore_ascii_case("xcodeproj"))
                .unwrap_or(false)
        })
        .collect();
    bundles.sort();
    bundles.into_iter().next()
}

fn build_group(
    objects: &Dict,
    group_id: &str,
    parent_abs: &Path,
    project_dir: &Path,
    visited: &mut Vec<String>,
    id_to_path: &mut HashMap<String, PathBuf>,
    ancestors: &mut Vec<String>,
) -> Option<Node> {
    if visited.contains(&group_id.to_string()) || ancestors.len() > 64 {
        return None;
    }
    ancestors.push(group_id.to_owned());
    let object = objects.get_dict(group_id)?;

    if object.get_str("isa") == Some("PBXGroup") || object.get_str("isa") == Some("PBXVariantGroup")
    {
        let name = object
            .get_str("name")
            .or_else(|| object.get_str("path"))
            .unwrap_or("Group")
            .to_owned();
        let group_path = object.get_str("path").map(|path| {
            resolve_source_tree(
                object.get_str("sourceTree").unwrap_or("<group>"),
                path,
                parent_abs,
                project_dir,
            )
        });
        let child_parent = group_path
            .clone()
            .filter(|path| path.is_dir())
            .unwrap_or_else(|| parent_abs.to_path_buf());

        let mut children = Vec::new();
        for child_id in object.get_array("children").unwrap_or_default() {
            let Some(child_id) = child_id.as_str() else {
                continue;
            };
            if let Some(child) = build_node(
                objects,
                child_id,
                &child_parent,
                project_dir,
                visited,
                id_to_path,
                ancestors,
            ) {
                children.push(child);
            }
        }
        children.sort_by(|left, right| match (left.is_group, right.is_group) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => left.name.to_lowercase().cmp(&right.name.to_lowercase()),
        });

        visited.push(group_id.to_owned());
        ancestors.pop();
        return Some(Node {
            name,
            path: group_path,
            language: Language::Other,
            file_type: None,
            is_group: true,
            missing: false,
            object_id: Some(group_id.to_owned()),
            children,
        });
    }

    // Some projects point `mainGroup` at a file reference or a variant group;
    // fall through to the generic node builder.
    let node = build_node(
        objects,
        group_id,
        parent_abs,
        project_dir,
        visited,
        id_to_path,
        ancestors,
    );
    ancestors.pop();
    node
}

fn build_node(
    objects: &Dict,
    id: &str,
    parent_abs: &Path,
    project_dir: &Path,
    visited: &mut Vec<String>,
    id_to_path: &mut HashMap<String, PathBuf>,
    ancestors: &mut Vec<String>,
) -> Option<Node> {
    let object = objects.get_dict(id)?;
    match object.get_str("isa") {
        Some("PBXGroup") | Some("PBXVariantGroup") => build_group(
            objects,
            id,
            parent_abs,
            project_dir,
            visited,
            id_to_path,
            ancestors,
        ),
        Some("PBXFileReference") | Some("PBXReferenceProxy") => {
            let path = object.get_str("path").or_else(|| object.get_str("name"));
            let name = object
                .get_str("name")
                .or_else(|| object.get_str("path"))
                .unwrap_or("File")
                .to_owned();
            let resolved = path.map(|path| {
                resolve_source_tree(
                    object.get_str("sourceTree").unwrap_or("<group>"),
                    path,
                    parent_abs,
                    project_dir,
                )
            });
            let file_type = object
                .get_str("lastKnownFileType")
                .or_else(|| object.get_str("explicitFileType"))
                .map(str::to_owned);
            let language = resolved
                .as_deref()
                .map(Language::from_path)
                .filter(|language| *language != Language::Other)
                .or_else(|| {
                    file_type
                        .as_deref()
                        .and_then(Language::from_xcode_file_type)
                })
                .unwrap_or(Language::Other);
            let missing = resolved
                .as_deref()
                .map(|path| !path.exists())
                .unwrap_or(false);
            if let Some(path) = &resolved {
                id_to_path.insert(id.to_owned(), path.clone());
            }
            Some(Node {
                name,
                path: resolved,
                language,
                file_type,
                is_group: false,
                missing,
                object_id: Some(id.to_owned()),
                children: Vec::new(),
            })
        }
        _ => None,
    }
}

fn resolve_source_tree(
    source_tree: &str,
    path: &str,
    parent_abs: &Path,
    project_dir: &Path,
) -> PathBuf {
    let path = Path::new(path);
    if path.is_absolute() {
        return path.to_path_buf();
    }
    match source_tree {
        "SOURCE_ROOT" | "SRCROOT" => project_dir.join(path),
        "<absolute>" => path.to_path_buf(),
        "<group>" | "" => parent_abs.join(path),
        _ => parent_abs.join(path),
    }
}

fn read_target_settings(objects: &Dict, target: &Dict) -> Vec<(String, String)> {
    let mut settings = Vec::new();
    let Some(list_id) = target.get_str("buildConfigurationList") else {
        return settings;
    };
    let Some(list) = objects.get_dict(list_id) else {
        return settings;
    };
    for configuration_id in list.get_array("buildConfigurations").unwrap_or_default() {
        let Some(configuration_id) = configuration_id.as_str() else {
            continue;
        };
        let Some(configuration) = objects.get_dict(configuration_id) else {
            continue;
        };
        let configuration_name = configuration.get_str("name").unwrap_or("Configuration");
        let Some(build_settings) = configuration.get_dict("buildSettings") else {
            continue;
        };
        for (key, value) in &build_settings.entries {
            if let Some(value) = plain_value(value) {
                settings.push((format!("{configuration_name}.{key}"), value));
            }
        }
    }
    settings.sort_by(|left, right| left.0.cmp(&right.0));
    settings
}

fn plain_value(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Array(items) => Some(
            items
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" "),
        ),
        _ => None,
    }
}

fn scan_children(directory: &Path, depth: usize, budget: &mut usize) -> Vec<Node> {
    if depth > 7 || *budget == 0 {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut children = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || is_ignored_directory(&name) {
            continue;
        }
        if *budget == 0 {
            break;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_dir() {
            let grandchildren = scan_children(&path, depth + 1, budget);
            if !grandchildren.is_empty() {
                *budget = budget.saturating_sub(1);
                children.push(Node::group(name, Some(path), grandchildren));
            }
        } else if metadata.is_file() {
            *budget = budget.saturating_sub(1);
            let language = Language::from_path(&path);
            let mut node = Node::file(name, Some(path), language);
            node.missing = false;
            children.push(node);
        }
    }
    children.sort_by(|left, right| match (left.is_group, right.is_group) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => left.name.to_lowercase().cmp(&right.name.to_lowercase()),
    });
    children
}

fn is_ignored_directory(name: &str) -> bool {
    matches!(
        name,
        "target" | "node_modules" | "build" | "Build" | "DerivedData" | "Pods" | ".build"
    )
}

#[derive(Debug, Clone)]
pub enum ProjectError {
    NotFound(String),
    Invalid(String),
    Io { path: String, message: String },
    Parse(pbxproj::ParseError),
}

impl std::fmt::Display for ProjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(path) => write!(f, "no such project or folder: {path}"),
            Self::Invalid(message) => write!(f, "invalid project: {message}"),
            Self::Io { path, message } => write!(f, "could not read {path}: {message}"),
            Self::Parse(error) => write!(f, "could not parse project file: {error}"),
        }
    }
}

impl std::error::Error for ProjectError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_project() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../TestProject.xcodeproj")
            .canonicalize()
            .expect("sample project present")
    }

    #[test]
    fn reads_real_xcode_project() {
        let project = Project::open(&sample_project()).expect("loads");
        assert_eq!(project.name, "TestProject");
        assert_eq!(project.kind, ProjectKind::XcodeProject);
        assert_eq!(project.targets.len(), 1);
        let target = &project.targets[0];
        assert_eq!(target.name, "TestProject");
        assert_eq!(target.kind, TargetKind::CommandLineTool);
        assert_eq!(target.sources.len(), 1);
        assert!(target.sources[0].ends_with("main.cpp"));

        let files = project.all_files();
        assert!(files.iter().any(|file| file.name == "main.cpp"));
        // The committed sample project references a source that is not present;
        // Xcode shows such references in red and LXcode records the same fact.
        let main_cpp = files.iter().find(|file| file.name == "main.cpp").unwrap();
        assert_eq!(
            main_cpp.missing,
            !main_cpp.path.as_deref().unwrap().exists()
        );
        assert!(project
            .supported_files()
            .iter()
            .any(|file| file.language == Language::Cpp));
    }

    #[test]
    fn writes_project_without_losing_values() {
        let bundle = sample_project();
        let source = fs::read_to_string(bundle.join("project.pbxproj")).unwrap();
        let parsed = pbxproj::parse(&source).unwrap();
        let written = pbxproj::write(&parsed);
        let reparsed = pbxproj::parse(&written).unwrap();
        assert_eq!(parsed, reparsed);
        assert!(written.contains("sourcecode.cpp.cpp"));
    }

    #[test]
    fn reads_language_showcase_project() {
        let bundle = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../samples/LanguageShowcase.xcodeproj");
        let project = Project::open(&bundle).expect("loads showcase");
        let files = project.supported_files();
        let languages: Vec<Language> = files.iter().map(|file| file.language).collect();
        for expected in Language::all_supported() {
            assert!(languages.contains(&expected), "missing {expected:?}");
        }
        assert!(files
            .iter()
            .all(|file| file.path.as_deref().map(Path::exists).unwrap_or(false)));
        assert_eq!(project.targets[0].sources.len(), 5);
    }

    #[test]
    fn scans_folders_with_supported_files() {
        let dir = std::env::temp_dir().join(format!("lxcode-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Sources")).unwrap();
        fs::write(dir.join("Sources/App.swift"), "import Foundation\n").unwrap();
        fs::write(dir.join("Sources/main.cpp"), "int main() {}\n").unwrap();
        fs::write(dir.join("README.md"), "# hi\n").unwrap();

        let project = Project::scan_folder(&dir);
        assert_eq!(project.kind, ProjectKind::Folder);
        let files = project.supported_files();
        assert_eq!(files.len(), 2);
        assert_eq!(project.language_counts().len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }
}
