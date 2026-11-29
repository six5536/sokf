//! These tests check what the check of a schema reports: each example file
//! at its states, without the repository, at the example's lines; the
//! headings of the guidance; the line of an example that a finding on a
//! document quotes; the anchors that `--fix` writes in an example; and the
//! checks that a change to an example runs again with the cache on. They
//! also check the example of a format that its own pattern refuses, an
//! example or guidance on a part of a schema, the lower bound of a guarded
//! rule, and the keys that a format declares.

use common::{
    TempTree, age, error_lines,
    incremental::{edit, run},
    lined, on, reported,
};
use sokf_core::CacheMode;

use crate::common;

const FORMAT_EXAMPLE_SCHEMA: &str = r"---
type: Schema
id: schema-badexample
description: A format refuses the example that it declares.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: BadExample
formats:
  shout:
    pattern: '^[A-Z ]+$'
    example: not upper case
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
````
";

/// The example of `FORMAT_EXAMPLE_SCHEMA`.
const FORMAT_EXAMPLE_EXAMPLES: crate::common::Examples = &[(
    "",
    r"---
type: BadExample
id: badexample-example
title: Badexample example
---

# Badexample example

A paragraph.
",
)];

// A format's `example` is text of the shape that the format demands, so the
// example must pass the format's own pattern, while the example file of the
// schema passes the schema.
#[test]
fn a_format_example_its_own_pattern_refuses_is_reported() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/badexample.schema.md",
        FORMAT_EXAMPLE_SCHEMA,
        FORMAT_EXAMPLE_EXAMPLES,
    );
    let report = tree.validate(false, CacheMode::Off);
    let messages: Vec<String> = on(&report.errors, "badexample.schema.md")
        .chain(on(&report.errors, "badexample.example.md"))
        .map(reported)
        .collect();
    assert_eq!(
        messages,
        vec![
            "14: the example `not upper case` of format `shout` does not match `^[A-Z ]+$` (TL_65)"
        ]
    );
}

// A schema shows its parts through its example files alone, so the grammar
// refuses an `example` on a section, and sokf's own `links` rule takes no
// `guidance`.
#[test]
fn an_example_or_guidance_on_a_part_of_a_schema_is_refused() {
    let tree = TempTree::fixture("clean");
    for (schema, want) in [
        (
            KEYED_SCHEMA.replace(
                "    level: 1\n",
                "    level: 1\n    example: Keyed example\n",
            ),
            "20: unknown key `example` in `section` (TL_12)",
        ),
        (
            KEYED_SCHEMA.replace(
                "frontmatter:\n",
                "links:\n  - rel: relates-to\n    min: 0\n    guidance: A note that this one depends on.\nfrontmatter:\n",
            ),
            "17: unknown key `guidance` in `link` (TL_12)",
        ),
    ] {
        assert_ne!(schema, KEYED_SCHEMA);
        tree.write_schema("knowledge/schemas/keyed.schema.md", &schema, KEYED_EXAMPLES);
        let messages: Vec<String> = on(
            &tree.validate(false, CacheMode::Off).errors,
            "keyed.schema.md",
        )
        .map(reported)
        .collect();
        assert_eq!(messages, [want]);
    }
}

const UNBOUNDED_SCHEMA: &str = r"---
type: Schema
id: schema-unbounded
description: One guard states its lower bound and one leaves it out.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Unbounded
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: bullet-list
        rules:
          - select-pattern: '^NOTE: '
            rule-id: note
            min: 0
            max: { hard: 3, when-at-limit: 'Fold the rest into the code.' }
          - select-pattern: '^TODO: '
            rule-id: todo
            max: { hard: 0, when-at-limit: 'Finish the work that the line names, and remove the line.' }
      - kind: code
        lang: text
        each:
          lines:
            - pattern: '.+'
````
";

// A guard says which units a rule governs, not that there is one of them,
// so a guarded rule must state for itself whether it demands any. A rule
// with no guard keeps its default `min` of one, and the line rule here
// relies on that default.
#[test]
fn a_guarded_rule_states_its_own_lower_bound() {
    let tree = TempTree::fixture("clean");
    tree.write("knowledge/schemas/unbounded.schema.md", UNBOUNDED_SCHEMA);
    let messages: Vec<String> = on(
        &tree.validate(false, CacheMode::Off).errors,
        "unbounded.schema.md",
    )
    .map(reported)
    .collect();
    assert_eq!(
        messages,
        vec![
            "22: a guarded rule states no `min`; write `min: 0`, which demands no unit, or a number (TLMD_92)",
        ]
    );
}

const KEYED_SCHEMA: &str = r"---
type: Schema
id: schema-keyed
description: The criteria use a format whose pattern lets the key be left out.
---

````yaml
line-limit: 0
formats:
  criterion:
    key: id
    pattern: '^(?:(?P<id>[A-Z]+-\d+_AC-\d+): )?.+$'
    example: 'EX-1_AC-1: the system SHALL do one thing'
frontmatter:
  type:
    const: Keyed
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: bullet-list
        each:
          format: criterion
      - kind: numbered-list
        optional: true
        each:
          format: criterion
          key-optional: true
````
";

/// The example of `KEYED_SCHEMA`.
const KEYED_EXAMPLES: crate::common::Examples = &[(
    "",
    r#"---
type: Keyed
id: keyed-example
title: Keyed example
---

# Keyed example

- <a id="ex-1_ac-1"></a>EX-1_AC-1: the system SHALL do one thing
"#,
)];

#[test]
fn a_key_a_format_declares_is_captured_or_reported() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/keyed.schema.md",
        KEYED_SCHEMA,
        KEYED_EXAMPLES,
    );
    tree.write(
        "knowledge/keyed-a.md",
        "---\ntype: Keyed\nid: keyed-a\ntitle: Alpha\n---\n\n# Alpha\n\n- EX-1_AC-1: the system SHALL do one thing\n- the system SHALL do a second thing\n- EX-1-AC-3: the system SHALL do a third thing\n\n1. the system SHALL be waived\n",
    );
    let messages: Vec<String> = on(&tree.validate(false, CacheMode::Off).errors, "keyed-a.md")
        .map(lined)
        .collect();
    assert_eq!(
        messages,
        vec![
            "10: `the system SHALL do a second thing` carries no key: the format `criterion` captures `id`",
            "11: `EX-1-AC-3: the system SHALL do a third thing` carries no key: the format `criterion` captures `id`",
        ],
        "the list that waives its key produces no error"
    );
}

#[test]
fn key_optional_without_a_key_is_refused() {
    let tree = TempTree::fixture("clean");
    tree.write(
        "knowledge/schemas/loose.schema.md",
        "---\ntype: Schema\nid: schema-loose\ndescription: The list waives a key that no format declares.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Loose\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: bullet-list\n        each:\n          key-optional: true\n````\n",
    );
    let messages: Vec<String> = on(
        &tree.validate(false, CacheMode::Off).errors,
        "loose.schema.md",
    )
    .map(reported)
    .collect();
    assert_eq!(
        messages,
        vec!["18: `key-optional` without a `key` or a `format` that declares one (TL_47)"]
    );
}

/// `NOTE` is a schema of notes whose items carry keys, whose `source` names
/// a file of the repository, which link the documents that they read, and
/// whose outcome only a done note has. `GUIDANCE` stands for the Markdown
/// after its fence.
const NOTE: &str = "---\ntype: Schema\nid: schema-note\ndescription: A note with numbered points.\n---\n\n````yaml\nline-limit: 0\nlifecycle:\n  - { key: state, states: [draft, done] }\nfrontmatter:\n  type:\n    const: Note\n  source:\n    format: repo-path\ntypes:\n  point-id: 'N-[0-9]+'\nlinks:\n  - rel: references\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: bullet-list\n        each:\n          template: '${id:point-id}: ${}.'\n          key: id\n  - heading: Outcome\n    level: 2\n    only: { state: done }\n    blocks:\n      - kind: prose\n````\nGUIDANCE";

/// `GUIDED` is guidance whose headings name the sections of `NOTE`.
const GUIDED: &str = "\nA note keeps one point to an item.\n\n# ${title}\n\nEach point is a fact that the note's reader checks.\n\n## Outcome\n\nThe outcome says what became of the points.\n";

/// `DRAFT` is the example of `NOTE` at `state: draft`. Its `source` and its
/// link name a file and a document of another project.
const DRAFT: &str = "---\ntype: Note\nid: note-example\ntitle: Kettle\nstate: draft\nsource: /elsewhere/kettle.txt\nlinks:\n  - rel: references\n    to: spec-elsewhere\n---\n\n# Kettle\n\n- <a id=\"n-1\"></a>N-1: The kettle leaks at the handle.\n";

/// `DONE` is the example of `NOTE` at `state: done`.
const DONE: &str = "---\ntype: Note\nid: note-done-example\ntitle: Kettle\nstate: done\nsource: /elsewhere/kettle.txt\nlinks:\n  - rel: references\n    to: spec-elsewhere\n---\n\n# Kettle\n\n- <a id=\"n-1\"></a>N-1: The kettle leaks at the handle.\n\n## Outcome\n\nThe shop replaced the kettle.\n";

/// `DOC` is a note of the store whose point breaks its rule.
const DOC: &str = "---\ntype: Note\nid: note-toaster\ntitle: Toaster\nstate: draft\nsource: /knowledge/schemas/note.schema.md\nlinks:\n  - rel: references\n    to: note-toaster\n---\n\n# Toaster\n\n- The toaster burns the bread.\n";

const SCHEMA: &str = "knowledge/schemas/note.schema.md";
const DRAFT_PATH: &str = "knowledge/schemas/note.draft.example.md";
const DONE_PATH: &str = "knowledge/schemas/note.done.example.md";

/// `tree` returns the clean fixture with `NOTE`, the guidance `guidance`,
/// and its two examples.
fn tree(guidance: &str) -> TempTree {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        SCHEMA,
        &NOTE.replace("GUIDANCE", guidance),
        &[("draft", DRAFT), ("done", DONE)],
    );
    tree
}

/// `errors_at` returns the errors of a run without the cache on the files
/// whose paths begin with `/<prefix>`, as `path:line: message`.
fn errors_at(tree: &TempTree, prefix: &str) -> Vec<String> {
    error_lines(&tree.validate(false, CacheMode::Off))
        .into_iter()
        .filter(|e| e.starts_with(&format!("/{prefix}")))
        .collect()
}

// An example whose `source` and links name what the repository lacks passes
// its schema, while a line that breaks its rule, a link that the schema
// requires, and a combination of states that no example has are each
// reported where they lie, and a line of the example that passes stands in
// the finding as the line to write.
// sokf-tests: EXT-1_AC-3
// sokf-tests: EXT-1_AC-6
// sokf-tests: EXT-1_AC-7
#[test]
fn an_example_is_checked_at_its_states_without_the_repository() {
    let tree = tree(GUIDED);
    assert_eq!(
        errors_at(&tree, "knowledge/schemas/note"),
        Vec::<String>::new()
    );
    tree.write(
        DONE_PATH,
        &DONE
            .replace("- <a id=\"n-1\"></a>N-1: The kettle", "- The kettle")
            .replace("links:\n  - rel: references\n    to: spec-elsewhere\n", ""),
    );
    assert_eq!(
        errors_at(&tree, "knowledge/schemas/note"),
        [
            "/knowledge/schemas/note.done.example.md:None: `links` needs at least 1 `references` entry, but it has 0 (schema schema-note, link `references`)",
            "/knowledge/schemas/note.done.example.md:Some(11): `The kettle leaks at the handle.` fails at column 1: expected a `point-id` (`N-[0-9]+`), found `The kettle leaks at the…`; an item of this kind reads `N-1: The kettle leaks at the handle.` (schema schema-note, section \"<title>\" block 1)",
        ]
    );
    std::fs::remove_file(tree.dir().join(DRAFT_PATH)).unwrap();
    assert!(
        errors_at(&tree, SCHEMA).contains(
            &"/knowledge/schemas/note.schema.md:Some(9): no example has the states `state=draft`"
                .to_string()
        ),
        "{:?}",
        errors_at(&tree, SCHEMA)
    );
}

// A finding on a document of the type quotes the line that the rule took in
// the example at the document's states, and quotes nothing where no example
// passes.
// sokf-tests: SOKF_VALIDATION_10
#[test]
fn a_finding_on_a_document_quotes_the_line_of_an_example() {
    let tree = tree(GUIDED);
    tree.write("knowledge/note-toaster.md", DOC);
    let quoted = "/knowledge/note-toaster.md:Some(14): `The toaster burns the bread.` fails at column 1: expected a `point-id` (`N-[0-9]+`), found `The toaster burns the b…`; an item of this kind reads `N-1: The kettle leaks at the handle.` (schema schema-note, section \"<title>\" block 1)";
    let found = errors_at(&tree, "knowledge/note-toaster");
    assert!(found.contains(&quoted.to_string()), "{found:?}");
    for (path, example) in [(DRAFT_PATH, DRAFT), (DONE_PATH, DONE)] {
        tree.write(path, &example.replace("N-1: The kettle", "The kettle"));
    }
    let bare = quoted.replace(
        "; an item of this kind reads `N-1: The kettle leaks at the handle.`",
        "",
    );
    let found = errors_at(&tree, "knowledge/note-toaster");
    assert!(found.contains(&bare), "{found:?}");
}

// The headings of the guidance are held to the schema's sections at their
// lines in the Schema document, and a schema without guidance draws no
// finding about it.
// sokf-tests: EXT-1_AC-8
// sokf-tests: EXT-1_AC-9
#[test]
fn the_guidance_follows_the_sections_where_the_schema_has_some() {
    let renamed = tree(&GUIDED.replace("## Outcome", "## Result"));
    assert_eq!(
        errors_at(&renamed, SCHEMA),
        [
            "/knowledge/schemas/note.schema.md:Some(41): heading `## Result` names no section of the schema",
            "/knowledge/schemas/note.schema.md:Some(43): no heading names the section `## Outcome`",
        ]
    );
    for guidance in ["", "\n\n"] {
        let bare = tree(guidance);
        assert_eq!(
            errors_at(&bare, SCHEMA),
            Vec::<String>::new(),
            "{guidance:?}"
        );
    }
}

// `--fix` writes the anchor that an example's key lacks, and leaves every
// other byte of the example, its link to a document of another project
// among them, as it is, whether the run takes the schema from the cache or
// reads the whole tree.
// sokf-tests: EXT-1_AC-10
#[test]
fn the_fix_writes_an_examples_anchors_and_nothing_else() {
    for mode in [CacheMode::Off, CacheMode::On] {
        let tree = tree(GUIDED);
        if mode == CacheMode::On {
            // The store then holds the schema's output before the anchor goes.
            age(tree.dir(), 10);
            let _ = tree.validate(false, mode);
        }
        let bare = DONE.replace("<a id=\"n-1\"></a>", "");
        tree.write(DONE_PATH, &bare);
        let missing: Vec<String> = error_lines(&tree.validate_all(false, mode))
            .into_iter()
            .filter(|e| e.starts_with("/knowledge/schemas/note"))
            .collect();
        assert_eq!(
            missing,
            [
                "/knowledge/schemas/note.done.example.md:Some(14): key `N-1` has no anchor `<a id=\"n-1\"></a>`"
            ],
            "{mode:?}"
        );
        let first = tree.validate(true, mode);
        assert_eq!(tree.read(DONE_PATH), DONE, "{mode:?}");
        assert!(
            first.fixes.iter().any(|op| matches!(
                op,
                sokf_core::FixOp::Rewrote { path }
                    if path.as_str() == "/knowledge/schemas/note.done.example.md"
            )),
            "{mode:?}: {:?}",
            first.fixes
        );
        let second = tree.validate(true, mode);
        assert!(second.fixes.is_empty(), "{mode:?}: {:?}", second.fixes);
        assert_eq!(tree.read(DRAFT_PATH), DRAFT, "{mode:?}");
    }
}

// With the cache on, a change to the text of an example checks its schema
// and each document of its type again, and a change to the guidance checks
// the schema again.
// sokf-tests: CACHE-1_AC-102
#[test]
fn a_change_to_an_example_checks_its_schema_and_its_documents_again() {
    let tree = tree(GUIDED);
    tree.write("knowledge/note-toaster.md", DOC);
    age(tree.dir(), 10);
    let _ = run(&tree);
    let (dirty, full, _, _) = run(&tree);
    assert!(!full && dirty.is_empty(), "{dirty:?}");
    edit(
        &tree,
        DRAFT_PATH,
        &DRAFT.replace("leaks at the handle", "leaks"),
    );
    let (dirty, full, lines, _) = run(&tree);
    assert!(!full);
    assert!(
        dirty.contains("/knowledge/schemas/note.schema.md")
            && dirty.contains("/knowledge/note-toaster.md"),
        "{dirty:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("reads `N-1: The kettle leaks.`")),
        "{lines:?}"
    );
    edit(
        &tree,
        SCHEMA,
        &NOTE.replace("GUIDANCE", &GUIDED.replace("## Outcome", "## Result")),
    );
    let (dirty, _, lines, _) = run(&tree);
    assert!(
        dirty.contains("/knowledge/schemas/note.schema.md"),
        "{dirty:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("heading `## Result` names no section")),
        "{lines:?}"
    );
}
