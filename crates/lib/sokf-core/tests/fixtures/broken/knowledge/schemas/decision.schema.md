---
type: Schema
id: schema-decision
title: Decision Schema
description: One architectural decision.
---

````yaml
line-limit: 120
frontmatter:
  type:
    const: Decision
sections:
  - heading: { from: title }
    level: 1
    blocks: []
  - heading: Context
    level: 2
    renamed-from: [Background]
    blocks:
      - kind: prose
        max: { hard: 2, when-at-limit: "Put the history of the forces in a document of its own." }
  - heading: Decision
    level: 2
    blocks:
      - kind: prose
  - heading: Consequences
    level: 2
    blocks:
      - kind: bullet-list
        max: { hard: 8, when-at-limit: "Split the decision into smaller decisions." }
prohibited-patterns:
  - pattern: '\bTODO\b'
    message: 'A finished document contains no TODO.'
````
