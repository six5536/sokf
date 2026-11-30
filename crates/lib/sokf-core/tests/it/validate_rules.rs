//! These tests check the rules that a schema applies to a document's units
//! (bound text, shapes, guarded rules, and lines), and that each finding
//! identifies the rule it came from.

use common::{TempTree, json, lined, on, reported, said};
use sokf_core::CacheMode;

use crate::common;

const MEMO_SCHEMA: &str = "---\ntype: Schema\nid: schema-memo\ndescription: A memo.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Memo\n  description:\n    optional: true\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: prose\n        max: { hard: 1, when-at-limit: 'Write only the description.' }\n        each: { text: { from: description } }\n      - kind: blockquote\n        max: { hard: 1, when-at-limit: 'Write only the title.' }\n        each: { text: { from: title } }\n      - kind: bullet-list\n        sequence:\n          - text: DONE\n          - text: { from: title }\n      - kind: numbered-list\n        each: { text: STEP }\n````\n";

/// The example of `MEMO_SCHEMA`.
const MEMO_EXAMPLES: crate::common::Examples = &[(
    "",
    r"---
type: Memo
id: memo-example
title: Memo example
description: The move rewrites both indexes.
---

# Memo example

The move rewrites both indexes.

> Memo example

- DONE
- Memo example

1. STEP
",
)];

// sokf-tests: CLI-4_AC-4
#[test]
fn bound_text_is_checked_against_the_frontmatter_and_fix_rewrites_it() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/memo.schema.md",
        MEMO_SCHEMA,
        MEMO_EXAMPLES,
    );
    tree.write(
        "knowledge/memo-a.md",
        "---\ntype: Memo\nid: memo-a\ntitle: Alpha\ndescription: >\n  One line that\n  wraps in the file.\n---\n\n# Alpha\n\nOld text that\nalso wraps.\n\n> Wrong\n\n- done\n- Alpha\n\n1. step one\n   continued\n2. STEP\n",
    );
    tree.write(
        "knowledge/memo-b.md",
        "---\ntype: Memo\nid: memo-b\ntitle: Beta\n---\n\n# Beta\n\nNo description above.\n\n> Beta\n\n- DONE\n- Beta\n\n1. STEP\n",
    );
    let report = tree.validate(false, CacheMode::Off);
    let messages: Vec<String> = report
        .errors
        .iter()
        .filter(|f| f.path.file_name() != "index.md")
        .map(|f| format!("{}: {}", f.path.relative(), said(&f.message)))
        .collect();
    assert_eq!(
        messages,
        vec![
            "knowledge/memo-a.md: `Old text that also wraps.` must equal the frontmatter `description`: `One line that wraps in the file.`",
            "knowledge/memo-a.md: `Wrong` must equal the frontmatter `title`: `Alpha`",
            "knowledge/memo-a.md: `done` must read `DONE`",
            "knowledge/memo-a.md: `step one continued` must read `STEP`",
            "knowledge/memo-b.md: `No description above.` is bound to the frontmatter `description`, which is absent",
        ],
        "{}",
        json(&report)
    );
    let fixed = tree.validate(true, CacheMode::Off);
    assert_eq!(
        tree.read("knowledge/memo-a.md"),
        "---\ntype: Memo\nid: memo-a\ntitle: Alpha\ndescription: >\n  One line that\n  wraps in the file.\n---\n\n# Alpha\n\nOne line that wraps in the file.\n\n> Alpha\n\n- DONE\n- Alpha\n\n1. STEP\n2. STEP\n"
    );
    // The fix doesn't repair text bound to an absent key. The finding stays.
    let left: Vec<&str> = fixed
        .errors
        .iter()
        .filter(|f| f.path.file_name() != "index.md")
        .map(|f| f.message.as_str())
        .collect();
    assert_eq!(left.len(), 1, "{}", json(&fixed));
    assert!(left[0].contains("which is absent"));
    let again = tree.validate(true, CacheMode::Off);
    assert!(again.fixes.is_empty(), "{}", json(&again));
}

// A memo with its heading alone lacks all four blocks, which share the line
// of the heading. They follow the schema's order, not that of their kinds'
// names, and a warm run, which reads them from the store, keeps it.
// sokf-tests: CLI-4_AC-119
// sokf-tests: CACHE_P-1
#[test]
fn the_missing_blocks_of_a_section_follow_the_schema() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/memo.schema.md",
        MEMO_SCHEMA,
        MEMO_EXAMPLES,
    );
    tree.write(
        "knowledge/memo-empty.md",
        "---\ntype: Memo\nid: memo-empty\ntitle: Empty\n---\n\n# Empty\n",
    );
    let _ = std::fs::remove_dir_all(tree.dir().join(".sokf/cache"));
    common::age(tree.dir(), 10);
    let blocks = |mode| -> Vec<String> {
        on(&tree.validate(false, mode).errors, "memo-empty.md")
            .map(reported)
            .collect()
    };
    let cold = blocks(CacheMode::Off);
    let expected: Vec<String> = ["prose", "blockquote", "bullet-list", "numbered-list"]
        .iter()
        .zip(1..)
        .map(|(kind, n)| {
            format!(
                "7: expected a {kind} block (schema schema-memo, section \"<title>\" block {n}) (TLMD_152)"
            )
        })
        .collect();
    assert_eq!(cold, expected);
    assert_eq!(blocks(CacheMode::On), cold);
    // The second warm run reads the memo's findings from the store.
    assert_eq!(blocks(CacheMode::On), cold);
}

#[test]
fn text_is_refused_beside_a_pattern_and_on_a_row() {
    let tree = TempTree::fixture("clean");
    tree.write(
        "knowledge/schemas/bad.schema.md",
        "---\ntype: Schema\nid: schema-bad\ndescription: Bad.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Bad\nsections:\n  - heading: A\n    level: 1\n    blocks:\n      - kind: prose\n        each: { text: A, pattern: '^A$' }\n      - kind: table\n        columns: [X]\n        each: { text: A }\n````\n",
    );
    let report = tree.validate(false, CacheMode::Off);
    let messages: Vec<&str> = report
        .errors
        .iter()
        .filter(|f| f.path.relative() == "knowledge/schemas/bad.schema.md")
        .map(|f| f.message.as_str())
        .collect();
    assert!(
        messages
            .iter()
            .any(|m| m.contains("`text` and `pattern` beside each other: a rule has one shape")),
        "{}",
        json(&report)
    );
    assert!(
        messages
            .iter()
            .any(|m| m
                .contains("`text` applies to a paragraph, an item or a line, not a `table` block")),
        "{}",
        json(&report)
    );
}

const DIAGRAM_SCHEMA: &str = r#"---
type: Schema
id: schema-diagram
description: A diagram, with a section for each node and a list of notes.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Diagram
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: code
        lang: mermaid
        rule-id: nodes
        each:
          lines:
            - text: flowchart LR
            - select-pattern: '^[a-z][a-z0-9]*\['
              rule-id: node
              min: 2
              max: { hard: 3, when-at-limit: 'Split the diagram in two.' }
              pattern: '^(?P<k>[a-z][a-z0-9]*)\['
              key: k
            - select-pattern: '\-\->'
              min: 1
              pattern: '\-\->\|"'
      - kind: bullet-list
        optional: true
        rules:
          - select-pattern: '^NOTE: '
            min: 0
            pattern: '\.$'
  - heading: { pattern: '^Node: (?P<k>[a-z][a-z0-9]*)$', key: k }
    level: 2
    repeat: true
    for-each-key-of: nodes
    blocks: []
````
"#;

/// The example of `DIAGRAM_SCHEMA`.
const DIAGRAM_EXAMPLES: crate::common::Examples = &[(
    "",
    r#"---
type: Diagram
id: diagram-example
title: Diagram example
---

# Diagram example

```mermaid
flowchart LR
  one["One"]
  two["Two"]
  one -->|"calls"| two
```

- NOTE: One.

## <a id="one"></a>Node: one

## <a id="two"></a>Node: two
"#,
)];

// sokf-tests: CLI-11_AC-1
#[test]
fn guarded_rules_govern_lines_and_units() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/diagram.schema.md",
        DIAGRAM_SCHEMA,
        DIAGRAM_EXAMPLES,
    );
    tree.write(
        "knowledge/diagram-bad.md",
        "---\ntype: Diagram\nid: diagram-bad\ntitle: Bad\n---\n\n# Bad\n\n```mermaid\nflowchart LR\n    one[\"One\"]\n    two[\"Two\"]\n    three[\"Three\"]\n    four[\"Four\"]\n    one --> two\n```\n\n- NOTE: no period\n- plain\n\n## Node: one\n\n## Node: two\n\n## Node: three\n",
    );
    let report = tree.validate(false, CacheMode::Off);
    let messages: Vec<String> = on(&report.errors, "diagram-bad.md").map(lined).collect();
    assert_eq!(
        messages,
        vec![
            "14: the lines matching `^[a-z][a-z0-9]*\\[`: at most 3 are allowed; there are 4. When at the limit: Split the diagram in two.",
            "14: no `/^Node: (?P<k>[a-z][a-z0-9]*)$/` section for key `four`",
            "15: `one --> two` does not match `\\-\\->\\|\"`; a line of this kind reads `one -->|\"calls\"| two`",
            "18: `NOTE: no period` does not match `\\.$`; an item of this kind reads `NOTE: One.`",
            "19: `plain` matches no rule of the block",
        ],
        "{}",
        json(&report)
    );
}

#[test]
fn two_sections_for_one_key_are_reported() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/diagram.schema.md",
        DIAGRAM_SCHEMA,
        DIAGRAM_EXAMPLES,
    );
    tree.write(
        "knowledge/diagram-dup.md",
        "---\ntype: Diagram\nid: diagram-dup\ntitle: Dup\n---\n\n# Dup\n\n```mermaid\nflowchart LR\n    one[\"One\"]\n    two[\"Two\"]\n    one -->|\"calls\"| two\n```\n\n## Node: one\n\n## Node: one\n\n## Node: two\n",
    );
    let messages: Vec<String> = on(
        &tree.validate(false, CacheMode::Off).errors,
        "diagram-dup.md",
    )
    .map(|f| said(&f.message))
    .collect();
    assert_eq!(
        messages,
        vec!["key `one` is captured more than once; it was first captured at line 16"]
    );
}

const REFUSED_SCHEMA: &str = r"---
type: Schema
id: schema-refused
description: Three rules in places they do not belong.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Refused
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        each:
          lines:
            - pattern: '.+'
      - kind: code
        lang: any
        each:
          lines:
            - text: LABEL
      - kind: bullet-list
        each:
          select-pattern: '^a'
      - kind: numbered-list
        each: { pattern: '.+' }
        rules:
          - select-pattern: '^a'
            min: 0
      - kind: blockquote
        rules:
          - select-pattern: '^NAME: '
            min: 0
            text: { from: title }
````
";

#[test]
fn a_guard_and_lines_are_refused_where_they_do_not_belong() {
    let tree = TempTree::fixture("clean");
    tree.write("knowledge/schemas/refused.schema.md", REFUSED_SCHEMA);
    let messages: Vec<String> = on(
        &tree.validate(false, CacheMode::Off).errors,
        "refused.schema.md",
    )
    .map(sokf_core::report_message)
    .collect();
    assert_eq!(
        messages,
        vec![
            "`lines` applies to a `code` or `html` block, not a `prose` block (TLMD_90)",
            "`select-pattern` applies to a rule under `rules` or `lines` (TLMD_91)",
            "`rules` beside `each` or `sequence`: a block takes one of the three (TLMD_47)",
            "`text` beside `select-pattern` (TLMD_142)",
        ]
    );
}

// A finding from a schema identifies the rule that produced it, so a reader
// can find that rule in the schema. The finding names the rule's `rule-id`
// when the rule declares one. Otherwise it names the rule's section and the
// position of its block.
#[test]
fn a_schema_finding_names_the_rule_it_came_from() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/diagram.schema.md",
        DIAGRAM_SCHEMA,
        DIAGRAM_EXAMPLES,
    );
    tree.write(
        "knowledge/diagram-bad.md",
        "---\ntype: Diagram\nid: diagram-bad\ntitle: Bad\n---\n\n# Bad\n\n```mermaid\nflowchart LR\n    one[\"One\"]\n    two[\"Two\"]\n    one --> two\n```\n\n- NOTE: no period\n\n## Node: one\n\n## Node: two\n",
    );
    let messages: Vec<String> = on(
        &tree.validate(false, CacheMode::Off).errors,
        "diagram-bad.md",
    )
    .map(|f| f.message.clone())
    .collect();
    assert_eq!(
        messages,
        vec![
            "`one --> two` does not match `\\-\\->\\|\"`; a line of this kind reads `one -->|\"calls\"| two` (schema schema-diagram, rule `nodes`)",
            "`NOTE: no period` does not match `\\.$`; an item of this kind reads `NOTE: One.` (schema schema-diagram, section \"<title>\" block 2)",
        ]
    );
}

// A schema's fence must be plain YAML: an anchor, an alias, or a tag in it
// is an error on the schema, reported at the line that holds it.
// sokf-tests: EXT-10_AC-1
#[test]
fn a_schema_with_an_anchor_alias_or_tag_is_refused() {
    let tree = TempTree::fixture("clean");
    let schema = |id: &str, line: &str| {
        format!(
            "---\ntype: Schema\nid: schema-{id}\ndescription: Plain YAML only.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: {line}\nsections: []\n````\n"
        )
    };
    tree.write(
        "knowledge/schemas/anchored.schema.md",
        &schema("anchored", "&a Anchored"),
    );
    tree.write(
        "knowledge/schemas/aliased.schema.md",
        &schema("aliased", "*a"),
    );
    tree.write(
        "knowledge/schemas/tagged.schema.md",
        &schema("tagged", "!!str Tagged"),
    );
    let mut messages: Vec<String> = tree
        .validate(false, CacheMode::Off)
        .errors
        .iter()
        .filter(|f| f.path.relative().starts_with("knowledge/schemas/"))
        .filter(|f| f.path.file_name() != "index.md")
        .map(|f| {
            format!(
                "{}:{}: {}",
                f.path.file_name(),
                f.line.unwrap_or(0),
                sokf_core::report_message(f)
            )
        })
        .collect();
    messages.sort();
    assert_eq!(messages.len(), 3, "{messages:?}");
    for (m, (file, word)) in messages.iter().zip([
        ("aliased.schema.md", "alias at line 11: aliases"),
        ("anchored.schema.md", "anchor at line 11: anchors"),
        ("tagged.schema.md", "tag at line 11: tags"),
    ]) {
        assert_eq!(
            m,
            &format!("{file}:11: schema: YAML {word} are not read (SOKF_SCHEMA_2)")
        );
    }
}

// A document's frontmatter must be plain YAML: an anchor, an alias, or a
// tag in it is an error on the document, reported at the line that holds it.
// sokf-tests: FORMAT-4_AC-1
#[test]
fn a_frontmatter_with_an_anchor_alias_or_tag_is_refused() {
    let tree = TempTree::fixture("clean");
    let original = tree.read("knowledge/decisions/decision-single-binary.md");
    for (file, title) in [
        ("anchored", "&a Ship one binary"),
        ("aliased", "*a"),
        ("tagged", "!!str Ship one binary"),
    ] {
        let id = format!("decision-{file}");
        let text = original
            .replace("id: decision-single-binary", &format!("id: {id}"))
            .replace("title: Ship one binary", &format!("title: {title}"));
        tree.write(&format!("knowledge/decisions/{id}.md"), &text);
    }
    let mut messages: Vec<String> = tree
        .validate(false, CacheMode::Off)
        .errors
        .iter()
        .filter(|f| f.message.contains("YAML "))
        .map(|f| {
            format!(
                "{}:{}: {}",
                f.path.file_name(),
                f.line.unwrap_or(0),
                sokf_core::report_message(f)
            )
        })
        .collect();
    messages.sort();
    assert_eq!(messages.len(), 3, "{messages:?}");
    for (m, (file, word)) in messages.iter().zip([
        ("decision-aliased.md", "alias at line 4: aliases"),
        ("decision-anchored.md", "anchor at line 4: anchors"),
        ("decision-tagged.md", "tag at line 4: tags"),
    ]) {
        assert_eq!(
            m,
            &format!("{file}:4: frontmatter: YAML {word} are not read (SOKF_FORMAT_18)")
        );
    }
}

/// The core frontmatter keys and the schema's `links` are sokf's own rules,
/// so sokf's host holds each example to them, and each failure lies at the
/// example that breaks it. A gated `links` rule binds only the example at
/// the states that it admits.
// sokf-tests: EXT-1_AC-3
#[test]
fn an_example_that_breaks_sokfs_own_rules_is_a_failure() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/task.schema.md",
        "---\ntype: Schema\nid: schema-task\ntitle: Task Schema\ndescription: A task with a gated link.\n---\n\n````yaml\nline-limit: 0\nlifecycle:\n  - { key: state, states: [open, closed] }\nfrontmatter:\n  type:\n    const: Task\nlinks:\n  - rel: implements\n    to-type: Task\n    min: 1\n    only: { state: closed }\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: prose\n````\n",
        &[
            (
                "open",
                r"---
type: Task
id: Task example
title: Task example
state: open
---

# Task example

The task text.
",
            ),
            (
                "closed",
                r"---
type: Task
id: task-example
title: Task example
state: closed
---

# Task example

The task text.
",
            ),
        ],
    );
    let report = tree.validate(false, CacheMode::Off);
    let messages: Vec<String> = report
        .errors
        .iter()
        .filter(|f| f.path.as_str().starts_with("/knowledge/schemas/task."))
        .map(|f| format!("{}:{}", f.path.file_name(), lined(f)))
        .collect();
    assert_eq!(
        messages,
        vec![
            "task.closed.example.md:0: `links` needs at least 1 `implements` entry to a document of type `Task`, but it has 0",
            "task.open.example.md:3: id `Task example` is not a slug",
        ],
        "{}",
        json(&report)
    );
}
