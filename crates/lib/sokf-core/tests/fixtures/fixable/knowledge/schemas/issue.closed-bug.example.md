---
type: Issue
id: issue-001-example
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
