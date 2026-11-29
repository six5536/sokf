//! This module holds the tree of files and directories that a run reads.

use std::{cell::RefCell, collections::HashMap};

use crate::{RepoPath, RepoRoot, Stat};

/// A `FileKind` is the kind of a walked file, as the store structure of
/// sokf-format-spec defines it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// `manifest.sokf.yaml` at a knowledge root.
    Manifest,
    /// An `index.md` inside a knowledge root.
    Index,
    /// A file directly in `schemas/` at a knowledge root whose name ends in
    /// `.schema.md`.
    Schema,
    /// A file directly in `schemas/` at a knowledge root whose name ends in
    /// `.example.md`: an example of the schema beside it, which is no
    /// document of the store (`SOKF_FORMAT_261`).
    Example,
    /// Any other `.md` file inside a knowledge root.
    Document,
    /// A file that is none of the preceding kinds: a candidate additional file.
    Candidate,
}

/// A `WalkedFile` is one file that the walk found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkedFile {
    /// The path of the file.
    pub path: RepoPath,
    /// The index of the knowledge root that the file lies under, if any.
    pub root: Option<usize>,
    /// The kind of the file.
    pub kind: FileKind,
    /// The length and modification time of the file, from the walk's stat.
    pub stat: Stat,
}

/// A `WalkedDir` is one directory that the walk visits under a knowledge
/// root. Each such directory must have an index (`SOKF_FORMAT_96`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkedDir {
    /// The path of the directory.
    pub path: RepoPath,
    /// The index of the innermost knowledge root that the directory lies under.
    pub root: usize,
}

/// A `Tree` is the walked repository.
#[derive(Debug)]
pub struct Tree {
    /// The repository root.
    pub root: RepoRoot,
    /// The knowledge roots, in configuration order.
    pub roots: Vec<RepoPath>,
    /// Every walked file, ordered by path.
    pub files: Vec<WalkedFile>,
    /// Every directory under a root, including the roots, ordered by path.
    pub dirs: Vec<WalkedDir>,
    /// The number of registered roots, those of `/.sokf/roots.d/`, at the
    /// end of `roots`.
    pub registered_count: usize,
    on_disk: RefCell<HashMap<RepoPath, OnDisk>>,
}

/// `OnDisk` is what a path names on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnDisk {
    /// No file or directory exists at the path.
    Nothing,
    /// A file, or anything else that is not a directory, exists at the path.
    File,
    /// A directory exists at the path.
    Dir,
}

impl OnDisk {
    /// `at` asks the filesystem what `path` names, following a symbolic
    /// link.
    pub fn at(path: &std::path::Path) -> OnDisk {
        match std::fs::metadata(path) {
            Ok(m) if m.is_dir() => OnDisk::Dir,
            Ok(_) => OnDisk::File,
            Err(_) => OnDisk::Nothing,
        }
    }

    /// `code` returns the number by which the store keeps the answer: 0 for
    /// nothing, 1 for a file, and 2 for a directory.
    pub fn code(self) -> i64 {
        match self {
            OnDisk::Nothing => 0,
            OnDisk::File => 1,
            OnDisk::Dir => 2,
        }
    }
}

impl Tree {
    /// `new` builds a tree from its parts, and sorts the files and the
    /// directories by path.
    pub fn new(
        root: RepoRoot,
        roots: Vec<RepoPath>,
        mut files: Vec<WalkedFile>,
        mut dirs: Vec<WalkedDir>,
    ) -> Self {
        files.sort_by(|a, b| a.path.cmp(&b.path));
        dirs.sort_by(|a, b| a.path.cmp(&b.path));
        Tree {
            root,
            roots,
            files,
            dirs,
            registered_count: 0,
            on_disk: RefCell::new(HashMap::new()),
        }
    }

    /// `exists` returns whether `path` exists on disk, and caches the
    /// answer for the rest of the run. It asks the filesystem, not the
    /// walked files, so that a link into an excluded tree still resolves.
    // sokf-implements: CONF-3_AC-3
    // sokf-implements: CONF-3_AC-4
    pub fn exists(&self, path: &RepoPath) -> bool {
        self.on_disk(path) != OnDisk::Nothing
    }

    /// `is_dir` returns whether `path` is a directory on disk, from the
    /// same cache as `exists`.
    pub fn is_dir(&self, path: &RepoPath) -> bool {
        self.on_disk(path) == OnDisk::Dir
    }

    /// `on_disk` returns what `path` names on disk, and caches the answer
    /// for the rest of the run.
    pub fn on_disk(&self, path: &RepoPath) -> OnDisk {
        if let Some(&known) = self.on_disk.borrow().get(path) {
            return known;
        }
        let known = OnDisk::at(&path.to_fs(&self.root));
        self.on_disk.borrow_mut().insert(path.clone(), known);
        known
    }

    /// `file` returns the walked file at `path`, if any, by a binary search
    /// over the sorted files.
    pub fn file(&self, path: &RepoPath) -> Option<&WalkedFile> {
        self.files
            .binary_search_by(|f| f.path.cmp(path))
            .ok()
            .map(|i| &self.files[i])
    }

    /// `classify` returns the index of the innermost root that `path` lies
    /// under, if any, and the kind of the file, as the store structure of
    /// sokf-format-spec defines it. The name alone tells a Schema document,
    /// an example, and the index of `schemas/` apart. Any other file under
    /// `schemas/`, at any depth, apart from an index, is a candidate, which
    /// the build reports (`SOKF_FORMAT_3`), so that no file there becomes a
    /// document of the store.
    // sokf-implements: SOKF_FORMAT_120
    // sokf-implements: FORMAT-6_AC-1
    // sokf-implements: FORMAT-6_AC-2
    pub fn classify(path: &RepoPath, roots: &[RepoPath]) -> (Option<usize>, FileKind) {
        let Some(root_index) = innermost(roots, path) else {
            return (None, FileKind::Candidate);
        };
        let root = &roots[root_index];
        let name = path.file_name();
        let parent = path.parent();
        let kind = if name == "manifest.sokf.yaml" && parent.as_ref() == Some(root) {
            FileKind::Manifest
        } else if !crate::markdown::is_markdown(path) {
            FileKind::Candidate
        } else if name == "index.md" {
            FileKind::Index
        } else if let Some(schemas) = root.join("schemas")
            && path.starts_with(&schemas)
        {
            if parent.as_ref() != Some(&schemas) {
                FileKind::Candidate
            } else if name.ends_with(SCHEMA_SUFFIX) {
                FileKind::Schema
            } else if name.ends_with(EXAMPLE_SUFFIX) {
                FileKind::Example
            } else {
                FileKind::Candidate
            }
        } else {
            FileKind::Document
        };
        (Some(root_index), kind)
    }
}

/// `SCHEMA_SUFFIX` ends the name of a Schema document (`SOKF_FORMAT_257`).
pub const SCHEMA_SUFFIX: &str = ".schema.md";

/// `EXAMPLE_SUFFIX` ends the name of an example (`SOKF_FORMAT_258`).
pub const EXAMPLE_SUFFIX: &str = ".example.md";

/// `schema_name` returns the name of the Schema document at `path`: its
/// file name without `.schema.md`, or `None` when the name has another
/// ending.
pub fn schema_name(path: &RepoPath) -> Option<&str> {
    path.file_name().strip_suffix(SCHEMA_SUFFIX)
}

/// `example_name` returns the name of the example of the schema named `name`
/// at `states`, the states of its lifecycle in the order of its keys:
/// `<name>.<states>.example.md`, with the states joined by hyphens, or
/// `<name>.example.md` for a schema without a lifecycle (`SOKF_FORMAT_258`,
/// `SOKF_FORMAT_259`).
pub fn example_name(name: &str, states: &[&str]) -> String {
    if states.is_empty() {
        format!("{name}{EXAMPLE_SUFFIX}")
    } else {
        format!("{name}.{}{EXAMPLE_SUFFIX}", states.join("-"))
    }
}

/// `example_path` returns the path of the example of the Schema document at
/// `schema` at `states`, as `example_name` names it, beside the schema. It
/// returns `None` for a path whose name doesn't end in `.schema.md`.
pub fn example_path(schema: &RepoPath, states: &[&str]) -> Option<RepoPath> {
    let name = schema_name(schema)?;
    schema.parent()?.join(&example_name(name, states))
}

/// `schema_of_example` returns the path of the Schema document that the
/// example at `path` belongs to: the file `<name>.schema.md` beside it,
/// where `<name>` is the part of the example's name before its first dot
/// (`SOKF_FORMAT_260`). It returns `None` for a path whose name doesn't end
/// in `.example.md`.
// sokf-implements: SOKF_FORMAT_260
pub fn schema_of_example(path: &RepoPath) -> Option<RepoPath> {
    let name = path.file_name();
    name.strip_suffix(EXAMPLE_SUFFIX)?;
    let schema = name.split_once('.').map_or(name, |(first, _)| first);
    path.parent()?.join(&format!("{schema}{SCHEMA_SUFFIX}"))
}

/// `is_example` returns whether `path` is an example by its name and its
/// place: a file directly in `schemas/` of one of `roots` whose name ends
/// in `.example.md`. It needs no walk, so it also answers for a removed
/// file.
pub fn is_example(path: &RepoPath, roots: &[RepoPath]) -> bool {
    Tree::classify(path, roots).1 == FileKind::Example
}

/// `innermost` returns the index of the innermost root that contains
/// `path`. It picks the longest such root, so that a root inside another
/// root owns the files under it.
pub fn innermost<'a>(
    roots: impl IntoIterator<Item = &'a RepoPath>,
    path: &RepoPath,
) -> Option<usize> {
    roots
        .into_iter()
        .enumerate()
        .filter(|(_, r)| path.starts_with(r))
        .max_by_key(|(_, r)| r.as_str().len())
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> RepoPath {
        RepoPath::parse(s).unwrap()
    }

    #[test]
    fn the_innermost_root_owns_a_nested_path() {
        let roots = vec![p("/knowledge"), p("/knowledge/inner"), p("/docs")];
        assert_eq!(innermost(&roots, &p("/knowledge/a.md")), Some(0));
        assert_eq!(innermost(&roots, &p("/knowledge/inner/i.md")), Some(1));
        assert_eq!(innermost(&roots, &p("/knowledge/inner")), Some(1));
        assert_eq!(innermost(&roots, &p("/x.md")), None);
        assert_eq!(
            Tree::classify(&p("/knowledge/inner/manifest.sokf.yaml"), &roots),
            (Some(1), FileKind::Manifest)
        );
    }

    #[test]
    fn classifies_per_spec_2() {
        let roots = vec![p("/knowledge"), p("/docs")];
        let cases = [
            ("/knowledge/manifest.sokf.yaml", Some(0), FileKind::Manifest),
            (
                "/knowledge/sub/manifest.sokf.yaml",
                Some(0),
                FileKind::Candidate,
            ),
            ("/knowledge/index.md", Some(0), FileKind::Index),
            ("/knowledge/schemas/index.md", Some(0), FileKind::Index),
            (
                "/knowledge/schemas/issue.schema.md",
                Some(0),
                FileKind::Schema,
            ),
            (
                "/knowledge/schemas/issue.open-bug.example.md",
                Some(0),
                FileKind::Example,
            ),
            (
                "/knowledge/schemas/architecture.example.md",
                Some(0),
                FileKind::Example,
            ),
            // A schema under its name of SOKF 0.7 is neither a schema nor a
            // document, and the build reports it.
            ("/knowledge/schemas/issue.md", Some(0), FileKind::Candidate),
            ("/knowledge/schemas/issue.png", Some(0), FileKind::Candidate),
            // No file under a subdirectory of `schemas/` is a document, an
            // example, or a schema, but each directory has its index.
            ("/knowledge/schemas/sub/x.md", Some(0), FileKind::Candidate),
            (
                "/knowledge/schemas/sub/x.example.md",
                Some(0),
                FileKind::Candidate,
            ),
            (
                "/knowledge/schemas/sub/x.schema.md",
                Some(0),
                FileKind::Candidate,
            ),
            ("/knowledge/schemas/sub/index.md", Some(0), FileKind::Index),
            ("/knowledge/x.schema.md", Some(0), FileKind::Document),
            ("/knowledge/a.md", Some(0), FileKind::Document),
            ("/knowledge/a.txt", Some(0), FileKind::Candidate),
            ("/docs/a.md", Some(1), FileKind::Document),
            ("/README.md", None, FileKind::Candidate),
            ("/knowledgebase/a.md", None, FileKind::Candidate),
        ];
        for (path, root, kind) in cases {
            assert_eq!(Tree::classify(&p(path), &roots), (root, kind), "{path}");
        }
    }

    // sokf-tests: FORMAT-6_AC-2
    // sokf-tests: SOKF_FORMAT_260
    #[test]
    fn an_example_belongs_to_the_schema_before_its_first_dot() {
        let schema = |s: &str| schema_of_example(&p(s)).map(|r| r.to_string());
        assert_eq!(
            schema("/k/schemas/issue.open-bug.example.md").as_deref(),
            Some("/k/schemas/issue.schema.md")
        );
        assert_eq!(
            schema("/k/schemas/architecture.example.md").as_deref(),
            Some("/k/schemas/architecture.schema.md")
        );
        assert_eq!(schema("/k/schemas/issue.schema.md"), None);
        assert_eq!(schema_name(&p("/k/schemas/issue.schema.md")), Some("issue"));
        assert_eq!(schema_name(&p("/k/schemas/issue.md")), None);
        let roots = vec![p("/k")];
        assert!(is_example(&p("/k/schemas/issue.open.example.md"), &roots));
        assert!(!is_example(&p("/k/notes/issue.open.example.md"), &roots));
    }

    #[test]
    fn exists_asks_the_filesystem_once() {
        let dir = crate::test_support::fresh_dir("tree");
        std::fs::write(dir.join("here.md"), "").unwrap();
        let tree = Tree::new(
            RepoRoot::new(dir.clone()),
            vec![],
            vec![WalkedFile {
                path: p("/b.md"),
                root: None,
                kind: FileKind::Candidate,
                stat: Stat::default(),
            }],
            vec![],
        );
        assert!(tree.exists(&p("/here.md")));
        assert!(!tree.is_dir(&p("/here.md")));
        assert!(tree.is_dir(&p("/")));
        assert!(!tree.exists(&p("/gone.md")));
        std::fs::write(dir.join("gone.md"), "").unwrap();
        // `exists` caches its first answer for the rest of the run.
        assert!(!tree.exists(&p("/gone.md")));
        assert_eq!(
            tree.files
                .iter()
                .filter(|f| f.kind == FileKind::Candidate)
                .count(),
            1
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
