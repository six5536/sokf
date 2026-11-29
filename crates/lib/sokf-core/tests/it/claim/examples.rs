//! The examples of the schemas that the tests of `claim` write, kept in a
//! module of their own so that `claim.rs` stays within the length of a file.

/// The example of `SHAPES_SCHEMA`.
pub(super) const SHAPES: crate::common::Examples = &[(
    "",
    r"---
type: Shapes
id: shapes-example
title: Shapes example
---

# Shapes example

## Optional Quote

> NOTE: one

> WARNING: one

## Tagged Code

```yaml
a: 1
```

```text
done
```

## Closing List

- STEP one

- DONE one

## Grouped

CLAIM one

> One quoted line.

CLOSE one

## Free Order

> NOTE: one

> WARNING: one

## Bounded Run

ASIDE one

CLAIM one
",
)];

/// The example of `STRAY_SCHEMA`.
pub(super) const STRAY: crate::common::Examples = &[(
    "",
    r"---
type: Stray
id: stray-example
title: Stray example
---

# Stray example

## In The Way

```text
done
```

## Nothing Fits

```text
done
```
",
)];

/// The example of `REFUSAL_SCHEMA`.
pub(super) const REFUSAL: crate::common::Examples = &[(
    "",
    r"---
type: Refusal
id: refusal-example
title: Refusal example
---

# Refusal example

## Tagged

```yaml
a: 1
```

```text
done
```

## Warned

> One.

> WARNING: one
",
)];

/// The example of `LEAK_SCHEMA`.
pub(super) const LEAK: crate::common::Examples = &[(
    "",
    r#"---
type: Leak
id: leak-example
title: Leak example
---

# Leak example

- NEVER-1: this line

- <a id="ac-1"></a>AC-1: the one item
"#,
)];

/// The example of `BOUNDED_SCHEMA`.
pub(super) const BOUNDED: crate::common::Examples = &[(
    "",
    r"---
type: Bounded
id: bounded-example
title: Bounded example
---

# Bounded example

ASIDE one

CLAIM one
",
)];

/// The example of `GROUP_RUN_SCHEMA`.
pub(super) const GROUP_RUN: crate::common::Examples = &[(
    "",
    r"---
type: GroupRun
id: group-run-example
title: Group run example
---

# Group run example

A one

B one
",
)];

/// The example of `STORIES_SCHEMA`.
pub(super) const STORIES: crate::common::Examples = &[(
    "",
    include_str!("../../fixtures/schemas/stories.example.md"),
)];
