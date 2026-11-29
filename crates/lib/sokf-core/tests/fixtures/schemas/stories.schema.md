---
type: Schema
id: schema-stories
title: Stories schema
description: A Stories document holds the stories for one user goal, and each story links the contracts that deliver it.
---

````yaml
line-limit: 0
root: /knowledge/stories


frontmatter:
  type:
    const: Stories
  id:
    template: "stories-${:slug}"
  title: {}
  description: {}

types:
  story-id: 'ST-[1-9][0-9]*'
  article: [A, An]
  user: '[a-z]+(?: [a-z]+)*'

formats:
  user-story:
    patch: true
    key: null # the heading of the story holds its key
    template: 'AS ${:indefinite-article} [${}][sokf:${:ref}], I WANT ${}, SO THAT ${}.'
    example: 'AS A [user][sokf:glossary#user], I WANT to click a file name and line number and see that line in the editor, SO THAT I reach the code in one click.'

sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        max: { hard: 1, when-at-limit: "Put the detail of a need in its story." }
      - kind: bullet-list
        each:
          template: '[${}](#${:slug})'

  - heading:
      template: '${id:story-id} ${:article} ${:user} can ${}'
      key: id
      unique: knowledge
    level: 2
    repeat: true
    rule-id: stories
    blocks:
      - kind: prose
        max: { hard: 1, when-at-limit: "Write a second need as a story of its own." }
        each:
          format: user-story
      - kind: prose
        optional: true
        max: { hard: 1, when-at-limit: "Put the detail in the issue that it links." }
        each:
          pattern: '^Planned: .*\[[^\]]+\]\[sokf:(?:[a-z0-9/-]+:)?issue-[a-z0-9-]+\].*\.$'
      - kind: blockquote
        optional: true
        max: { hard: 1, when-at-limit: "Put more of the cause in the issue that the story serves." }
      - kind: prose
        max: { hard: 1, when-at-limit: "Link each further contract in the same line." }
        each:
          pattern: '^Contracts: \[[A-Z]+\]\[sokf:[^\]]+\](?:, \[[A-Z]+\]\[sokf:[^\]]+\])*\.$'
          to-type: Contract
      - kind: prose
        optional: true
        max: { hard: 1, when-at-limit: "Link each further flow in the same line." }
        each:
          pattern: '^Flows: \[[^\]]+\]\[sokf:(?:[a-z0-9/-]+:)?architecture#[a-z0-9-]+\](?:, \[[^\]]+\]\[sokf:(?:[a-z0-9/-]+:)?architecture#[a-z0-9-]+\])*\.$'
````
