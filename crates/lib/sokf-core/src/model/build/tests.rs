//! The tests of the build of the model.

use std::{fs, path::PathBuf};

use super::*;
use crate::{Config, FsLoader, Located, RepoRoot, collect};

fn temp(name: &str) -> PathBuf {
    let dir = crate::test_support::fresh_dir(&format!("build-{name}"));
    fs::create_dir_all(dir.join("knowledge/schemas")).unwrap();
    fs::create_dir_all(dir.join("docs")).unwrap();
    fs::write(
        dir.join("knowledge/manifest.sokf.yaml"),
        "sokf: \"0.8\"\nname: k\nscope: test\n",
    )
    .unwrap();
    fs::write(dir.join("knowledge/index.md"), "# Index\n").unwrap();
    fs::write(dir.join("knowledge/schemas/README.md"), "# Schemas\n").unwrap();
    fs::write(
        dir.join("knowledge/schemas/note.example.md"),
        "---\ntype: Note\nid: groceries\n---\n\n# Groceries\n",
    )
    .unwrap();
    fs::write(
        dir.join("knowledge/schemas/note.schema.md"),
        "---\ntype: Schema\nid: schema-note\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Note\nsections: []\n````\n",
    )
    .unwrap();
    fs::write(
        dir.join("knowledge/schemas/readme.schema.md"),
        "---\ntype: Schema\nid: schema-readme\n---\n\n````yaml\nline-limit: 0\nadditional-files: ['/README.md', '/docs/**/*.md', '/knowledge/*.md', '/knowledge/index.md', '/knowledge/schemas/*.example.md', '/knowledge/schemas/README.md']\nsections: []\n````\n",
    )
    .unwrap();
    fs::write(
        dir.join("knowledge/schemas/twice.schema.md"),
        "---\ntype: Schema\nid: schema-twice\n---\n\n````yaml\nline-limit: 0\nadditional-files: '/README.md'\nsections: []\n````\n",
    )
    .unwrap();
    fs::write(
        dir.join("knowledge/a.md"),
        "---\ntype: Note\nid: a\n---\n\n# A\n",
    )
    .unwrap();
    fs::write(
        dir.join("knowledge/b.md"),
        "---\ntype: Note\nid: a\n---\n\n# B\n",
    )
    .unwrap();
    fs::write(dir.join("README.md"), "# Readme\n").unwrap();
    fs::write(dir.join("docs/guide.md"), "# Guide\n").unwrap();
    fs::write(dir.join("docs/bad.md"), [0xFF]).unwrap();
    dir
}

#[test]
fn additional_file_globs_stop_star_at_a_slash() {
    let dir = crate::test_support::fresh_dir("build-glob");
    fs::create_dir_all(dir.join("knowledge/schemas")).unwrap();
    fs::create_dir_all(dir.join("docs/sub")).unwrap();
    fs::write(
        dir.join("knowledge/manifest.sokf.yaml"),
        "sokf: \"0.8\"\nname: k\nscope: test\n",
    )
    .unwrap();
    fs::write(
        dir.join("knowledge/schemas/docs.schema.md"),
        "---\ntype: Schema\nid: schema-docs\n---\n\n````yaml\nline-limit: 0\nadditional-files: '/docs/*.md'\nsections: []\n````\n",
    )
    .unwrap();
    fs::write(dir.join("docs/guide.md"), "# Guide\n").unwrap();
    fs::write(dir.join("docs/sub/deep.md"), "# Deep\n").unwrap();
    let root = RepoRoot::new(dir.clone());
    let tree = collect(&root, &Config::default()).unwrap();
    let mut loader = FsLoader::new(&root);
    let model = build(tree, &mut loader).unwrap();
    let schema_of = |p: &str| {
        model
            .additional
            .iter()
            .find(|a| a.path.as_str() == p)
            .and_then(|a| a.schema)
    };
    assert!(schema_of("/docs/guide.md").is_some());
    assert!(schema_of("/docs/sub/deep.md").is_none());
    fs::remove_dir_all(&dir).unwrap();
}

// sokf-tests: FORMAT-1_AC-1
// sokf-tests: EXT-2_AC-1
#[test]
fn the_asset_pass_pairs_matches_and_refuses_what_spec_10_names() {
    let dir = crate::test_support::fresh_dir("build-assets");
    for d in [
        "knowledge/schemas",
        "knowledge/media",
        "knowledge/data",
        "docs",
    ] {
        fs::create_dir_all(dir.join(d)).unwrap();
    }
    let schema = |id: &str, ty: &str, globs: &str| {
        format!(
            "---\ntype: Schema\nid: {id}\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: {ty}\nasset-files: {globs}\nsections: []\n````\n"
        )
    };
    fs::write(
        dir.join("knowledge/manifest.sokf.yaml"),
        "sokf: \"0.8\"\nname: k\nscope: test\n",
    )
    .unwrap();
    // The Image schema matches the PNG files in `media`. The Wide schema
    // matches every PNG file in the knowledge, so the PNG files in
    // `media` match two schemas. The other globs of the Wide schema match
    // a reserved file, a file under `schemas/`, a `.md` file, and an
    // additional file. The Outside schema has a glob outside the
    // knowledge, which matches nothing.
    fs::write(
        dir.join("knowledge/schemas/image.schema.md"),
        schema("schema-image", "Image", "'/knowledge/media/*.png'"),
    )
    .unwrap();
    fs::write(
        dir.join("knowledge/schemas/wide.schema.md"),
        schema("schema-wide", "Wide", "['/knowledge/**/*.png', '/knowledge/manifest.sokf.yaml', '/knowledge/index.md', '/knowledge/schemas/*', '/knowledge/*.md', '/knowledge/notes.txt']"),
    )
    .unwrap();
    fs::write(
        dir.join("knowledge/schemas/outside.schema.md"),
        schema("schema-outside", "Outside", "'/docs/*.csv'"),
    )
    .unwrap();
    fs::write(
        dir.join("knowledge/schemas/data.schema.md"),
        schema("schema-data", "Data", "'/knowledge/data/*.csv'"),
    )
    .unwrap();
    fs::write(
        dir.join("knowledge/schemas/readme.schema.md"),
        "---\ntype: Schema\nid: schema-readme\n---\n\n````yaml\nline-limit: 0\nadditional-files: '/knowledge/notes.txt'\nsections: []\n````\n",
    )
    .unwrap();
    fs::write(dir.join("knowledge/index.md"), "# k\n").unwrap();
    fs::write(dir.join("knowledge/schemas/stray.bin"), "").unwrap();
    fs::write(
        dir.join("knowledge/schemas/image.example.md"),
        "---\ntype: Image\nid: tulips\n---\n",
    )
    .unwrap();
    fs::write(dir.join("knowledge/a.md"), "---\ntype: Note\nid: a\n---\n").unwrap();
    fs::write(dir.join("knowledge/notes.txt"), "notes\n").unwrap();
    fs::write(dir.join("knowledge/media/flowers.png"), "").unwrap();
    fs::write(
        dir.join("knowledge/media/flowers.png.md"),
        "---\ntype: Image\nid: flowers\n---\n",
    )
    .unwrap();
    fs::write(dir.join("knowledge/data/rates.csv"), "").unwrap();
    fs::write(
        dir.join("knowledge/data/rates.csv.md"),
        "---\ntype: Data\nid: rates\n---\n",
    )
    .unwrap();
    fs::write(dir.join("knowledge/data/orphan.csv"), "").unwrap();
    fs::write(
        dir.join("knowledge/data/loose.csv.md"),
        "---\ntype: Note\nid: loose\n---\n",
    )
    .unwrap();
    fs::write(dir.join("docs/x.csv"), "").unwrap();
    let root = RepoRoot::new(dir.clone());
    let tree = collect(&root, &Config::default()).unwrap();
    let model = build(tree, &mut FsLoader::new(&root)).unwrap();
    let k = &model.knowledges[0];
    let p = |s: &str| RepoPath::parse(s).unwrap();
    // The assets are the CSV pair and the orphan, and nothing else: the
    // PNG file matches two schemas, and the outside glob matches nothing.
    let paths: Vec<&str> = k.assets.iter().map(|a| a.path.as_str()).collect();
    assert_eq!(
        paths,
        vec!["/knowledge/data/orphan.csv", "/knowledge/data/rates.csv"]
    );
    let rates = k.asset_at(&p("/knowledge/data/rates.csv")).unwrap();
    assert_eq!(rates.sidecar_path(), p("/knowledge/data/rates.csv.md"));
    assert_eq!(
        rates.sidecar.map(|i| k.documents[i].id()),
        Some(Some("rates"))
    );
    assert!(
        k.asset_at(&p("/knowledge/data/orphan.csv"))
            .unwrap()
            .sidecar
            .is_none()
    );
    assert_eq!(
        model
            .asset_of(&p("/knowledge/data/rates.csv.md"))
            .map(|(_, a)| a.path.as_str()),
        Some("/knowledge/data/rates.csv")
    );
    assert_eq!(
        model
            .content_path(&p("/knowledge/data/rates.csv.md"))
            .as_str(),
        "/knowledge/data/rates.csv"
    );
    assert_eq!(
        model.content_path(&p("/knowledge/a.md")).as_str(),
        "/knowledge/a.md"
    );
    // A `.md` file beside a file that isn't an asset is a plain document.
    assert!(model.asset_of(&p("/knowledge/data/loose.csv.md")).is_none());
    assert!(matches!(
        model.by_path(&p("/knowledge/data/rates.csv")),
        Some(Located::Asset(0, _))
    ));
    let messages: Vec<&str> = model.problems.iter().map(|f| f.message.as_str()).collect();
    for needle in [
        "matches a reserved file: /knowledge/manifest.sokf.yaml",
        "matches a reserved file: /knowledge/index.md",
        "matches a file under `schemas/`: /knowledge/schemas/stray.bin",
        "matches a file under `schemas/`: /knowledge/schemas/image.schema.md",
        "matches a file under `schemas/`: /knowledge/schemas/image.example.md",
        "matches a `.md` file: /knowledge/a.md",
        "matches an additional file: /knowledge/notes.txt",
        "/knowledge/media/flowers.png matches the `asset-files` globs of the schemas schema-image and schema-wide",
    ] {
        assert!(
            messages.iter().any(|m| m.contains(needle)),
            "{needle}: {messages:?}"
        );
    }
    assert_eq!(
        messages
            .iter()
            .filter(|m| m.contains("schema-image and schema-wide"))
            .count(),
        2,
        "sokf reports the error on both schemas"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn builds_and_indexes_a_tree() {
    let dir = temp("build");
    let root = RepoRoot::new(dir.clone());
    let tree = collect(&root, &Config::default()).unwrap();
    let mut loader = FsLoader::new(&root);
    let model = build(tree, &mut loader).unwrap();
    assert_eq!(model.knowledges.len(), 1);
    let k = &model.knowledges[0];
    assert_eq!(k.manifest.as_ref().unwrap().name.as_deref(), Some("k"));
    assert_eq!(k.schemas.len(), 3);
    assert_eq!(k.documents.len(), 2);
    assert_eq!(k.indexes.len(), 1);
    assert_eq!(k.schemas_for("Note").len(), 1);
    assert_eq!(k.schemas_for("Nope"), [] as [usize; 0]);
    assert_eq!(k.documents_of("Note").count(), 2);
    // A duplicate id resolves to no document.
    assert!(k.document("a").is_none());
    assert!(model.document(0, "a").is_none());
    assert!(k.schema_by_id("schema-note").is_some());
    let p = |s: &str| RepoPath::parse(s).unwrap();
    assert!(matches!(
        model.by_path(&p("/knowledge/a.md")),
        Some(Located::Document(0, _))
    ));
    assert!(matches!(
        model.by_path(&p("/knowledge/schemas/note.schema.md")),
        Some(Located::Schema(0, _))
    ));
    assert!(matches!(
        model.by_path(&p("/knowledge/index.md")),
        Some(Located::Index(0, _))
    ));
    assert!(matches!(
        model.by_path(&p("/docs/guide.md")),
        Some(Located::Additional(_))
    ));
    assert!(model.by_path(&p("/nope.md")).is_none());
    assert!(model.is_document_of(0, &p("/knowledge/a.md")));
    assert!(!model.is_document_of(1, &p("/knowledge/a.md")));
    assert!(model.is_materialized(&p("/docs/guide.md")));
    assert_eq!(model.knowledge_of(&p("/knowledge/x.md")), Some(0));
    assert_eq!(model.knowledge_of(&p("/x.md")), None);
    assert_eq!(model.documents().count(), 2);
    // README.md matches two schemas, so sokf reports an error on each
    // schema and assigns the file no schema.
    let readme = model
        .additional
        .iter()
        .find(|a| a.path.as_str() == "/README.md")
        .unwrap();
    assert!(readme.schema.is_none());
    let messages: Vec<&str> = model.problems.iter().map(|f| f.message.as_str()).collect();
    assert_eq!(
        messages
            .iter()
            .filter(|m| m.contains("matches the schemas"))
            .count(),
        2
    );
    // The glob `/knowledge/*.md` matches documents, so sokf reports an
    // error on the schema.
    assert!(
        messages
            .iter()
            .any(|m| m.contains("matches the document `/knowledge/a.md`")),
        "{messages:?}"
    );
    // When a glob matches a knowledge's index, sokf reports an error on
    // the schema, and the index doesn't become an additional file.
    assert!(
        messages
            .iter()
            .any(|m| m.contains("matches the index `/knowledge/index.md`")),
        "{messages:?}"
    );
    assert!(
        model
            .additional
            .iter()
            .all(|a| a.path.as_str() != "/knowledge/index.md")
    );
    // sokf reports one finding for the unreadable file.
    assert!(
        messages.iter().any(|m| m.contains("cannot read")),
        "{messages:?}"
    );
    let guide = model
        .additional
        .iter()
        .find(|a| a.path.as_str() == "/docs/guide.md")
        .unwrap();
    assert_eq!(
        guide.schema,
        Some(SchemaRef {
            knowledge: 0,
            index: 1
        })
    );
    assert_eq!(model.schema(guide.schema.unwrap()).id(), "schema-readme");
    fs::remove_dir_all(&dir).unwrap();
}

// sokf-tests: SOKF_SCHEMA_5
// sokf-tests: FORMAT-6_AC-2
#[test]
fn an_example_pairs_with_its_schema_and_no_glob_claims_it() {
    let dir = temp("example");
    let root = RepoRoot::new(dir.clone());
    let tree = collect(&root, &Config::default()).unwrap();
    let model = build(tree, &mut FsLoader::new(&root)).unwrap();
    let k = &model.knowledges[0];
    let messages: Vec<&str> = model.problems.iter().map(|f| f.message.as_str()).collect();
    assert!(
        messages
            .iter()
            .any(|m| m.contains("matches the example `/knowledge/schemas/note.example.md`")),
        "{messages:?}"
    );
    // Nor any other file of `schemas/`, which the build reports on its own.
    assert!(
        messages
            .iter()
            .any(|m| m.contains("matches the file of `schemas/` `/knowledge/schemas/README.md`")),
        "{messages:?}"
    );
    assert!(model.additional.iter().all(|a| {
        !matches!(
            a.path.as_str(),
            "/knowledge/schemas/note.example.md" | "/knowledge/schemas/README.md"
        )
    }));
    assert_eq!(
        k.schema_by_id("schema-note")
            .map(|i| k.schemas[i].examples.clone()),
        Some(vec![
            RepoPath::parse("/knowledge/schemas/note.example.md").unwrap()
        ])
    );
    fs::remove_dir_all(&dir).unwrap();
}
