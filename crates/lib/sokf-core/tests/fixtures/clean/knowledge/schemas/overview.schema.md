---
type: Schema
id: schema-overview
title: Overview Schema
description: An overview that materializes other documents.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Overview
links:
  - rel: references
    min: 0
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
      - kind: include
        repeat: true
````
