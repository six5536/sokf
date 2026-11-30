//! These tests cover references across knowledge stores. A store's identity
//! is `<scope>/<name>`. A reference into another store puts the store in front
//! of the form that the reference takes inside that store. Each target has one
//! spelling, the shortest. `--fix` writes that spelling wherever the rewrite
//! changes the spelling and not the target.

use common::{TempTree, said};
use sokf_core::CacheMode;

use crate::common;

/// `NOTE_SCHEMA` is the schema of a note: one heading and any number of
/// paragraphs.
const NOTE_SCHEMA: &str = "---\ntype: Schema\nid: schema-note\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Note\nlinks:\n  - rel: references\n    min: 0\nsections:\n  - heading: Note\n    level: 1\n    blocks:\n      - kind: prose\n        repeat: true\n````\n";

/// The example of `NOTE_SCHEMA`.
const NOTE_EXAMPLES: crate::common::Examples = &[(
    "",
    r"---
type: Note
id: note-example
title: Note example
links:
  - rel: references
    to: target-id
---

# Note

Milk, bread, and the good coffee.
",
)];

/// `two_stores` returns the `clean` fixture, the store `test/fixture`, with a
/// second store, `test/other`, that holds a note. The note's frontmatter ends
/// with `links`, and its body is `body`.
fn two_stores(links: &str, body: &str) -> TempTree {
    let tree = TempTree::fixture("clean");
    tree.add_other_store();
    tree.write_schema("other/schemas/note.schema.md", NOTE_SCHEMA, NOTE_EXAMPLES);
    tree.write(
        "other/note.md",
        &format!("---\ntype: Note\nid: note\n{links}---\n\n# Note\n\n{body}\n"),
    );
    tree
}

fn errors_on(tree: &TempTree, fix: bool, path: &str) -> Vec<String> {
    tree.validate(fix, CacheMode::Off)
        .errors
        .iter()
        .filter(|f| f.path.as_str() == path)
        .map(|f| said(&f.message))
        .collect()
}

// Each spelling longer than the shortest produces a finding. The finding
// gives the shortest spelling, and `--fix` writes that spelling. The test covers a store prefix
// that is longer than it needs to be, this store's own prefix, a bare key
// that lives in another store, a path to a document in either store, and the
// path in a `links` entry. A reference to a store that is not a knowledge
// root stays as written.
// sokf-tests: SOKF_FORMAT_60
// sokf-tests: SOKF_FORMAT_64
// sokf-tests: SOKF_FORMAT_65
// sokf-tests: SOKF_VALIDATION_24
// sokf-tests: CONF-2_AC-3
#[test]
fn every_spelling_but_the_shortest_is_respelled() {
    let body = "Read [the criteria][sokf:fixture:req-cli#acceptance-criteria], [CLI-1][sokf:#cli-1], [the overview][sokf:test/fixture:overview], [this note][sokf:other:note], [the story](/knowledge/req-cli.md#cli-1) and [again](note.md).\n\nA key is written `[sokf:#cli-1]`, as [the\nstory][sokf:#cli-1] is.";
    let tree = two_stores(
        "links:\n  - rel: references\n    to: /knowledge/overview.md\n",
        body,
    );
    let before = errors_on(&tree, false, "/other/note.md");
    for expected in [
        "write `[sokf:#cli-1]` as `[sokf:fixture:#cli-1]`",
        "write `[sokf:test/fixture:overview]` as `[sokf:fixture:overview]`",
        "write `[sokf:other:note]` as `[sokf:note]`",
        "the link refers to the document `/knowledge/req-cli.md` by path. Refer to it by id as `[text][sokf:fixture:req-cli#cli-1]`",
        "the link refers to the document `/other/note.md` by path. Refer to it by id as `[text][sokf:note]`",
        "write the `links` entry `to: /knowledge/overview.md` as `to: fixture:overview`",
    ] {
        assert!(
            before.iter().any(|m| m == expected),
            "{expected}\n{before:#?}"
        );
    }
    let after = errors_on(&tree, true, "/other/note.md");
    assert!(after.is_empty(), "{after:?}");
    let note = tree.read("other/note.md");
    for written in [
        "to: fixture:overview",
        "Read [the criteria][sokf:fixture:req-cli#acceptance-criteria], [CLI-1][sokf:fixture:#cli-1], [the overview][sokf:fixture:overview], [this note][sokf:note], [the story][sokf:fixture:req-cli#cli-1] and [again][sokf:note].",
        "[sokf:fixture:#cli-1]: /knowledge/req-cli.md#cli-1",
        // A label written as code is an example, not a link, and stays as
        // written. A label that a wrapped link carries on its next line is
        // respelled.
        "A key is written `[sokf:#cli-1]`, as [the\nstory][sokf:fixture:#cli-1] is.",
        "[sokf:fixture:overview]: /knowledge/overview.md",
    ] {
        assert!(note.contains(written), "{written}\n{note}");
    }
}

// A reference that uses a store's former identity still resolves, and
// `--fix` respells it with the current identity. A reference to a name that
// is neither a current nor a former identity is a finding, and stays as
// written.
// sokf-tests: SOKF_FORMAT_64
// sokf-tests: SOKF_VALIDATION_24
#[test]
fn a_former_identity_resolves_and_is_respelled() {
    let tree = two_stores(
        "",
        "See [the overview][sokf:legacy:overview], [whole][sokf:test/legacy:overview].",
    );
    tree.write(
        "knowledge/manifest.sokf.yaml",
        "sokf: \"0.8\"\nname: fixture\nscope: test\nrenamed-from: [test/legacy]\ndescription: A clean fixture store.\n",
    );
    assert!(
        errors_on(&tree, false, "/other/note.md")
            .contains(&"write `[sokf:legacy:overview]` as `[sokf:fixture:overview]`".to_string())
    );
    assert_eq!(
        errors_on(&tree, true, "/other/note.md"),
        [] as [std::string::String; 0]
    );
    assert!(
        tree.read("other/note.md")
            .contains("See [the overview][sokf:fixture:overview], [whole][sokf:fixture:overview].")
    );
    let gone = two_stores(
        "links:\n  - rel: references\n    to: nowhere:x\n",
        "See [gone][sokf:nowhere:x].",
    );
    let got = errors_on(&gone, true, "/other/note.md");
    for expected in [
        "`[sokf:nowhere:x]` refers to the store `nowhere`, which is not a knowledge root of this repository",
        "`links` entry `to: nowhere:x` refers to the store `nowhere`, which is not a knowledge root of this repository",
    ] {
        assert!(got.iter().any(|m| m == expected), "{expected}\n{got:#?}");
    }
    assert!(gone.read("other/note.md").contains("[sokf:nowhere:x]"));
}

// When two roots share an identity, current or former, validation reports a
// finding on each root's manifest. A manifest must name its owner in `scope`, and its
// `name` and `renamed-from` entries must be slugs.
// sokf-tests: SOKF_FORMAT_10
// sokf-tests: SOKF_FORMAT_11
// sokf-tests: SOKF_FORMAT_12
// sokf-tests: CLI-4_AC-29
#[test]
fn an_identity_two_roots_hold_is_a_finding_on_each() {
    let tree = two_stores("", "Milk.");
    tree.write(
        "other/manifest.sokf.yaml",
        "sokf: \"0.8\"\nname: other\nscope: test\nrenamed-from: [test/fixture]\n",
    );
    assert_eq!(
        errors_on(&tree, false, "/other/manifest.sokf.yaml"),
        vec![
            "/knowledge also uses the identity `test/fixture`. A store's identity, current or former, must be unique among the roots"
        ]
    );
    assert_eq!(
        errors_on(&tree, false, "/knowledge/manifest.sokf.yaml"),
        vec![
            "/other also uses the identity `test/fixture`. A store's identity, current or former, must be unique among the roots"
        ]
    );
    tree.write(
        "other/manifest.sokf.yaml",
        "sokf: \"0.8\"\nname: Other\nrenamed-from: [other]\n",
    );
    assert_eq!(
        errors_on(&tree, false, "/other/manifest.sokf.yaml"),
        vec![
            "the manifest declares no `scope`. The scope names the store's owner as a slug: lower-case letters and digits joined by single hyphens. The store's identity is `<scope>/<name>`",
            "the manifest's `name` `Other` is not a slug. A slug is lower-case letters and digits joined by single hyphens",
            "the manifest's `renamed-from` entry `other` is not of the form `<scope>/<name>`, where both parts are slugs",
        ]
    );
}

/// `page_including` returns two stores. The store `test/other` holds an
/// asset, a page schema with includes that must match `^/`, and a page that
/// includes `target`.
fn page_including(target: &str) -> TempTree {
    let tree = two_stores("", "Milk.");
    tree.write_schema(
        "other/schemas/data.schema.md",
        "---\ntype: Schema\nid: schema-data\n---\n\n````yaml\nline-limit: 0\nasset-files: /other/data/*.csv\nfrontmatter:\n  type:\n    const: Data\nsections:\n  - heading: Rates\n    level: 1\n    blocks:\n      - kind: prose\n````\n",
        &[(
            "",
            r"---
type: Data
id: data-example
title: Data example
---

# Rates

The daily rates.
",
        )],
    );
    tree.write("other/data/rates.csv", "day,rate\n1,2\n");
    tree.write(
        "other/data/rates.csv.md",
        "---\ntype: Data\nid: rates\nresource: /other/data/rates.csv\n---\n\n# Rates\n\nThe daily rates.\n",
    );
    tree.write_schema(
        "other/schemas/page.schema.md",
        "---\ntype: Schema\nid: schema-page\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Page\nsections:\n  - heading: Page\n    level: 1\n    blocks:\n      - kind: include\n        source-pattern: '^/'\n````\n",
        &[(
            "",
            r"---
type: Page
id: page-example
title: Page example
---

# Page

<!-- sokf:include /other/data/rates.csv -->
<!-- /sokf:include -->
",
        )],
    );
    tree.write(
        "other/page.md",
        &format!(
            "---\ntype: Page\nid: page\n---\n\n# Page\n\n<!-- sokf:include {target} -->\n<!-- /sokf:include -->\n"
        ),
    );
    tree
}

// When a page includes an asset by its sidecar's id, validation matches the
// include's `source-pattern` against the asset's path, so `^/` accepts a
// file and an asset and refuses a document. `--fix` respells an asset's path
// as its id, which still passes the same pattern.
// sokf-tests: EXT-4_AC-1
// sokf-tests: SOKF_VALIDATION_24
#[test]
fn a_path_pattern_reads_an_asset_include_by_its_assets_path() {
    assert_eq!(
        errors_on(&page_including("rates"), true, "/other/page.md"),
        [] as [std::string::String; 0]
    );
    let respelled = page_including("/other/data/rates.csv");
    assert_eq!(
        errors_on(&respelled, true, "/other/page.md"),
        [] as [std::string::String; 0]
    );
    assert!(
        respelled
            .read("other/page.md")
            .contains("<!-- sokf:include rates -->")
    );
    let got = errors_on(&page_including("note"), true, "/other/page.md");
    assert!(
        got.iter().any(|m| m.starts_with(
            "`sokf:include note` names a document; this rule takes what matches `^/`, a file or an asset by its path"
        )),
        "{got:?}"
    );
}

// A `links` entry that names an asset by its path is not canonical, in the
// asset's own store or in another one. The finding gives the id of the
// asset's sidecar, with the shortest store prefix, and `--fix` writes it, after
// which a second run fixes nothing.
// sokf-tests: SOKF_FORMAT_65
// sokf-tests: SOKF_VALIDATION_24
// sokf-tests: FORMAT-2_AC-9
#[test]
fn a_links_entry_to_an_assets_path_is_respelled_as_its_sidecars_id() {
    let tree = page_including("rates");
    tree.write(
        "other/note.md",
        "---\ntype: Note\nid: note\nlinks:\n  - rel: references\n    to: /other/data/rates.csv\n---\n\n# Note\n\nMilk at [the day's rate][sokf:rates].\n",
    );
    let overview = tree.read("knowledge/overview.md").replace(
        "    to: req-cli\n",
        "    to: req-cli\n  - rel: references\n    to: \"/other/data/rates.csv\"\n",
    );
    tree.write(
        "knowledge/overview.md",
        &overview.replace(
            "The CLI requirement is",
            "Milk costs [the day's rate][sokf:other:rates]. The CLI requirement is",
        ),
    );
    for (path, expected) in [
        (
            "/other/note.md",
            "write the `links` entry `to: /other/data/rates.csv` as `to: rates`",
        ),
        (
            "/knowledge/overview.md",
            "write the `links` entry `to: /other/data/rates.csv` as `to: other:rates`",
        ),
    ] {
        // The body's label names the sidecar, whose content is the asset, so
        // it mirrors the entry before the fix as well as after it.
        let before = errors_on(&tree, false, path);
        assert!(
            before.iter().any(|m| m == expected),
            "{expected}\n{before:#?}"
        );
        assert!(
            !before.iter().any(|m| m.contains("mirrors it")),
            "{before:#?}"
        );
    }
    tree.validate(true, CacheMode::Off);
    for path in ["/other/note.md", "/knowledge/overview.md"] {
        let after = errors_on(&tree, false, path);
        assert!(after.is_empty(), "{path}: {after:?}");
    }
    assert!(tree.read("other/note.md").contains("    to: rates\n"));
    assert!(
        tree.read("knowledge/overview.md")
            .contains("    to: other:rates\n")
    );
    let fixed = tree.files();
    tree.validate(true, CacheMode::Off);
    assert_eq!(tree.files(), fixed);

    // With the cache on, a run after a change to the note alone still finds
    // the sidecar's id, and `--fix` writes it.
    let cached = page_including("rates");
    let note = |links: &str| {
        format!(
            "---\ntype: Note\nid: note\n{links}---\n\n# Note\n\nMilk at [the day's rate][sokf:rates].\n"
        )
    };
    cached.write("other/note.md", &note(""));
    cached.validate(true, CacheMode::On);
    cached.write(
        "other/note.md",
        &note("links:\n  - rel: references\n    to: /other/data/rates.csv\n"),
    );
    let found = cached.validate(false, CacheMode::On);
    let on_note: Vec<String> = found
        .errors
        .iter()
        .filter(|f| f.path.as_str() == "/other/note.md")
        .map(|f| said(&f.message))
        .collect();
    assert!(
        on_note
            .iter()
            .any(|m| m == "write the `links` entry `to: /other/data/rates.csv` as `to: rates`"),
        "{on_note:#?}"
    );
    cached.validate(true, CacheMode::On);
    assert!(cached.read("other/note.md").contains("    to: rates\n"));
}

// A body link that `--fix` leaves as a path, such as a link to an asset with
// a fragment or a reference-style link to the sidecar, mirrors the entry as
// well once `--fix` respells the entry as the sidecar's id. When the id is
// one that another document shares, it would resolve to neither, so an entry
// to the asset or to either document keeps its path.
// sokf-tests: SOKF_FORMAT_65
// sokf-tests: SOKF_FORMAT_75
// sokf-tests: FORMAT-2_AC-9
#[test]
fn a_links_entry_to_an_asset_keeps_its_mirror_and_its_target() {
    let note = |links: &str, body: &str| {
        format!("---\ntype: Note\nid: note\nlinks:\n{links}---\n\n# Note\n\n{body}\n")
    };
    let to_asset = "  - rel: references\n    to: /other/data/rates.csv\n";
    // The entry's note quotes a longer path that starts with the asset's, and
    // the fix leaves it as written.
    let quoted = "    note: \"Its sidecar moved to: /other/data/rates.csv.md.\"\n";
    for body in [
        "Milk at [the day's rate](/other/data/rates.csv#row-2).",
        "Milk at [the day's rate][r].\n\n[r]: data/rates.csv.md",
    ] {
        let tree = page_including("rates");
        tree.write("other/note.md", &note(&format!("{to_asset}{quoted}"), body));
        tree.validate(true, CacheMode::Off);
        let got = errors_on(&tree, false, "/other/note.md");
        assert!(!got.iter().any(|m| m.contains("mirrors it")), "{got:#?}");
        let written = tree.read("other/note.md");
        assert!(
            written.contains(&format!("    to: rates\n{quoted}")),
            "{written}"
        );
    }

    let shared = page_including("rates");
    shared.write(
        "other/note.md",
        &note(
            &format!("{to_asset}  - rel: references\n    to: /other/rates.md\n"),
            "Milk.",
        ),
    );
    shared.write(
        "other/rates.md",
        "---\ntype: Note\nid: rates\n---\n\n# Note\n\nMilk.\n",
    );
    shared.validate(true, CacheMode::Off);
    let got = errors_on(&shared, false, "/other/note.md");
    assert!(
        !got.iter().any(|m| m.starts_with("write the `links` entry")),
        "{got:#?}"
    );
    let written = shared.read("other/note.md");
    for path in ["/other/data/rates.csv", "/other/rates.md"] {
        assert!(written.contains(&format!("    to: {path}\n")), "{written}");
    }
}

// A qualified label makes an edge between documents of the two stores. The
// commands accept every form of a reference, including a key alone.
// sokf-tests: CLI-8_AC-9
// sokf-tests: CLI-8_AC-11
#[test]
fn a_qualified_reference_is_an_edge_and_the_commands_read_it() {
    let tree = two_stores("", "See [the overview][sokf:fixture:overview].");
    tree.validate(true, CacheMode::Off);
    let model = sokf_core::load_model(
        &tree.root(),
        &sokf_core::load_config(&tree.root()).unwrap(),
        &sokf_core::Cache::open(&tree.root(), CacheMode::Off),
    )
    .unwrap();
    let graph = sokf_core::graph::build(&model);
    let path = |p: &str| sokf_core::NodeKey::Path(sokf_core::RepoPath::parse(p).unwrap());
    assert!(
        graph
            .edges
            .iter()
            .any(|e| e.from == path("/other/note.md") && e.to == path("/knowledge/overview.md")),
        "{:?}",
        graph.edges
    );
    let found = |reference: &str| {
        sokf_core::locate(&tree.root(), &[reference.into()], false, CacheMode::Off)
            .map(|l| l[0].path.clone())
    };
    let req = tree.dir().join("knowledge/req-cli.md");
    for reference in [
        "req-cli",
        "fixture:req-cli",
        "sokf:fixture:#cli-1",
        "#cli-1_ac-2",
    ] {
        assert_eq!(found(reference).unwrap(), req, "{reference}");
    }
    assert!(found("other:#cli-1").is_err());
    // When a key identifies a document in each of two stores, the error
    // lists each qualified form.
    tree.write_schema(
        "other/schemas/requirement.schema.md",
        &tree.read("knowledge/schemas/requirement.schema.md"),
        &[(
            "",
            r#"---
type: Requirement
id: requirement-example
title: Requirement example
---

# Requirement example

## User Stories

<a id="st-1"></a>ST-1: AS A user, I WANT a click on a file name to open the file in the editor, SO THAT I go from a compiler error to the code in one click.

> A reader needs the rationale to weigh the story.

## Acceptance Criteria

- <a id="st-1_ac-1"></a>ST-1_AC-1 [event]: WHEN a reader clicks a file name, the editor SHALL open the file.
"#,
        )],
    );
    tree.write(
        "other/req-two.md",
        &tree
            .read("knowledge/req-cli.md")
            .replace("id: req-cli", "id: req-two"),
    );
    assert_eq!(
        found("#cli-1").unwrap_err().to_string(),
        "locate: `#cli-1` identifies more than one document: /knowledge/req-cli.md, /other/req-two.md. Write `fixture:#cli-1` or `other:#cli-1`"
    );
    assert_eq!(
        found("other:#cli-1").unwrap(),
        tree.dir().join("other/req-two.md")
    );
}

// A page includes another store's documents and assets as it includes its
// own store's. It includes an asset by its sidecar's qualified id, and
// `--fix` replaces an asset's path with that id. It includes a document by
// its qualified id. The include shows the document's body, with each label
// respelled as this store writes it. An include of a
// document by its path is a finding, and `--fix` does not rewrite it, because
// an include by path shows different text from an include by id.
// sokf-tests: SOKF_FORMAT_64
// sokf-tests: SOKF_FORMAT_85
// sokf-tests: SOKF_FORMAT_88
// sokf-tests: SOKF_VALIDATION_24
#[test]
fn an_include_reaches_another_store_by_its_qualified_id() {
    let tree = TempTree::fixture("clean");
    tree.add_other_store();
    tree.write_schema(
        "other/schemas/note.schema.md",
        "---\ntype: Schema\nid: schema-note\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Note\nsections:\n  - heading: Note\n    level: 1\n    blocks:\n      - kind: prose\n````\n",
        &[(
            "",
            r"---
type: Note
id: note-example
title: Note example
---

# Note

Milk, bread, and the good coffee.
",
        )],
    );
    tree.write_schema(
        "other/schemas/data.schema.md",
        "---\ntype: Schema\nid: schema-data\n---\n\n````yaml\nline-limit: 0\nasset-files: /other/data/*.csv\nfrontmatter:\n  type:\n    const: Data\nsections:\n  - heading: Rates\n    level: 1\n    blocks:\n      - kind: prose\n````\n",
        &[(
            "",
            r"---
type: Data
id: data-example
title: Data example
---

# Rates

The daily rates.
",
        )],
    );
    tree.write(
        "other/note.md",
        "---\ntype: Note\nid: note\n---\n\n# Note\n\nMilk at [the day's rate][sokf:rates], written `[sokf:rates]`.\n\n<!-- sokf:links -->\n\n[sokf:rates]: /other/data/rates.csv\n",
    );
    tree.write("other/data/rates.csv", "day,rate\n1,2\n");
    tree.write(
        "other/data/rates.csv.md",
        "---\ntype: Data\nid: rates\nresource: /other/data/rates.csv\n---\n\n# Rates\n\nThe daily rates.\n",
    );
    tree.write_schema(
        "knowledge/schemas/page.schema.md",
        "---\ntype: Schema\nid: schema-page\ndescription: A page of includes.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Page\nsections:\n  - heading: Page\n    level: 1\n    blocks:\n      - kind: include\n        repeat: true\n````\n",
        &[(
            "",
            r"---
type: Page
id: page-example
title: Page example
---

# Page

<!-- sokf:include other:note -->
<!-- /sokf:include -->
",
        )],
    );
    tree.write(
        "knowledge/page.md",
        "---\ntype: Page\nid: page\n---\n\n# Page\n\n<!-- sokf:include other:note -->\n<!-- /sokf:include -->\n\n<!-- sokf:include /other/data/rates.csv -->\n<!-- /sokf:include -->\n",
    );
    tree.write(
        "knowledge/page-path.md",
        "---\ntype: Page\nid: page-path\n---\n\n# Page\n\n<!-- sokf:include /other/note.md -->\n<!-- /sokf:include -->\n",
    );
    let report = tree.validate(true, CacheMode::Off);
    let on = |file: &str| -> Vec<String> {
        report
            .errors
            .iter()
            .filter(|f| f.path.as_str() == format!("/knowledge/{file}"))
            .map(sokf_core::report_message)
            .collect()
    };
    assert!(
        on("page.schema.md").is_empty(),
        "{:?}",
        on("page.schema.md")
    );
    let page = tree.read("knowledge/page.md");
    assert!(
        page.contains("<!-- sokf:include other:rates -->\n\n```csv\nday,rate\n1,2\n```"),
        "{page}"
    );
    assert!(
        page.contains("Milk at [the day's rate][sokf:other:rates], written `[sokf:rates]`."),
        "{page}"
    );
    assert!(
        page.contains("[sokf:other:rates]: /other/data/rates.csv"),
        "{page}"
    );
    assert_eq!(
        on("page-path.md"),
        vec![
            "`sokf:include /other/note.md` refers to a document by path. Include its body by id as `sokf:include other:note`, or show its source in a code block (SOKF_FORMAT_88)"
        ]
    );
    assert!(
        tree.read("knowledge/page-path.md")
            .contains("<!-- sokf:include /other/note.md -->")
    );
    assert!(
        tree.validate(false, CacheMode::Off)
            .errors
            .iter()
            .all(|f| f.path.as_str() != "/knowledge/page.md")
    );
}

// `--fix` respells a reference whatever form it is written in: a quoted
// `to`, a path with a fragment, and a path between `<` and `>`. When the
// fragment of a path is the key's text, `--fix` writes the fragment as the
// key's slug. Validation reports a link that takes its path from a reference
// definition, and an inline link with a title, each with a message that
// leaves the repair to the writer, because a link by label can't keep the
// title. `--fix` leaves those links and the definition block as they are. A
// second `--fix` rewrites nothing.
// sokf-tests: SOKF_VALIDATION_24
// sokf-tests: SOKF_VALIDATION_67
// sokf-tests: SOKF_VALIDATION_32
// sokf-tests: SOKF_VALIDATION_37
#[test]
fn fix_respells_what_is_written_and_nothing_else() {
    let tree = two_stores(
        "links:\n  - rel: references\n    to: \"/knowledge/overview.md\"\nsources:\n  - id: fn\n    resource: /knowledge/overview.md\n",
        "The [overview](/knowledge/overview.md \"Overview\"), [the spec](</knowledge/req-cli.md> 'The spec'), [the story](/knowledge/req-cli.md#CLI-1), [again](</knowledge/req-cli.md#cli-1>) and [the req][d].[^fn] ![Not an image](/knowledge/overview.md)\n\n[d]: /knowledge/req-cli.md\n\n[^fn]: Read [the\n    overview](/knowledge/overview.md).",
    );
    let before = errors_on(&tree, false, "/other/note.md");
    assert!(
        before.iter().any(|m| m
            == "the link refers to the document `/knowledge/req-cli.md` by path. Refer to it by id as `[text][sokf:fixture:req-cli#cli-1]`"),
        "{before:#?}"
    );
    let after = errors_on(&tree, true, "/other/note.md");
    for expected in [
        "the link refers to the document `/knowledge/req-cli.md` by path. Refer to it by id as `[text][sokf:fixture:req-cli]`, by hand, because `--fix` rewrites only an inline link whose target lies on one line",
        "the link refers to the document `/knowledge/overview.md` by path. Refer to it by id as `[text][sokf:fixture:overview]`, by hand, because `--fix` would drop the link's title",
        "the link refers to the document `/knowledge/req-cli.md` by path. Refer to it by id as `[text][sokf:fixture:req-cli]`, by hand, because `--fix` would drop the link's title",
    ] {
        assert!(
            after.iter().any(|m| m == expected),
            "{expected}\n{after:#?}"
        );
    }
    let note = tree.read("other/note.md");
    for written in [
        "    to: fixture:overview\n",
        // An image that points to a document is not an image of an asset,
        // and keeps its path.
        // A link with a title keeps it, and so stays as written.
        "The [overview](/knowledge/overview.md \"Overview\"), [the spec](</knowledge/req-cli.md> 'The spec'), [the story][sokf:fixture:req-cli#cli-1], [again][sokf:fixture:req-cli#cli-1] and [the req][d].[^fn] ![Not an image](/knowledge/overview.md)",
        // A link inside a footnote, which is not a unit of any block, is
        // respelled even when it wraps onto its next line.
        "[^fn]: Read [the\n    overview][sokf:fixture:overview].",
        "[sokf:fixture:overview]: /knowledge/overview.md\n[sokf:fixture:req-cli#cli-1]: /knowledge/req-cli.md#cli-1\n",
    ] {
        assert!(note.contains(written), "{written}\n{note}");
    }
    assert!(!note.contains("[sokf:fixture:req-cli]:"), "{note}");
    // The link that `--fix` leaves draws no line of fixable findings
    // (CLI-4_AC-30).
    assert_eq!(
        sokf_core::report_fixable_line(&tree.validate(false, CacheMode::Off), false),
        None
    );
    assert_eq!(
        tree.validate(true, CacheMode::Off).fixes,
        [] as [sokf_core::FixOp; 0]
    );
}

// A link by path, absolute or relative, whose fragment names no key,
// heading, or kept anchor of its target draws the finding of a broken
// fragment, which names the fragment and the target's path from the
// repository root, in place of the finding of a link by path, which `--fix`
// can't repair while the fragment is broken. `--fix` leaves both links as
// they are, and fixes nothing.
// sokf-tests: SOKF_FORMAT_71
#[test]
fn a_broken_fragment_of_a_path_is_reported() {
    let body = "See [the main part](/knowledge/req-cli.md#the-_main_-part) and [again](../knowledge/req-cli.md#nowhere).";
    let tree = two_stores("", body);
    let findings = |fix: bool| {
        let mut got: Vec<(String, String)> = tree
            .validate(fix, CacheMode::Off)
            .errors
            .iter()
            .filter(|f| f.path.as_str() == "/other/note.md")
            .map(|f| (f.criterion.clone(), said(&f.message)))
            .collect();
        got.sort();
        got
    };
    let expected = [
        (
            "SOKF_FORMAT_71".to_string(),
            "the link refers to the fragment `#nowhere` of `/knowledge/req-cli.md`, which is neither a captured key nor a heading".to_string(),
        ),
        (
            "SOKF_FORMAT_71".to_string(),
            "the link refers to the fragment `#the-_main_-part` of `/knowledge/req-cli.md`, which is neither a captured key nor a heading".to_string(),
        ),
    ];
    assert_eq!(findings(false), expected);
    assert_eq!(findings(true), expected);
    assert!(tree.read("other/note.md").contains(body));
    assert_eq!(
        tree.validate(true, CacheMode::Off).fixes,
        [] as [sokf_core::FixOp; 0]
    );
}

// A link by path to a document whose id another document shares draws the
// finding of a duplicate id, after the target's path from the repository
// root, in place of the finding of a link by path.
// sokf-tests: SOKF_FORMAT_61
#[test]
fn a_path_to_a_duplicate_id_is_reported() {
    let tree = two_stores("", "See [the story](/knowledge/req-cli.md).");
    tree.write(
        "knowledge/req-cli-copy.md",
        &tree.read("knowledge/req-cli.md"),
    );
    let got: Vec<(String, String)> = tree
        .validate(false, CacheMode::Off)
        .errors
        .iter()
        .filter(|f| f.path.as_str() == "/other/note.md")
        .map(|f| (f.criterion.clone(), said(&f.message)))
        .collect();
    assert_eq!(
        got,
        [(
            "SOKF_FORMAT_61".to_string(),
            "the link refers to `/knowledge/req-cli.md`: more than one document has the id in `[sokf:fixture:req-cli]`".to_string(),
        )]
    );
}

// tramlines-md reads the destination of a link from its last `](`, which can
// lie inside a title, and `--fix` replaces a destination wherever it lies on
// the link's lines. So `--fix` leaves a link whose title holds `](`, a link
// that shares its line with such a link, whatever its target, and a link
// whose path holds an escape, each with a finding that leaves the rewrite to
// the writer. It also leaves a link whose destination appears on its line
// outside any link, and still rewrites a link on a line of its own.
// sokf-tests: SOKF_VALIDATION_67
#[test]
fn fix_keeps_a_title_that_holds_a_link() {
    let lines = [
        "A [one](/knowledge/req-cli.md \"see [x](/knowledge/req-cli.md)\").",
        "B [two](/knowledge/req-cli.md) and [three](/knowledge/overview.md \"x [y](/knowledge/req-cli.md)\").",
        "C [four](/knowledge/req\\-cli.md).",
        "E [six](/knowledge/req-cli.md) and [z](//cdn.example.com/x \"see ](/knowledge/req-cli.md)\").",
        "F [seven](/knowledge/req-cli.md) and \\[d](/knowledge/req-cli.md) <span title=\"](/knowledge/req-cli.md)\">h</span>.",
    ];
    let body = format!("{}\n\nD [five](/knowledge/req-cli.md).", lines.join("\n\n"));
    let tree = two_stores("", &body);
    let unread = |doc: &str| {
        format!(
            "the link refers to the document `{doc}` by path. Refer to it by id as `[text][sokf:fixture:{}]`, by hand, because `--fix` can't be sure to rewrite only the link's destination on its line",
            doc.trim_start_matches("/knowledge/")
                .trim_end_matches(".md")
        )
    };
    let before = errors_on(&tree, false, "/other/note.md");
    for expected in [
        unread("/knowledge/req-cli.md"),
        unread("/knowledge/overview.md"),
    ] {
        assert!(before.contains(&expected), "{expected}\n{before:#?}");
    }
    assert_eq!(
        before
            .iter()
            .filter(|m| m.contains("can't be sure"))
            .count(),
        5,
        "{before:#?}"
    );
    tree.validate(true, CacheMode::Off);
    let note = tree.read("other/note.md");
    for line in lines {
        assert!(note.contains(line), "{line}\n{note}");
    }
    assert!(note.contains("D [five][sokf:fixture:req-cli]."), "{note}");
    assert_eq!(
        tree.validate(true, CacheMode::Off).fixes,
        [] as [sokf_core::FixOp; 0]
    );
}
