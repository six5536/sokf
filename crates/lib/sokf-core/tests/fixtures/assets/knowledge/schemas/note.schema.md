---
type: Schema
id: schema-note
title: Note Schema
description: A note.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Note
links:
  - rel: has-part
    min: 0
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
      - kind: image
        optional: true
        repeat: true
        source-pattern: '^/knowledge/media/'
      - kind: include
        optional: true
        repeat: true
````
