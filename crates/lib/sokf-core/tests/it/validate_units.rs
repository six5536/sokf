//! These tests check how validation matches a run of units against a
//! schema's rules: a patch to a shared format, a ban on a pattern, a run of
//! paragraphs that two rules divide between them, a bound on the number of
//! units a rule takes, and a key that must stay unique across documents.

use common::{TempTree, json, lined, on, said};
use sokf_core::CacheMode;

use crate::common;

#[test]
fn a_format_patch_states_only_its_difference() {
    let tree = TempTree::fixture("clean");
    tree.take_requirement_formats();
    // The schema patches the shared story format and drops its key, because
    // the heading holds the key. A null in the patch removes the field, as
    // in an RFC 7386 merge patch, so the patch also removes the template.
    tree.write_schema(
        "knowledge/schemas/story.schema.md",
        "---\ntype: Schema\nid: schema-story\ndescription: A story with no key of its own.\n---\n\n````yaml\nline-limit: 0\nformats:\n  user-story:\n    patch: true\n    key: null\n    template: null\n    pattern: '^AS AN? .+, I WANT .+, SO THAT .+\\.$'\n    example: \"AS A user, I WANT a thing, SO THAT a benefit.\"\nfrontmatter:\n  type:\n    const: Story\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: prose\n        each:\n          format: user-story\n````\n",
        &[(
            "",
            r"---
type: Story
id: story-example
title: Story example
---

# Story example

AS A user, I WANT a thing, SO THAT a benefit.
",
        )],
    );
    // The patch inherits a ban, and that ban still applies. Validation doesn't
    // demand the key that the patch removed.
    tree.write(
        "knowledge/story-a.md",
        "---\ntype: Story\nid: story-a\ntitle: Alpha\n---\n\n# Alpha\n\nAS A user, I WANT a thing, SO THAT the system SHALL do it.\n",
    );
    let messages: Vec<String> = on(&tree.validate(false, CacheMode::Off).errors, "story-a.md")
        .map(|f| said(&f.message))
        .collect();
    assert_eq!(
        messages,
        vec![
            "`SHALL` is refused: A user story states a need, so it holds no SHALL, SHOULD, or MUST. A paragraph of this kind reads `AS A user, I WANT a thing, SO THAT a benefit.`"
        ]
    );
    // Validation reports a patch of a format that no lower layer defines.
    tree.write(
        "knowledge/schemas/ghost.schema.md",
        "---\ntype: Schema\nid: schema-ghost\ndescription: A patch of nothing.\n---\n\n````yaml\nline-limit: 0\nformats:\n  nowhere:\n    patch: true\n    example: x\nfrontmatter:\n  type:\n    const: Ghost\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks: []\n````\n",
    );
    let ghost: Vec<String> = on(
        &tree.validate(false, CacheMode::Off).errors,
        "ghost.schema.md",
    )
    .map(sokf_core::report_message)
    .collect();
    assert_eq!(
        ghost,
        vec!["format `nowhere` patches no farther entry (TL_41)"]
    );
}

#[test]
fn a_prohibition_skips_a_code_span_across_lines() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/bold.schema.md",
        "---\ntype: Schema\nid: schema-bold\ndescription: No bold text.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Bold\nprohibited-patterns:\n  - pattern: '\\*\\*'\n    message: The body contains no bold text.\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: prose\n````\n",
        &[(
            "",
            r"---
type: Bold
id: bold-example
title: Bold example
---

# Bold example

One line of prose.
",
        )],
    );
    // The code span opens on one line and closes on the next.
    tree.write(
        "knowledge/bold-a.md",
        "---\ntype: Bold\nid: bold-a\ntitle: Alpha\n---\n\n# Alpha\n\nA glob `/**/ and\nmore **stars**` quoted, then a **bold** word.\n",
    );
    let reported: Vec<usize> = on(&tree.validate(false, CacheMode::Off).errors, "bold-a.md")
        .filter_map(|f| f.line)
        .collect();
    assert_eq!(reported, vec![10]);
}

const RUN_SCHEMA: &str = r"---
type: Schema
id: schema-run
description: A lead paragraph, an optional quote, a label, a list.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Run
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        max: { hard: 1, when-at-limit: 'Put the detail in the list.' }
        each:
          pattern: '^[A-Z][a-z]'
      - kind: blockquote
        optional: true
        max: { hard: 1, when-at-limit: 'Put the rest of the reason in the lead.' }
      - kind: prose
        max: { hard: 1, when-at-limit: 'Remove the repeated CRITERIA line.' }
        each:
          text: CRITERIA
      - kind: bullet-list
````
";

/// The example of `RUN_SCHEMA`.
const RUN_EXAMPLES: crate::common::Examples = &[(
    "",
    r"---
type: Run
id: run-example
title: Run example
---

# Run example

The lead.

> One quoted line.

CRITERIA

- One item.
",
)];

#[test]
fn consecutive_prose_rules_divide_one_run() {
    let tree = TempTree::fixture("clean");
    tree.write_schema("knowledge/schemas/run.schema.md", RUN_SCHEMA, RUN_EXAMPLES);
    // With the quote between them, the label is a block of its own.
    tree.write(
        "knowledge/run-a.md",
        "---\ntype: Run\nid: run-a\ntitle: Alpha\n---\n\n# Alpha\n\nThe lead.\n\n> Why.\n\nCRITERIA\n\n- one\n",
    );
    // Without it, the lead and the label are one run of two paragraphs.
    tree.write(
        "knowledge/run-b.md",
        "---\ntype: Run\nid: run-b\ntitle: Beta\n---\n\n# Beta\n\nThe lead.\n\nCRITERIA\n\n- one\n",
    );
    // A third paragraph belongs to no rule.
    tree.write(
        "knowledge/run-c.md",
        "---\ntype: Run\nid: run-c\ntitle: Gamma\n---\n\n# Gamma\n\nThe lead.\n\nCRITERIA\n\nOne paragraph too many.\n\n- one\n",
    );
    let report = tree.validate(false, CacheMode::Off);
    let messages: Vec<String> = report
        .errors
        .iter()
        .filter(|f| f.path.file_name().starts_with("run-"))
        .map(|f| {
            format!(
                "{}:{}: {}",
                f.path.file_name(),
                f.line.unwrap_or(0),
                said(&f.message)
            )
        })
        .collect();
    // Only the third document fails, and one error reports the paragraph
    // that belongs to no rule. The list after it is still the list the
    // schema declares, so nothing is reported against it.
    assert_eq!(
        messages,
        vec![
            "run-c.md:13: `One paragraph too many.` remains after the last prose position that takes the run"
        ],
        "{}",
        json(&report)
    );
}

#[test]
fn lines_govern_an_html_block_and_bounds_hold_over_units() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/page.schema.md",
        "---\ntype: Schema\nid: schema-page\ndescription: An html block and a bounded list.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Page\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: html\n        each:\n          lines-open: true\n          lines:\n            - select-pattern: '<script'\n              rule-id: script\n              min: 0\n              max: { hard: 0, when-at-limit: 'Remove the script: the page runs no code.' }\n      - kind: bullet-list\n        rules:\n          - pattern: '^NOTE: '\n            min: 2\n````\n",
        &[(
            "",
            r"---
type: Page
id: page-example
title: Page example
---

# Page example

<div>
</div>

- NOTE: one
- NOTE: two
",
        )],
    );
    // The line rule for `<script` allows no such line, so a block with no
    // script, such as the template's, passes. The `NOTE: ` rule on the
    // list demands at least two items.
    tree.write(
        "knowledge/page-a.md",
        "---\ntype: Page\nid: page-a\ntitle: Alpha\n---\n\n# Alpha\n\n<div>\n<script>alert(1)</script>\n</div>\n\n- NOTE: only one\n",
    );
    let messages: Vec<String> = on(&tree.validate(false, CacheMode::Off).errors, "page-a.md")
        .map(lined)
        .collect();
    assert_eq!(
        messages,
        vec![
            "10: the lines matching `<script`: at most 0 are allowed; there is 1. When at the limit: Remove the script: the page runs no code.",
            "13: the items matching `^NOTE: `: at least 2 are needed; there is 1"
        ]
    );
}

#[test]
fn a_free_block_order_never_divides_a_run() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/free.schema.md",
        "---\ntype: Schema\nid: schema-free\ndescription: Two prose rules, order free.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Free\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks-ordered: false\n    blocks:\n      - kind: prose\n        max: { hard: 1, when-at-limit: 'Put the label in a block of its own.' }\n      - kind: prose\n        max: { hard: 1, when-at-limit: 'Remove the repeated LABEL line.' }\n        optional: true\n        each:\n          text: LABEL\n````\n",
        &[(
            "",
            r"---
type: Free
id: free-example
title: Free example
---

# Free example

One line of prose.
",
        )],
    );
    // One run of two paragraphs stays one block, so the label never reaches
    // the second rule and the block holds one paragraph too many.
    tree.write(
        "knowledge/free-a.md",
        "---\ntype: Free\nid: free-a\ntitle: Alpha\n---\n\n# Alpha\n\nThe lead.\n\nLABEL\n",
    );
    let messages: Vec<String> = on(&tree.validate(false, CacheMode::Off).errors, "free-a.md")
        .map(|f| said(&f.message))
        .collect();
    assert_eq!(
        messages,
        vec![
            "the prose block allows at most 1 paragraph; it has 2. When at the limit: Put the label in a block of its own."
        ]
    );
}

#[test]
fn a_paired_key_may_be_unique_beyond_its_document() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/comp.schema.md",
        "---\ntype: Schema\nid: schema-comp\ndescription: One section per component, keys unique repository-wide.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Comp\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: bullet-list\n        rule-id: components\n        each:\n          pattern: '^(?P<k>[a-z][a-z0-9-]*):'\n          key: k\n          unique: repository\n  - heading: { pattern: '^(?P<k>[a-z][a-z0-9-]*) detail$', key: k, unique: repository }\n    level: 2\n    repeat: true\n    for-each-key-of: components\n    blocks: []\n````\n",
        &[(
            "",
            r#"---
type: Comp
id: comp-example
title: Comp example
---

# Comp example

- parser: reads the source

## <a id="parser"></a>parser detail
"#,
        )],
    );
    tree.write(
        "knowledge/comp-a.md",
        "---\ntype: Comp\nid: comp-a\ntitle: Alpha\n---\n\n# Alpha\n\n- logging: writes the log\n- config: reads the settings\n\n## logging detail\n\n## config detail\n",
    );
    let clean = tree.validate(false, CacheMode::Off);
    let mine: Vec<&str> = on(&clean.errors, "comp-a.md")
        .map(|f| f.message.as_str())
        .collect();
    assert!(mine.is_empty(), "{}", json(&clean));
    // A second document that uses the same keys clashes with the first, and
    // validation reports the clash once in each document, at the heading that
    // holds the key's anchor, though the item captures the key too.
    tree.write(
        "knowledge/comp-b.md",
        "---\ntype: Comp\nid: comp-b\ntitle: Beta\n---\n\n# Beta\n\n- logging: writes the log\n\n## logging detail\n",
    );
    let clashing = tree.validate(false, CacheMode::Off);
    let places: Vec<(String, Option<usize>)> = clashing
        .errors
        .iter()
        .filter(|f| f.message.contains("is also captured by"))
        .map(|f| (f.path.file_name().to_string(), f.line))
        .collect();
    assert_eq!(
        places,
        vec![
            ("comp-a.md".to_string(), Some(12)),
            ("comp-b.md".to_string(), Some(11))
        ],
        "{}",
        json(&clashing)
    );
}

// A key that one fence captures twice, by a line that repeats it and by the
// line that defines it, clashes once with the document that also captures it.
// sokf-tests: EXT-5_AC-1
// sokf-tests: EXT-5_AC-4
#[test]
fn a_key_captured_twice_clashes_once() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/twice.schema.md",
        "---\ntype: Schema\nid: schema-twice\ndescription: One key, two lines of a fence.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Twice\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: code\n        lang: text\n        each:\n          lines:\n            - pattern: '^ref (?P<p>P-\\d+)$'\n              key: p\n              key-repeats: true\n              min: 0\n              unique: knowledge\n            - pattern: '^(?P<p>P-\\d+)$'\n              key: p\n              unique: knowledge\n````\n",
        &[(
            "",
            r#"---
type: Twice
id: twice-example
title: Twice example
---

# Twice example

<a id="p-1"></a>

```text
ref P-1
P-1
```
"#,
        )],
    );
    tree.write(
        "knowledge/twice-a.md",
        "---\ntype: Twice\nid: twice-a\ntitle: A\n---\n\n# A\n\n```text\nref P-1\nP-1\n```\n",
    );
    tree.write(
        "knowledge/twice-b.md",
        "---\ntype: Twice\nid: twice-b\ntitle: B\n---\n\n# B\n\n```text\nP-1\n```\n",
    );
    tree.validate(true, CacheMode::Off);
    let again = tree.validate(true, CacheMode::Off);
    assert!(again.fixes.is_empty(), "{}", json(&again));
    let clashes = |name: &str| -> Vec<String> {
        on(&again.errors, name)
            .filter(|f| f.criterion == "SOKF_FORMAT_69")
            .map(|f| said(&f.message))
            .collect()
    };
    assert_eq!(
        clashes("twice-a.md"),
        vec!["key `P-1` is also captured by /knowledge/twice-b.md"],
        "{}",
        json(&again)
    );
    assert_eq!(
        clashes("twice-b.md"),
        vec!["key `P-1` is also captured by /knowledge/twice-a.md"],
        "{}",
        json(&again)
    );
}

// A key that an item and a line of a fence both capture, and whose slug is
// the suffixed slug of a repeated heading, clashes with the heading once, at
// the item, which holds the key's anchor.
// sokf-tests: SOKF_FORMAT_68
// sokf-tests: EXT-5_AC-5
#[test]
fn a_key_captured_twice_clashes_with_a_suffixed_heading_once() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/twice.schema.md",
        "---\ntype: Schema\nid: schema-twice\ndescription: One key, an item and a line of a fence.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Twice\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: bullet-list\n        each:\n          pattern: '^(?P<p>FOO-\\d+): .+$'\n          key: p\n      - kind: code\n        lang: text\n        each:\n          lines:\n            - pattern: '^(?P<p>FOO-\\d+)$'\n              key: p\n              key-repeats: true\n  - heading: Foo\n    level: 2\n    repeat: true\n    blocks: []\n````\n",
        &[(
            "",
            r#"---
type: Twice
id: twice-example
title: Twice example
---

# Twice example

- <a id="foo-1"></a>FOO-1: a part

```text
FOO-1
```

## Foo
"#,
        )],
    );
    tree.write(
        "knowledge/twice-a.md",
        "---\ntype: Twice\nid: twice-a\ntitle: A\n---\n\n# A\n\n- FOO-1: a part\n\n```text\nFOO-1\n```\n\n## Foo\n\n## Foo\n",
    );
    tree.validate(true, CacheMode::Off);
    let again = tree.validate(true, CacheMode::Off);
    assert!(again.fixes.is_empty(), "{}", json(&again));
    let clashes: Vec<(Option<usize>, String)> = on(&again.errors, "twice-a.md")
        .filter(|f| f.criterion == "SOKF_FORMAT_68")
        .map(|f| (f.line, said(&f.message)))
        .collect();
    assert_eq!(
        clashes,
        vec![(
            Some(9),
            "key `FOO-1` has the slug `foo-1` of the heading at line 17; keys and headings share one namespace".to_string()
        )],
        "{}",
        json(&again)
    );
}

#[test]
fn fix_repairs_a_paragraph_that_came_from_a_divided_run() {
    let tree = TempTree::fixture("clean");
    tree.write_schema("knowledge/schemas/run.schema.md", RUN_SCHEMA, RUN_EXAMPLES);
    // The lead and the label are one run, and the matcher divides it into two
    // halves. The label that the repair rewrites is the second half.
    tree.write(
        "knowledge/run-d.md",
        "---\ntype: Run\nid: run-d\ntitle: Delta\n---\n\n# Delta\n\nThe lead.\n\ncriteria\n\n- one\n",
    );
    let fixed = tree.validate(true, CacheMode::Off);
    assert_eq!(
        tree.read("knowledge/run-d.md"),
        "---\ntype: Run\nid: run-d\ntitle: Delta\n---\n\n# Delta\n\nThe lead.\n\nCRITERIA\n\n- one\n"
    );
    assert!(
        fixed
            .errors
            .iter()
            .all(|f| f.path.file_name() != "run-d.md"),
        "{}",
        json(&fixed)
    );
    // The repair is idempotent: a second run reports nothing for the
    // document.
    let again = tree.validate(false, CacheMode::Off);
    assert!(
        again
            .errors
            .iter()
            .all(|f| f.path.file_name() != "run-d.md"),
        "{}",
        json(&again)
    );
}

/// This schema declares three bans. The ban on the whole document skips code.
/// A second ban applies to the rule for the code fence, and a third applies to the
/// format that the bullet list uses.
const BANNED_SCHEMA: &str = r"---
type: Schema
id: schema-banned
description: Bans at the document, on a fence and through a format.
---

````yaml
line-limit: 0
prohibited-patterns: [{pattern: '\bTODO\b', message: 'A finished document contains no TODO.'}]
frontmatter:
  type:
    const: Banned
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: code
        lang: text
        each:
          prohibited-patterns: [{pattern: '\bTODO\b', message: 'A finished document contains no TODO.'}]
      - kind: bullet-list
        each:
          format: user-story
````
";

/// The example of `BANNED_SCHEMA`.
const BANNED_EXAMPLES: crate::common::Examples = &[(
    "",
    r#"---
type: Banned
id: banned-example
title: Banned example
---

# Banned example

```text
cargo test --workspace
```

- <a id="st-1"></a>ST-1: AS A user, I WANT a click on a file name to open the file in the editor, SO THAT I go from a compiler error to the code in one click.
"#,
)];

// A ban on a unit rule applies to the text of the unit, fence included. A
// ban on a format applies to every line bound to the format. The
// document's own ban still skips code, so validation reports the fence
// once.
#[test]
fn a_unit_ban_and_a_format_ban_read_what_their_rule_governs() {
    let tree = TempTree::fixture("clean");
    tree.take_requirement_formats();
    tree.write_schema(
        "knowledge/schemas/banned.schema.md",
        BANNED_SCHEMA,
        BANNED_EXAMPLES,
    );
    tree.write(
        "knowledge/banned-a.md",
        "---\ntype: Banned\nid: banned-a\ntitle: Alpha\n---\n\n# Alpha\n\n```text\nTODO pin the toolchain\n```\n\n- CLI-9: AS A user, I WANT a thing, SO THAT it SHALL work.\n",
    );
    let messages: Vec<String> = on(&tree.validate(false, CacheMode::Off).errors, "banned-a.md")
        .map(lined)
        .collect();
    assert_eq!(
        messages,
        vec![
            "9: `TODO` is refused: A finished document contains no TODO. A line of this kind reads `cargo test --workspace`",
            "13: `SHALL` is refused: A user story states a need, so it holds no SHALL, SHOULD, or MUST. An item of this kind reads `ST-1: AS A user, I WANT a click on a file name to open the file in the editor, SO THAT I go from a compiler error to the code in one click.`",
        ]
    );
}
