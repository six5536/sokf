//! These tests run `sokf new` on schemas that the tests write, and check the
//! skeleton that it writes from the schema alone: the parts that the states
//! admit, the title that it fills from a fixed id, no optional part and no
//! guidance, and the refusal of a skeleton that can't hold the document's
//! values.

use common::{TempTree, error_lines, json, new_options, not_missing, on};
use sokf_core::{CacheMode, NewOptions, Report, new};

use crate::common;

/// `schema_errors` returns each error of `report` on a file of
/// `/knowledge/schemas/`, so that a test sees that the schema and its
/// examples pass.
fn schema_errors(report: &Report) -> Vec<String> {
    error_lines(report)
        .into_iter()
        .filter(|e| e.starts_with("/knowledge/schemas/"))
        .collect()
}

/// `fixes_nothing` runs `--fix` again, and asserts that the run fixes
/// nothing.
fn fixes_nothing(tree: &TempTree) {
    let again = tree.validate(true, CacheMode::Off);
    assert!(again.fixes.is_empty(), "{}", json(&again));
}

/// `DERIVED_SCHEMA` declares no `templates` at all. It has a lifecycle, a
/// gated section, a bound format, a section for each captured key, a
/// guarded list, and a fence that sokf reads line by line.
const DERIVED_SCHEMA: &str = r#"---
type: Schema
id: schema-derived
title: Derived Schema
description: Every part of the skeleton comes from a rule.
---

````yaml
line-limit: 0
lifecycle:
  - { key: state, states: [draft, done] }
frontmatter:
  type:
    const: Derived
  id:
    template: "derived-${:seq}-${:slug}"
  owner:
    pattern: '^[a-z]+$'
  tags:
    list: true
    optional: true
sections:
  - heading: { from: title }
    level: 1
    blocks: []
  - heading: Summary
    level: 2
    blocks:
      - kind: prose
        max: { hard: 1, when-at-limit: 'Put the detail in the criteria.' }
  - heading: Criteria
    level: 2
    rule-id: criteria
    blocks:
      - kind: bullet-list
        each:
          format: requirement-ears
  - heading: { template: 'Covered: ${key}', key: key }
    level: 2
    repeat: true
    for-each-key-of: criteria
    blocks: []
  - heading: Shape
    level: 2
    blocks:
      - kind: code
        lang: mermaid
        each:
          lines:
            - pattern: '^flowchart'
            - pattern: '\-\->'
      - kind: table
        columns: [Name, Meaning]
        each: {}
      - kind: blockquote
        max: { hard: 1, when-at-limit: 'Put the rest of the shape in the table.' }
  - heading: Outcome
    level: 2
    only: { state: done }
    blocks:
      - kind: prose
        max: { hard: 1, when-at-limit: 'Put the detail of the work in its issue.' }
        each: {}
````
"#;

/// The body of each example of `DERIVED_SCHEMA` up to its Outcome, which
/// only the example at `done` has.
const DERIVED_BODY: &str = r#"---

# Plumber

## Summary

The plumber routes each message to the port that its rules name.

## Criteria

- <a id="plumb-1_ac-1"></a>PLUMB-1_AC-1 [event]: WHEN a program writes a message, the plumber SHALL deliver the message to its port.

## Covered: PLUMB-1_AC-1

## Shape

```mermaid
flowchart LR
  writer -->|"message"| plumber
```

| Name | Meaning |
| --- | --- |
| plumber | the program that routes each message |

> The plumber keeps no message after it delivers it.
"#;

// `sokf new` writes the skeleton of the schema at the document's states: a
// part that a state gates comes only at that state, and the new document
// lacks only what its writer writes.
// sokf-tests: CLI-6_AC-1
// sokf-tests: CLI-6_AC-126
#[test]
fn new_writes_the_skeleton_of_each_state() {
    let tree = TempTree::fixture("clean");
    tree.take_requirement_formats();
    let head = "---\ntype: Derived\nid: derived-001-plumber\ntitle: Plumber\nowner: ana\n";
    let draft = format!("{head}state: draft\n{DERIVED_BODY}");
    let done = format!(
        "{head}state: done\n{DERIVED_BODY}\n## Outcome\n\nThe plumber shipped with the first release.\n"
    );
    tree.write_schema(
        "knowledge/schemas/derived.schema.md",
        DERIVED_SCHEMA,
        &[("draft", draft.as_str()), ("done", done.as_str())],
    );
    for state in ["draft", "done"] {
        let result = new(
            &tree.root(),
            &NewOptions {
                slug: Some(format!("thing-{state}")),
                states: vec![("state".into(), state.into())],
                write: true,
                ..new_options(tree.dir(), "Derived")
            },
        )
        .unwrap();
        assert!(result.created, "{}", result.path);
        assert!(!result.document.contains("sokf:"), "{}", result.document);
        assert_eq!(result.document.contains("## Outcome"), state == "done");
        let report = tree.validate(true, CacheMode::Off);
        let path = result.path.as_str();
        assert_eq!(
            not_missing(&report, path),
            Vec::<String>::new(),
            "{}",
            json(&report)
        );
        assert_eq!(schema_errors(&report), Vec::<String>::new());
        fixes_nothing(&tree);
    }
}

/// `TWICE_SCHEMA` binds two paragraphs to the title.
const TWICE_SCHEMA: &str = r#"---
type: Schema
id: schema-twice
title: Twice Schema
description: Two paragraphs hold the title.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Twice
  id:
    template: "twice-${:slug}"
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        each:
          text: { from: title }
  - heading: Again
    level: 2
    blocks:
      - kind: prose
        each:
          text: { from: title }
````
"#;

/// The example of `TWICE_SCHEMA`.
const TWICE_EXAMPLES: common::Examples = &[(
    "",
    "---\ntype: Twice\nid: twice-example\ntitle: Milk\n---\n\n# Milk\n\nMilk\n\n## Again\n\nMilk\n",
)];

// sokf reports each refusal of the skeleton on its own line, with the line
// of the schema that declares its rule. One pass reports every rule that
// refuses, so a writer who fixes one value doesn't have to run the tool
// again to find the next, and `sokf new` writes nothing.
// sokf-tests: CLI-6_AC-131
#[test]
fn every_refusal_is_named_on_its_own_line_in_one_pass() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/twice.schema.md",
        TWICE_SCHEMA,
        TWICE_EXAMPLES,
    );
    let before = tree.files();
    let mut o = new_options(tree.dir(), "Twice");
    o.slug = Some("thing".into());
    o.title = Some("<div>".into());
    o.write = true;
    let said = new(&tree.root(), &o).unwrap_err().to_string();
    let refused = |line: usize| {
        format!(
            "  /knowledge/schemas/twice.schema.md:{line}: the value that the skeleton writes for the frontmatter `title` holds `<div>`, which the paragraph bound to it can't hold: it reads back as an html block"
        )
    };
    assert_eq!(
        said.lines().map(str::to_string).collect::<Vec<_>>(),
        [
            "new: the schema of `Twice` derives no skeleton:".to_string(),
            refused(21),
            refused(27),
        ],
        "{said}"
    );
    assert_eq!(tree.files(), before);
}

/// `BOUND_SCHEMA` declares a type whose id is fixed and whose heading is
/// bound to `title`.
const BOUND_SCHEMA: &str = r"---
type: Schema
id: schema-bound
title: Bound Schema
description: The heading is the title, and the id fixes both.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Bound
  id:
    const: the-bound-note
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        max: { hard: 1, when-at-limit: 'Put the detail in a document of its own.' }
````
";

/// The example of `BOUND_SCHEMA`.
const BOUND_EXAMPLES: common::Examples = &[(
    "",
    "---\ntype: Bound\nid: the-bound-note\ntitle: The bound note\n---\n\n# The bound note\n\nA note whose id its schema fixes.\n",
)];

// `sokf new` takes the id that the schema fixes, and fills the title from
// it, so the frontmatter and the heading bound to the title agree.
// sokf-tests: CLI-6_AC-1
#[test]
fn the_title_is_the_one_new_fills_from_the_fixed_id() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/bound.schema.md",
        BOUND_SCHEMA,
        BOUND_EXAMPLES,
    );
    let mut o = new_options(tree.dir(), "Bound");
    o.write = true;
    let made = new(&tree.root(), &o).unwrap();
    assert!(
        made.document.contains("title: The bound note")
            && made.document.contains("# The bound note"),
        "{}",
        made.document
    );
    let report = tree.validate(true, CacheMode::Off);
    assert_eq!(
        not_missing(&report, made.path.as_str()),
        Vec::<String>::new(),
        "{}",
        json(&report)
    );
    assert_eq!(schema_errors(&report), Vec::<String>::new());
    fixes_nothing(&tree);
}

/// `OPTIONAL_SCHEMA` has three optional sections.
const OPTIONAL_SCHEMA: &str = r#"---
type: Schema
id: schema-optional
title: Optional Schema
description: An optional part is one that a document may leave out.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Opt
  id:
    template: "opt-${:slug}"
sections:
  - heading: { from: title }
    level: 1
    blocks: []
  - heading: Notes
    level: 2
    optional: true
    blocks:
      - kind: bullet-list
  - heading: Aside
    level: 2
    optional: true
    blocks:
      - kind: prose
  - heading: Shape
    level: 2
    optional: true
    blocks:
      - kind: prose
````
"#;

/// The example of `OPTIONAL_SCHEMA`, which shows each optional part.
const OPTIONAL_EXAMPLES: common::Examples = &[(
    "",
    "---\ntype: Opt\nid: opt-example\ntitle: Ports\n---\n\n# Ports\n\n## Notes\n\n- The editor listens on port 17.\n\n## Aside\n\nThe port numbers come from the plumber's rules.\n\n## Shape\n\nThe ports form one list.\n",
)];

// A new document holds no optional part and no `sokf:optional` region, so
// the untouched skeleton of a schema whose sections are all optional lacks
// no part, and draws no warning.
// sokf-tests: CLI-6_AC-7
// sokf-tests: CLI-6_AC-126
#[test]
fn a_new_document_holds_no_optional_part() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/optional.schema.md",
        OPTIONAL_SCHEMA,
        OPTIONAL_EXAMPLES,
    );
    let mut o = new_options(tree.dir(), "Opt");
    o.slug = Some("thing".into());
    o.write = true;
    let made = new(&tree.root(), &o).unwrap();
    for heading in ["## Notes", "## Aside", "## Shape", "sokf:optional"] {
        assert!(!made.document.contains(heading), "{}", made.document);
    }
    let after = tree.validate(true, CacheMode::Off);
    assert!(after.errors.is_empty(), "{}", json(&after));
    assert_eq!(on(&after.warnings, "opt-thing.md").count(), 0);
    fixes_nothing(&tree);
}

/// `GUIDED_SCHEMA` has a key, a link that the schema doesn't demand, and a
/// section, each of which an older `sokf new` wrote a guidance line for.
const GUIDED_SCHEMA: &str = r#"---
type: Schema
id: schema-guided
title: Guided Schema
description: An older sokf wrote a guidance line before each part.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Guided
  id:
    template: "guided-${:slug}"
  owner:
    pattern: '^[a-z]+$'
links:
  - rel: relates-to
    min: 0
sections:
  - heading: { from: title }
    level: 1
    blocks: []
  - heading: Reason
    level: 2
    blocks:
      - kind: prose
````
"#;

/// The example of `GUIDED_SCHEMA`.
const GUIDED_EXAMPLES: common::Examples = &[(
    "",
    "---\ntype: Guided\nid: guided-example\ntitle: One binary\nowner: ana\n---\n\n# One binary\n\n## Reason\n\nTwo binaries would each carry a copy of the parser.\n",
)];

// A new document holds no guidance. Validation reports an error for each
// guidance line left in a document, such as one that an older `sokf new`
// wrote, and the repair pass leaves the line in place.
// sokf-tests: FORMAT-3_AC-1
// sokf-tests: FORMAT-3_AC-2
// sokf-tests: CLI-6_AC-7
// sokf-tests: CLI-6_AC-126
#[test]
fn a_guidance_line_left_in_a_document_is_an_error_that_the_fix_keeps() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/guided.schema.md",
        GUIDED_SCHEMA,
        GUIDED_EXAMPLES,
    );
    let mut o = new_options(tree.dir(), "Guided");
    o.slug = Some("thing".into());
    o.write = true;
    let made = new(&tree.root(), &o).unwrap();
    assert!(!made.document.contains("sokf:"), "{}", made.document);
    // An older `sokf new` wrote the scaffold with each guidance line before
    // the part that it guides.
    let doc = "---\ntype: Guided\nid: guided-thing\ntitle: Thing\n# sokf:guidance The person who answers for the decision.\nowner: someone\n---\n\n<!-- sokf:guidance One decision, and the reason it was taken. -->\n\n# Thing\n\n<!-- sokf:guidance What made the other options worse. -->\n## Reason\n\nThe cache cannot hold a second copy of the index.\n";
    let rel = made.path.as_str().trim_start_matches('/').to_string();
    tree.write(&rel, doc);
    // Each guidance line left is an error at that line, and the repair pass
    // leaves the line in place.
    let report = tree.validate(true, CacheMode::Off);
    let left: Vec<usize> = report
        .errors
        .iter()
        .filter(|f| f.path.file_name() == "guided-thing.md" && f.message.contains("sokf:guidance"))
        .filter_map(|f| f.line)
        .collect();
    let lines: Vec<usize> = doc
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains("sokf:guidance"))
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(left, lines, "{}", json(&report));
    assert_eq!(tree.read(&rel), doc);
    // No error message quotes the text of the guidance.
    assert!(
        report
            .errors
            .iter()
            .all(|f| !f.message.contains("answers for")),
        "{}",
        json(&report)
    );
    fixes_nothing(&tree);
    tree.drop_guidance(&rel);
    let after = tree.validate(true, CacheMode::Off);
    assert!(
        after
            .errors
            .iter()
            .all(|f| !f.message.contains("sokf:guidance")),
        "{}",
        json(&after)
    );
    fixes_nothing(&tree);
}
