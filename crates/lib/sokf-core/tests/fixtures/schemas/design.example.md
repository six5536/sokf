---
type: Design
id: design-example
title: Example
---

# Example

This design describes the cache, which keeps the findings of each check.

## Concerns

### Errors

A read of a row that doesn't parse fails, and the cache drops the row.

A failed write leaves the old row in place:

- A write that the disk refuses fails, and the cache keeps the old row.
- A write of a row that no check produced fails, and the cache stores nothing.

The test `foreign_row` writes a row that no check produced, and checks that the write fails with this error:

```text
no such check
```

## Limits

The cache can't tell a stale row from a fresh one without the hash of its file.
