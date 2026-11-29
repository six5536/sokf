//! The examples of the schemas that the tests of `validate` write, kept in a
//! module of their own so that `validate.rs` stays within the length of a file.

/// The examples of `SPEC_SCHEMA`, one for each combination of its states.
pub(super) const SPEC: crate::common::Examples = &[
    (
        "a",
        r#"---
type: Spec
id: spec-example
title: Spec example
mode: a
---

# Spec example

## Items

One line of prose.

- <a id="x-1"></a>X-1 one

## Details

- <a id="x-11"></a>X-1.1 detail
"#,
    ),
    (
        "b",
        r#"---
type: Spec
id: spec-example
title: Spec example
mode: b
---

# Spec example

## Items

- <a id="x-1"></a>X-1 one

## Details

- <a id="x-11"></a>X-1.1 detail
"#,
    ),
];

/// The example of the schema of notes in the other store.
pub(super) const OTHER_NOTE: crate::common::Examples = &[(
    "",
    r"---
type: Note
id: note-example
title: Note example
---

# Note

Milk, bread, and the good coffee.
",
)];

/// The examples of the schema of notes, each of which fails its check: the
/// example of a draft keeps a `sokf:only` marker, and the example of a done
/// note heads its outcome otherwise.
pub(super) const DRAFT_NOTE: crate::common::Examples = &[
    (
        "draft",
        r"---
type: Note
id: note-example
title: Note example
state: draft
---

# Note

<!-- sokf:only state=done -->
Milk, bread, and the good coffee.
",
    ),
    (
        "done",
        r"---
type: Note
id: note-example
title: Note example
state: done
---

# Note

Milk, bread, and the good coffee.

# Wrong

The coffee is in the cupboard.
",
    ),
];

/// The example of the schema of tasks, which has no document yet.
pub(super) const TASK: crate::common::Examples = &[(
    "",
    r"---
type: Task
id: task-0001
title: Task 0001
---
",
)];
