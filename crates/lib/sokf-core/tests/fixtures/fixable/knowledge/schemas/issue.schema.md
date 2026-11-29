---
type: Schema
id: schema-issue
title: Issue Schema
description: An issue tracked through its lifecycle.
---

````yaml
line-limit: 200
root: /knowledge/issues
lifecycle:
  - { key: state, states: [open, closed], path: true }
  - { key: kind, states: [bug, feature] }
frontmatter:
  type:
    const: Issue
  id:
    template: "issue-${:seq}-${:slug}"
links:
  - rel: implements
    to-type: Decision
    min: 0
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
  - heading: Reproduction
    level: 2
    only: { kind: bug }
    blocks:
      - kind: numbered-list
  - heading: Conclusion
    level: 2
    only: { state: closed }
    blocks:
      - kind: prose
````
