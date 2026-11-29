---
type: Schema
id: schema-issue
title: Issue Schema
description: An issue, laid out by state and kind.
---

````yaml
line-limit: 200
root: /knowledge/issues
lifecycle:
  - { key: state, states: [open, closed], path: true }
  - { key: kind, states: [bug, feature], path: true }
frontmatter:
  type:
    const: Issue
  id:
    template: "issue-${:seq}-${:slug}"
  reviewers:
    list: true
    optional: true
    only: { state: closed }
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
