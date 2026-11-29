//! The examples of the schemas that the tests of `new` write, kept in a
//! module of their own so that `new.rs` stays within the length of a file.

/// The example of `BOUND_SCHEMA`.
pub(super) const BOUND: crate::common::Examples = &[(
    "",
    r"---
type: Boundp
id: boundp-example
title: Example
links:
  - rel: part-of
    to: target-id
  - rel: relates-to
    to: target-id
---

# Example

Example
",
)];

/// The examples of the schema of images whose id takes the slug of the
/// asset.
pub(super) const SLUGGED_IMAGE: crate::common::Examples = &[
    (
        "draft",
        r"---
type: Image
id: img-example
title: Example
resource: /knowledge/media/draft/flowers.png
state: draft
---

Flowers on the kitchen table.
",
    ),
    (
        "published",
        r"---
type: Image
id: img-example
title: Example
resource: /knowledge/media/published/flowers.png
state: published
---

Flowers on the kitchen table.
",
    ),
];

/// The example of the schema of notes whose paragraph holds the title.
pub(super) const TITLED_NOTE: crate::common::Examples = &[(
    "",
    r"---
type: Note
id: note-example
title: Groceries
---

# Groceries

Groceries
",
)];

/// The examples of the schema of issues whose id holds their kind.
pub(super) const KIND_ISSUE: crate::common::Examples = &[
    (
        "open-bug",
        r"---
type: Issue
id: issue-001-bug-example
title: Example
state: open
kind: bug
links:
  - rel: implements
    to: target-id
---

# Example

The index writer drops the entry of a moved file.

## Reproduction

1. Move a document with `--fix`.
",
    ),
    (
        "open-feature",
        r"---
type: Issue
id: issue-001-feature-example
title: Example
state: open
kind: feature
links:
  - rel: implements
    to: target-id
---

# Example

The index writer drops the entry of a moved file.
",
    ),
    (
        "closed-bug",
        r"---
type: Issue
id: issue-001-bug-example
title: Example
state: closed
kind: bug
links:
  - rel: implements
    to: target-id
---

# Example

The index writer drops the entry of a moved file.

## Reproduction

1. Move a document with `--fix`.

## Conclusion

The move now rewrites both indexes it touches.
",
    ),
    (
        "closed-feature",
        r"---
type: Issue
id: issue-001-feature-example
title: Example
state: closed
kind: feature
links:
  - rel: implements
    to: target-id
---

# Example

The index writer drops the entry of a moved file.

## Conclusion

The move now rewrites both indexes it touches.
",
    ),
];

/// The example of `BOUND_SCHEMA` without its required link.
pub(super) const UNLINKED: crate::common::Examples = &[(
    "",
    r"---
type: Boundp
id: boundp-example
title: Example
links:
  - rel: relates-to
    to: target-id
---

# Example

Example
",
)];

/// The examples of the schema of images whose heading reads the path of
/// the asset.
pub(super) const HEADED_IMAGE: crate::common::Examples = &[
    (
        "draft",
        r"---
type: Image
id: image-example
title: Image example
resource: /knowledge/media/draft/flowers.png
state: draft
---

# /knowledge/media/draft/flowers.png

Flowers on the kitchen table.
",
    ),
    (
        "published",
        r"---
type: Image
id: image-example
title: Image example
resource: /knowledge/media/published/flowers.png
state: published
---

# /knowledge/media/published/flowers.png

Flowers on the kitchen table.
",
    ),
];
