//! A section whose heading is a bare template, such as `${}`, matches any
//! heading text. The checker therefore matches a heading against a section of
//! its own level first, so that such a section never takes the title.

use common::{TempTree, on};
use sokf_core::CacheMode;

use crate::common;

/// `OPEN_SCHEMA` has subsections whose headings are any text.
const OPEN_SCHEMA: &str = r#"---
type: Schema
id: schema-open
title: Open schema
description: The subsections have headings of any text.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Open
  id:
    template: "open-${:seq}-${:slug}"
sections:
  - heading: { from: title }
    level: 1
    blocks: []
  - heading: Topics
    level: 2
    rule-id: topics
    blocks: []
  - heading: { template: '${}' }
    level: 3
    repeat: true
    parent: topics
    blocks:
      - kind: prose
````
"#;

/// The example of `OPEN_SCHEMA`.
const OPEN_EXAMPLES: crate::common::Examples = &[(
    "",
    r"---
type: Open
id: open-001-example
title: Example
---

# Example

## Topics

### Errors

Each part returns its errors.
",
)];

// The title heading takes the document's title, although the template of the
// subsections also matches it, both in the scaffold that the check of the
// schema derives and in a document.
#[test]
fn a_bare_template_of_another_level_never_takes_the_title() {
    let tree = TempTree::fixture("clean");
    tree.write_schema(
        "knowledge/schemas/open.schema.md",
        OPEN_SCHEMA,
        OPEN_EXAMPLES,
    );
    tree.write(
        "knowledge/open-001-thing.md",
        "---\ntype: Open\nid: open-001-thing\ntitle: Thing\n---\n\n# Thing\n\n## Topics\n\n### Errors\n\nEach part returns its errors.\n",
    );
    let report = tree.validate(false, CacheMode::Off);
    let found: Vec<&str> = on(&report.errors, "open.schema.md")
        .chain(on(&report.errors, "open-001-thing.md"))
        .map(|f| f.message.as_str())
        .collect();
    assert!(found.is_empty(), "{found:?}");
}
