---
type: Decision
id: decision-example
title: Decision example
---

# Decision example

## Context

The index grows faster than a reader can scan it.

## Decision

Every directory carries a generated index.

## Consequences

- An agent reads the index before it reads a document.
