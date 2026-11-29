//! These tests check that a section can sit inside another, take its number
//! from its parent, and pair its items with the keys of another rule.

use common::{TempTree, new_options, on, said};
use proptest::prelude::*;
use sokf_core::{CacheMode, NewOptions, new};

use crate::common;

/// A schema for a library whose shelves each list their books and might hold
/// an index of them.
const SHELF_SCHEMA: &str = r"---
type: Schema
id: schema-shelf
description: A library, its shelves, the books on each shelf, and an index of each shelf.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Shelf
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: bullet-list
        rule-id: shelves
        each:
          pattern: '^(?P<k>[A-Z][a-z]+)$'
          key: k
  - heading: { pattern: '^\d+ Shelf: (?P<k>[A-Z][a-z]+)$', key: k }
    level: 2
    repeat: true
    for-each-key-of: shelves
    rule-id: shelf
    blocks:
      - kind: bullet-list
        each:
          key-of: books
          pattern: '^book (?P<k>[a-z]+)$'
          key: k
  - heading: { pattern: '^\d+\.\d+ Index$' }
    level: 3
    parent: shelf
    number-from-parent: true
    optional: true
    blocks:
      - kind: bullet-list
        each:
          pattern: '^index (?P<k>[a-z]+)$'
          key: k
          for-each-key-of: books
````
";

/// The example of `SHELF_SCHEMA`.
const SHELF_EXAMPLES: crate::common::Examples = &[(
    "",
    r#"---
type: Shelf
id: shelf-example
title: Shelf example
---

# Shelf example

- Poetry

## <a id="poetry"></a>1 Shelf: Poetry

- <a id="odes"></a>book odes

### 1.1 Index

- index odes
"#,
)];

const GOOD: &str = "---\ntype: Shelf\nid: library\ntitle: Library\n---\n\n# Library\n\n- Poetry\n- Prose\n\n## 1 Shelf: Poetry\n\n- book odes\n- book sonnets\n\n### 1.1 Index\n\n- index odes\n- index sonnets\n\n## 2 Shelf: Prose\n\n- book essays\n\n### 2.1 Index\n\n- index essays\n";

/// `errors` returns the messages of the errors that the library document,
/// the schema, and its example raise.
fn errors(schema: &str, examples: crate::common::Examples, doc: &str) -> Vec<String> {
    let tree = TempTree::clean_with(&[("knowledge/library.md", doc)]);
    tree.write_schema("knowledge/schemas/shelf.schema.md", schema, examples);
    tree.validate(false, CacheMode::Off)
        .errors
        .iter()
        .filter(|f| {
            let name = f.path.file_name();
            name == "library.md" || name == "shelf.schema.md" || name == "shelf.example.md"
        })
        .map(|f| said(&f.message))
        .collect()
}

fn with(from: &str, to: &str) -> String {
    assert!(GOOD.contains(from), "{from}");
    GOOD.replacen(from, to, 1)
}

#[test]
fn subsections_inside_each_parent_pass() {
    assert_eq!(
        errors(SHELF_SCHEMA, SHELF_EXAMPLES, GOOD),
        [] as [std::string::String; 0]
    );
}

#[test]
fn a_key_with_no_unit_is_named_even_where_the_section_is_absent() {
    let doc = with("\n### 2.1 Index\n\n- index essays\n", "");
    assert_eq!(
        errors(SHELF_SCHEMA, SHELF_EXAMPLES, &doc),
        vec!["no item names key `essays` of set `books` under `## 2 Shelf: Prose`"]
    );
}

#[test]
fn a_unit_under_the_wrong_parent_is_an_orphan_there() {
    let doc = with("- index essays\n", "- index essays\n- index odes\n");
    assert_eq!(
        errors(SHELF_SCHEMA, SHELF_EXAMPLES, &doc),
        vec!["key `odes` is not a key of set `books` under `## 2 Shelf: Prose`"]
    );
}

#[test]
fn a_subsection_before_any_parent_is_outside_it() {
    let doc = with("## 1 Shelf: Poetry", "### 0.1 Index\n\n## 1 Shelf: Poetry");
    let got = errors(SHELF_SCHEMA, SHELF_EXAMPLES, &doc);
    assert!(
        got.contains(
            &"heading `### 0.1 Index` lies outside every `## /^\\d+ Shelf: (?P<k>[A-Z][a-z]+)$/` section"
                .to_string()
        ),
        "{got:?}"
    );
}

#[test]
fn a_subsection_counts_within_its_parent() {
    let doc = with(
        "### 2.1 Index\n\n- index essays\n",
        "### 2.1 Index\n\n- index essays\n\n### 2.1 Index\n\n- index essays\n",
    );
    let got = errors(SHELF_SCHEMA, SHELF_EXAMPLES, &doc);
    assert!(
        got.contains(
            &"heading `### 2.1 Index` occurs more than once under `## 2 Shelf: Prose`".to_string()
        ),
        "{got:?}"
    );
    // A subsection that is not optional must appear under each parent.
    let required = SHELF_SCHEMA.replace("    optional: true\n", "");
    let doc = with("\n### 2.1 Index\n\n- index essays\n", "");
    let got = errors(&required, SHELF_EXAMPLES, &doc);
    assert!(
        got.contains(
            &"section `### /^\\d+\\.\\d+ Index$/` is missing under `## 2 Shelf: Prose`".to_string()
        ),
        "{got:?}"
    );
}

#[test]
fn a_subsection_is_numbered_from_its_parent() {
    let doc = with("### 2.1 Index", "### 1.2 Index");
    assert_eq!(
        errors(SHELF_SCHEMA, SHELF_EXAMPLES, &doc),
        vec!["heading `### 1.2 Index` must be numbered `2.<n>`, under `## 2 Shelf: Prose`"]
    );
    let unnumbered = SHELF_SCHEMA
        .replace(
            r"'^\d+ Shelf: (?P<k>[A-Z][a-z]+)$'",
            r"'^Shelf: (?P<k>[A-Z][a-z]+)$'",
        )
        .replace("'1 Shelf: Poetry'", "'Shelf: Poetry'");
    let doc = GOOD
        .replace("## 1 Shelf: Poetry", "## Shelf: Poetry")
        .replace("## 2 Shelf: Prose", "## Shelf: Prose");
    // No document passes a schema whose index takes its number from a shelf
    // that has none, so the schema has no example.
    let got = errors(&unnumbered, &[], &doc);
    assert!(
        got.contains(
            &"heading `## Shelf: Poetry` carries no number for `### 1.1 Index` to extend"
                .to_string()
        ),
        "{got:?}"
    );
}

#[test]
fn a_pairing_repeats_a_key_only_against_itself() {
    // `books` and the index that pairs with it both capture `odes`, as the
    // pairing expects. The same key twice in one index is a repeat.
    let doc = with("- index sonnets\n", "- index sonnets\n- index odes\n");
    assert_eq!(
        errors(SHELF_SCHEMA, SHELF_EXAMPLES, &doc),
        vec!["key `odes` is captured more than once; it was first captured at line 19"]
    );
}

#[test]
fn two_rules_of_one_section_pair_each_on_its_own() {
    let schema = SHELF_SCHEMA.replace(
        "          for-each-key-of: books\n````",
        "          for-each-key-of: books\n      - kind: table\n        columns: [Book, Place]\n        each:\n          pattern: '^(?P<k>[a-z]+) \\|'\n          key: k\n          for-each-key-of: books\n````",
    );
    let doc = with(
        "- index sonnets\n",
        "- index sonnets\n\n| Book | Place |\n| --- | --- |\n| odes | top |\n",
    )
    .replace(
        "- index essays\n",
        "- index essays\n\n| Book | Place |\n| --- | --- |\n| essays | low |\n",
    );
    // `odes` in the list and in the table makes two pairings, not a repeat.
    // `sonnets` in the list does not count for the table.
    assert_eq!(
        errors(
            &schema,
            &[(
                "",
                r#"---
type: Shelf
id: shelf-example
title: Shelf example
---

# Shelf example

- Poetry

## <a id="poetry"></a>1 Shelf: Poetry

- <a id="odes"></a>book odes

### 1.1 Index

- index odes

| Book | Place |
| --- | --- |
| odes | top |
"#,
            )],
            &doc
        ),
        vec!["no row names key `sonnets` of set `books` under `## 1 Shelf: Poetry`"]
    );
}

/// In this schema, the diagram has one rule for node lines and another for
/// edge lines. Each rule captures its own keys, and a list beside the diagram
/// pairs with the edge keys.
const EDGE_SCHEMA: &str = r"---
type: Schema
id: schema-graph
description: A graph drawn once, with a section per node and a list of its edges.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Graph
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: code
        lang: mermaid
        rule-id: nodes
        each:
          lines:
            - select-pattern: '^[a-z]+\['
              min: 1
              pattern: '^(?P<k>[a-z]+)\['
              key: k
            - select-pattern: '-'
              key-of: edges
              min: 1
              pattern: '^(?P<k>[a-z]+-[a-z]+)$'
              key: k
      - kind: bullet-list
        each:
          pattern: '^edge (?P<k>[a-z]+-[a-z]+)$'
          key: k
          for-each-key-of: edges
  - heading: { pattern: '^Node: (?P<k>[a-z]+)$', key: k }
    level: 2
    repeat: true
    for-each-key-of: nodes
    blocks: []
````
";

/// The example of `EDGE_SCHEMA`.
const EDGE_EXAMPLES: crate::common::Examples = &[(
    "",
    r#"---
type: Graph
id: graph-example
title: Graph example
---

# Graph example

<a id="one-two"></a>

```mermaid
  one["One"]
  one-two
```

- edge one-two

## <a id="one"></a>Node: one
"#,
)];

#[test]
fn a_line_rule_names_its_own_keys() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/graph.schema.md",
        EDGE_SCHEMA,
        EDGE_EXAMPLES,
    );
    tree.write(
        "knowledge/graph.md",
        "---\ntype: Graph\nid: graph\ntitle: Graph\n---\n\n# Graph\n\n```mermaid\n  one[\"One\"]\n  two[\"Two\"]\n  one-two\n```\n\n- edge one-two\n\n## Node: one\n\n## Node: two\n",
    );
    let errors: Vec<String> = tree
        .validate(false, CacheMode::Off)
        .errors
        .iter()
        .filter(|f| f.path.file_name() != "index.md")
        .map(|f| said(&f.message))
        .collect();
    // The edge is not a node, so the schema requires no `Node:` section for it.
    assert!(errors.is_empty(), "{errors:?}");
}

/// `schema_errors` returns the messages of the errors that a schema and its
/// example raise, written with `examples` beside it.
fn schema_errors(schema: &str, examples: crate::common::Examples) -> Vec<String> {
    let schema = format!(
        "---\ntype: Schema\nid: schema-shelf\ndescription: A shelf.\n---\n\n````yaml\n{schema}````\n"
    );
    let tree = TempTree::fixture("clean");
    tree.write_schema("knowledge/schemas/shelf.schema.md", &schema, examples);
    let report = tree.validate(false, CacheMode::Off);
    on(&report.errors, "shelf.schema.md")
        .chain(on(&report.errors, "shelf.example.md"))
        .map(|f| said(&f.message))
        .collect()
}

const HEAD: &str = "line-limit: 0\nfrontmatter:\n  type:\n    const: Shelf\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks: []\n  - heading: Shelf\n    level: 2\n    rule-id: shelf\n    blocks:\n      - kind: bullet-list\n        rule-id: books\n        each:\n          pattern: '^(?P<k>[a-z]+)$'\n          key: k\n";

#[test]
fn a_parent_is_a_section_above_listed_before() {
    let child = |parent: &str, level: u8| {
        format!("  - heading: Index\n    level: {level}\n    parent: {parent}\n    blocks: []\n")
    };
    let cases = [
        (child("nothing", 3), "`parent` names no rule `nothing`"),
        (
            child("books", 3),
            "`parent` names `books`, which is not a section",
        ),
        (
            child("shelf", 2),
            "`parent` `shelf` is level 2; a section lies inside one of a smaller level, and this one is level 2",
        ),
        (
            format!(
                "  - heading: Other\n    level: 2\n    blocks: []\n{}",
                child("shelf", 3)
            ),
            "section `Index` is not listed after its `parent` `shelf` with only its subsections between",
        ),
    ];
    for (tail, want) in cases {
        let got = schema_errors(&format!("{HEAD}{tail}"), &[]);
        assert!(got.iter().any(|e| e.contains(want)), "{want}: {got:?}");
    }
    let got = schema_errors(
        &format!(
            "{HEAD}  - heading: Index\n    level: 3\n    number-from-parent: true\n    blocks: []\n"
        ),
        &[],
    );
    assert!(
        got.iter().any(|e| e.contains("requires `parent`")),
        "{got:?}"
    );
}

#[test]
fn a_pairing_rule_captures_a_key_of_a_rule_that_exists() {
    let list = |each: &str| {
        format!(
            "{HEAD}  - heading: Index\n    level: 2\n    blocks:\n      - kind: bullet-list\n        each:\n{each}"
        )
    };
    let cases = [
        (
            list("          pattern: '^[a-z]+$'\n          for-each-key-of: books\n"),
            "`for-each-key-of` on a rule that captures no key",
        ),
        (
            list(
                "          pattern: '^(?P<k>[a-z]+)$'\n          key: k\n          for-each-key-of: nothing\n",
            ),
            "`for-each-key-of` names no set `nothing`",
        ),
        (
            list(
                "          pattern: '^(?P<k>[a-z]+)$'\n          key: k\n          rule-id: Not Slug\n",
            ),
            "`rule-id` must be a slug",
        ),
    ];
    for (schema, want) in cases {
        let got = schema_errors(&schema, &[]);
        assert!(got.iter().any(|e| e.contains(want)), "{want}: {got:?}");
    }
    // A unit rule's `rule-id` only names the rule, so it can share the id
    // of a block.
    let got = schema_errors(
        &list("          pattern: '^(?P<k>[a-z]+)$'\n          key: k\n          rule-id: books\n"),
        &[(
            "",
            r#"---
type: Shelf
id: shelf-example
title: Shelf example
---

# Shelf example

## Shelf

- <a id="odes"></a>odes

## Index

- <a id="poems"></a>poems
"#,
        )],
    );
    assert!(got.is_empty(), "{got:?}");
}

#[test]
fn a_section_returns_after_its_subsections_only() {
    // When two repeating sections are siblings, the first must not appear
    // again after the second.
    let schema = SHELF_SCHEMA
        .replace(
            "    parent: shelf\n    number-from-parent: true\n",
            "    repeat: true\n",
        )
        .replace("    level: 3\n", "    level: 2\n")
        .replace(
            "          pattern: '^index (?P<k>[a-z]+)$'\n          key: k\n",
            "          pattern: '^index [a-z]+$'\n",
        )
        .replace("          for-each-key-of: books\n", "");
    let doc = GOOD.replace("### ", "## ");
    let got = errors(
        &schema,
        &[(
            "",
            r#"---
type: Shelf
id: shelf-example
title: Shelf example
---

# Shelf example

- Poetry

## <a id="poetry"></a>1 Shelf: Poetry

- <a id="odes"></a>book odes

## 1.1 Index

- index odes
"#,
        )],
        &doc,
    );
    assert!(
        got.contains(&"heading `## 2 Shelf: Prose` is out of place".to_string()),
        "{got:?}"
    );
}

/// `Nested` describes one generated subsection: whether it is optional,
/// whether it pairs with its shelf's books, whether it takes its number from
/// the shelf, and the states in which the shelf and the subsection apply.
#[derive(Debug, Clone)]
struct Nested {
    optional: bool,
    paired: bool,
    numbered: bool,
    shelf_gate: Option<&'static str>,
    index_gate: Option<&'static str>,
}

fn arb_nested() -> impl Strategy<Value = Nested> {
    let gate = || prop::sample::select(vec![None, Some("draft"), Some("done")]);
    (any::<bool>(), any::<bool>(), any::<bool>(), gate(), gate()).prop_map(
        |(optional, paired, numbered, shelf_gate, index_gate)| Nested {
            optional,
            paired,
            numbered,
            shelf_gate,
            index_gate,
        },
    )
}

/// `nested_schema` returns a schema of shelves, each holding a subsection
/// whose options come from `n`.
fn nested_schema(n: &Nested) -> String {
    let gate =
        |g: Option<&str>| g.map_or_else(String::new, |g| format!("    only: {{ state: {g} }}\n"));
    let mut s = String::from(
        "---\ntype: Schema\nid: schema-shelf\ndescription: Shelves, and a subsection inside each.\n---\n\n````yaml\nline-limit: 0\nlifecycle:\n  - { key: state, states: [draft, done] }\nfrontmatter:\n  type:\n    const: Shelf\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: bullet-list\n        rule-id: shelves\n        each:\n          pattern: '^(?P<k>[A-Z][a-z]+)$'\n          key: k\n  - heading: { pattern: '^\\d+ Shelf: (?P<k>[A-Z][a-z]+)$', key: k }\n    level: 2\n    repeat: true\n    for-each-key-of: shelves\n    rule-id: shelf\n",
    );
    s.push_str(&gate(n.shelf_gate));
    s.push_str("    blocks:\n      - kind: bullet-list\n        each:\n          key-of: books\n          pattern: '^book (?P<k>[a-z]+)$'\n          key: k\n");
    s.push_str(
        "  - heading: { pattern: '^\\d+\\.\\d+ Index$' }\n    level: 3\n    parent: shelf\n",
    );
    s.push_str(&gate(n.index_gate));
    if n.numbered {
        s.push_str("    number-from-parent: true\n");
    }
    if n.optional {
        s.push_str("    optional: true\n");
    }
    s.push_str("    blocks:\n      - kind: bullet-list\n        each:\n");
    if n.paired {
        s.push_str("          pattern: '^index (?P<k>[a-z]+)$'\n          key: k\n          for-each-key-of: books\n");
    } else {
        s.push_str("          pattern: '^index [a-z]+$'\n");
    }
    s.push_str("````\n");
    s
}

/// `nested_example` returns the example of the schema that `nested_schema`
/// writes for `n`, at `state`: one shelf with one book, and the shelf's index
/// where the states admit the shelf and the index.
fn nested_example(n: &Nested, state: &str) -> String {
    let admits = |g: Option<&str>| g.is_none_or(|g| g == state);
    let mut s = format!(
        "---\ntype: Shelf\nid: shelf-example\ntitle: Shelf example\nstate: {state}\n---\n\n# Shelf example\n\n- Poetry\n"
    );
    if admits(n.shelf_gate) {
        s.push_str("\n## 1 Shelf: Poetry\n\n- book odes\n");
        if admits(n.index_gate) {
            s.push_str("\n### 1.1 Index\n\n- index odes\n");
        }
    }
    s
}

proptest! {
    #![proptest_config(crate::common::proptest_cases::cases(48))]

    /// A schema with a subsection passes the check of its examples at each
    /// state, and `sokf new` writes a document in each state that lacks only
    /// what its writer writes.
    #[test]
    fn the_examples_and_new_documents_of_a_schema_with_a_parent_pass(n in arb_nested()) {
        let tree = TempTree::fixture("clean");
        let texts: Vec<(&str, String)> = ["draft", "done"]
            .into_iter()
            .map(|state| (state, nested_example(&n, state)))
            .collect();
        let examples: Vec<(&str, &str)> =
            texts.iter().map(|(state, text)| (*state, text.as_str())).collect();
        tree.write_schema("knowledge/schemas/shelf.schema.md", &nested_schema(&n), &examples);
        let report = tree.validate(false, CacheMode::Off);
        let mine: Vec<String> = report
            .errors
            .iter()
            .filter(|f| f.path.as_str().starts_with("/knowledge/schemas/shelf."))
            .map(|f| format!("{}: {}", f.path, said(&f.message)))
            .collect();
        prop_assert!(mine.is_empty(), "{mine:?}");
        for state in ["draft", "done"] {
            let made = new(&tree.root(), &NewOptions {
                cwd: tree.dir().join("knowledge"),
                id: Some(format!("shelf-{state}")),
                states: vec![("state".into(), state.to_string())],
                write: true,
                ..new_options(tree.dir(), "Shelf")
            });
            prop_assert!(made.is_ok(), "{:?}", made.as_ref().err());
            let after = tree.validate(true, CacheMode::Off);
            if let Ok(made) = made {
                let left = common::not_missing(&after, made.path.as_str());
                prop_assert!(left.is_empty(), "{left:?}\n{}", common::json(&after));
            }
            // A second run fixes nothing.
            let again = tree.validate(true, CacheMode::Off);
            prop_assert!(again.fixes.is_empty(), "{}", common::json(&again));
        }
    }
}
