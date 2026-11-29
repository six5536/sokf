//! A key, such as a heading key, can derive from a frontmatter value, and the
//! keys under a heading derive from the heading key. The schema declares each
//! derivation beside the key it constrains.

use common::{TempTree, json, lined, new_options, not_missing};
use sokf_core::{CacheMode, NewOptions, new};

use crate::common;

/// `API_SCHEMA` describes parts keyed `CODE-n` under a numbered parent,
/// criteria keyed `CODE-n_AC-m` under each part, and properties keyed
/// `CODE_P-n`.
const API_SCHEMA: &str = r"---
type: Schema
id: schema-api
description: Parts, criteria, and properties, all keyed by the code.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Api
  code:
    pattern: '^[A-Z]{1,10}$'
sections:
  - heading: { from: title }
    level: 1
    blocks: []
  - heading: 1 Interface
    level: 2
    rule-id: interface
    blocks: []
  - heading:
      template: '${:int}.${:int} ${id:requirement-id} ${}'
      key: id
      key-derives-from: { from: code, separator: '-' }
    level: 3
    repeat: true
    parent: interface
    number-from-parent: true
    rule-id: parts
    blocks:
      - kind: bullet-list
        each:
          template: '${id:criterion-id}: ${}'
          key: id
          key-derives-from: { rule: parts, separator: '_' }
  - heading: 2 Properties
    level: 2
    blocks:
      - kind: bullet-list
        each:
          template: '${id:property-id}: ${}'
          key: id
          key-derives-from: { from: code, separator: '_' }
````
";

/// The example of `API_SCHEMA`.
const API_EXAMPLES: crate::common::Examples = &[(
    "",
    r#"---
type: Api
id: api-example
title: Api example
code: LINK
---

# Api example

## 1 Interface

### <a id="link-1"></a>1.1 LINK-1 Follow a link

- <a id="link-1_ac-1"></a>LINK-1_AC-1: THE API SHALL redirect a known short code.

## 2 Properties

- <a id="link_p-1"></a>LINK_P-1: FOR ANY valid URL, THE API SHALL redirect to it.
"#,
)];
const GOOD: &str = "---\ntype: Api\nid: links\ntitle: Links\ncode: LINK\n---\n\n# Links\n\n## 1 Interface\n\n### 1.1 LINK-1 Follow a link\n\n- LINK-1_AC-1: THE API SHALL redirect a known short code.\n\n### 1.2 LINK-2 Create a link\n\n- LINK-2_AC-1: THE API SHALL return a new short code.\n\n## 2 Properties\n\n- LINK_P-1: FOR ANY valid URL, THE API SHALL redirect to it.\n";

fn tree(doc: &str) -> TempTree {
    let tree = TempTree::clean_with(&[
        ("knowledge/links.md", doc),
        (".sokf/formats.yaml", crate::common::requirement_formats()),
    ]);
    tree.write_schema("knowledge/schemas/api.schema.md", API_SCHEMA, API_EXAMPLES);
    tree
}

/// `errors` returns the errors on the document, its schema, and the
/// schema's example, after `--fix` writes the anchors and the index.
fn errors(tree: &TempTree) -> Vec<String> {
    errors_on(tree, &["links.md", "api.schema.md", "api.example.md"])
}

/// `errors_on` returns the errors on the files named `names`, after `--fix`
/// writes the anchors and the index, and asserts that a second run fixes
/// nothing.
fn errors_on(tree: &TempTree, names: &[&str]) -> Vec<String> {
    let errors = tree
        .validate(true, CacheMode::Off)
        .errors
        .iter()
        .filter(|f| names.contains(&f.path.file_name()))
        .map(lined)
        .collect();
    fixes_nothing(tree);
    errors
}

/// `fixes_nothing` runs `--fix` again, and asserts that the run fixes
/// nothing.
fn fixes_nothing(tree: &TempTree) {
    let again = tree.validate(true, CacheMode::Off);
    assert!(again.fixes.is_empty(), "{}", json(&again));
}

#[test]
fn keys_that_derive_from_the_frontmatter_and_the_heading_pass() {
    let t = tree(GOOD);
    assert!(errors(&t).is_empty(), "{:?}", errors(&t));
}

#[test]
fn a_heading_key_and_a_key_that_do_not_take_the_code_are_reported() {
    let doc = GOOD
        .replace("1.2 LINK-2", "1.2 CORE-2")
        .replace("LINK-2_AC-1", "CORE-2_AC-1")
        .replace("LINK_P-1", "LNK_P-1");
    let got = errors(&tree(&doc));
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got[0].contains(
            "key `CORE-2` derives from `CORE`, which is not `LINK`, the value of the frontmatter `code`"
        ),
        "{got:?}"
    );
    assert!(
        got[1].contains("key `LNK_P-1` derives from `LNK`, which is not `LINK`, the value of the frontmatter `code`"),
        "{got:?}"
    );
}

// The key of a criterion under a heading derives from the heading key, not
// from the code: the heading key is the prefix of the criterion's key.
// Validation checks each key against its own derivation.
#[test]
fn a_key_under_a_heading_derives_from_a_heading_key() {
    let doc = GOOD.replace("LINK-2_AC-1", "LINK-9_AC-1");
    let got = errors(&tree(&doc));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0]
            .contains("key `LINK-9_AC-1` derives from `LINK-9`, which is not a key of set `parts`"),
        "{got:?}"
    );
}

// A new document of a schema whose keys derive from the code captures no
// key, so it reports only what its writer has still to write.
#[test]
fn a_new_document_of_derived_keys_lacks_only_what_its_writer_writes() {
    let t = tree(GOOD);
    let made = new(
        &t.root(),
        &NewOptions {
            cwd: t.dir().join("knowledge"),
            id: Some("more".into()),
            write: true,
            ..new_options(t.dir(), "Api")
        },
    )
    .unwrap();
    let report = t.validate(true, CacheMode::Off);
    assert_eq!(
        not_missing(&report, made.path.as_str()),
        Vec::<String>::new(),
        "{}",
        json(&report)
    );
    fixes_nothing(&t);
}

/// `BUG_SCHEMA` keys each level-2 heading `CODE-n`, where the code `CE-BUG`
/// contains the separator `-` of the derivation.
const BUG_SCHEMA: &str = r"---
type: Schema
id: schema-bugset
description: Bugs, each a heading keyed by a code that contains the separator.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Bugset
  code:
    pattern: '^[A-Z]+(?:-[A-Z]+)*$'
sections:
  - heading: { from: title }
    level: 1
    blocks: []
  - heading:
      pattern: '^(?<id>[A-Z]+(?:-[A-Z]+)*-[0-9]+) .+$'
      key: id
      key-derives-from: { from: code, separator: '-' }
    level: 2
    repeat: true
    blocks: []
````
";

/// The example of `BUG_SCHEMA`.
const BUG_EXAMPLES: crate::common::Examples = &[(
    "",
    r#"---
type: Bugset
id: bugset-example
title: Bugset example
code: CE-BUG
---

# Bugset example

## <a id="ce-bug-1"></a>CE-BUG-1 First part
"#,
)];
const BUGS: &str = "---\ntype: Bugset\nid: cache-bugs\ntitle: Cache bugs\ncode: CE-BUG\n---\n\n# Cache bugs\n\n## CE-BUG-1 First part\n\n## CE-BUG-2 Second part\n";

fn bug_tree(doc: &str) -> TempTree {
    let tree = TempTree::clean_with(&[
        ("knowledge/cache-bugs.md", doc),
        (".sokf/formats.yaml", crate::common::requirement_formats()),
    ]);
    tree.write_schema(
        "knowledge/schemas/bugset.schema.md",
        BUG_SCHEMA,
        BUG_EXAMPLES,
    );
    tree
}

// A key derives from a code that contains the separator: `CE-BUG-1` is the
// code `CE-BUG`, the separator, and `1`. A key that starts with another
// code is still reported.
#[test]
fn a_key_derives_from_a_code_that_contains_the_separator() {
    let names = ["cache-bugs.md", "bugset.schema.md", "bugset.example.md"];
    let got = errors_on(&bug_tree(BUGS), &names);
    assert!(got.is_empty(), "{got:?}");
    let got = errors_on(
        &bug_tree(&BUGS.replace("## CE-BUG-2", "## CE-FIX-2")),
        &names,
    );
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains(
            "key `CE-FIX-2` derives from `CE-FIX`, which is not `CE-BUG`, the value of the frontmatter `code`"
        ),
        "{got:?}"
    );
}

// A new document of a schema whose code contains the separator lacks only
// what its writer writes.
#[test]
fn a_new_document_of_a_code_with_the_separator_lacks_only_what_its_writer_writes() {
    let t = bug_tree(BUGS);
    let made = new(
        &t.root(),
        &NewOptions {
            cwd: t.dir().join("knowledge"),
            id: Some("more-bugs".into()),
            write: true,
            ..new_options(t.dir(), "Bugset")
        },
    )
    .unwrap();
    let report = t.validate(true, CacheMode::Off);
    assert_eq!(
        not_missing(&report, made.path.as_str()),
        Vec::<String>::new(),
        "{}",
        json(&report)
    );
    fixes_nothing(&t);
}

/// `PREFIX_SCHEMA` lists codes, and keys each part `CODE-n` from one of the
/// codes, so that both `CE` and `CE-BUG` are allowed prefixes.
const PREFIX_SCHEMA: &str = r"---
type: Schema
id: schema-codeset
description: Codes, and parts keyed by one of the codes.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Codeset
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: bullet-list
        rule-id: codes
        each:
          pattern: '^Code (?<c>[A-Z]+(?:-[A-Z]+)*)$'
          key: c
  - heading: Parts
    level: 2
    blocks:
      - kind: bullet-list
        each:
          pattern: '^(?<id>[A-Z]+(?:-[A-Z]+)*-[0-9]+) .+$'
          key: id
          key-derives-from: { rule: codes, separator: '-' }
````
";

/// The example of `PREFIX_SCHEMA`.
const PREFIX_EXAMPLES: crate::common::Examples = &[(
    "",
    r#"---
type: Codeset
id: codeset-example
title: Codeset example
---

# Codeset example

- <a id="ce"></a>Code CE

## Parts

- <a id="ce-1"></a>CE-1 First part
"#,
)];
// When both `CE` and `CE-BUG` are allowed prefixes, `CE-BUG-1` derives
// from the longer, and `CE-2` from `CE`.
#[test]
fn a_key_that_two_prefixes_start_derives_from_the_longer() {
    let doc = "---\ntype: Codeset\nid: codes\ntitle: Codes\n---\n\n# Codes\n\n- Code CE\n- Code CE-BUG\n\n## Parts\n\n- CE-BUG-1 First part\n- CE-2 Second part\n";
    let t = TempTree::clean_with(&[
        (".sokf/formats.yaml", crate::common::requirement_formats()),
        ("knowledge/codes.md", doc),
    ]);
    t.write_schema(
        "knowledge/schemas/codeset.schema.md",
        PREFIX_SCHEMA,
        PREFIX_EXAMPLES,
    );
    let got = errors_on(&t, &["codes.md", "codeset.schema.md", "codeset.example.md"]);
    assert!(got.is_empty(), "{got:?}");
}
