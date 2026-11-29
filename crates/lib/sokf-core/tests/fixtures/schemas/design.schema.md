---
type: Schema
id: schema-design
title: Design schema
description: A design says how one building block is built, for the tests of a design's scaffold.
---

````yaml
line-limit: 0
root: /knowledge/designs

frontmatter:
  type:
    const: Design
  id:
    template: "design-${:slug}"

sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose

  - heading: Concerns
    level: 2
    optional: true
    rule-id: concerns
    blocks: []

  - heading: { template: '${}' }
    level: 3
    repeat: true
    parent: concerns
    blocks:
      - kind: prose
      - kind: bullet-list
        optional: true
      - kind: group
        optional: true
        repeat: true
        blocks:
          - kind: prose
            max: { soft: 1, when-at-limit: "Say the rest in the paragraphs before the example." }
            each:
              pattern: '^[A-Z`].*:$'
          - kind: code
            lang: any

  - heading: Limits
    level: 2
    optional: true
    blocks:
      - kind: prose
````
