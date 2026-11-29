---
type: Schema
id: subsystem
title: Subsystem
---

# Subsystem

````yaml
line-limit: 0
frontmatter:
  type:
    const: Subsystem
links:
  - rel: depends-on
    min: 0
  - rel: references
    min: 0
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
````
