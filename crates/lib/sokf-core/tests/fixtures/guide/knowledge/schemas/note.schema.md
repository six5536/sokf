---
type: Schema
id: schema-note
title: Note Schema
description: A note with a preamble.
---

````yaml
line-limit: 0
root: /knowledge/notes
frontmatter:
  type:
    const: Note
  id:
    template: "note-${:slug}"
preamble:
  blocks:
    - kind: prose
sections:
  - heading: Details
    level: 2
    blocks:
      - kind: bullet-list
        each:
          template: '${id:slug}: ${}'
          key: id
          unique: knowledge
      - kind: code
        optional: true
        min: 0
        lang: any
        max: { hard: 0, when-at-limit: "Describe the code in the note's text." }
````

A note records the quirks of one thing in the house. Its opening paragraph says what the thing is.

## Details

Each detail names one quirk, after the key that a link can cite.
