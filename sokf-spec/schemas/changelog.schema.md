---
type: Schema
id: schema-changelog
title: Changelog Schema
description: A changelog records the changes to one specification, with one section for each version and the newest version first, and it is part of the specification that it records.
---

```yaml
line-limit: 0

frontmatter:
  type:
    const: Changelog

links:
  - rel: part-of

types:
  version: '\d+\.\d+'

sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
      - kind: bullet-list
        each:
          template: "[${}](#${:slug})"
  - heading: Notes
    level: 2
    blocks:
      - kind: prose
  - heading: { template: "${v:version}", key: v }
    level: 2
    repeat: true
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
      - kind: bullet-list
        optional: true
        repeat: true
```

A changelog records the changes to one specification, so that a reader who knows one version finds what each later version changes. It is part of that specification, which its one `part-of` link names, so cite the specification's sections and criteria rather than restate them.

# ${title}

Name the specification whose changes the changelog records, and list the sections, so that a reader sees every version before reading any of them.

## Notes

State the versioning rule, which says which versions can break compatibility. It comes before the versions, because a reader needs the rule to read them.

## ${v:version}

Say what the version changes and what each change breaks, so that a reader knows whether a document or a program that conformed to the version before still conforms. Give each change, and each thing that it breaks, a sentence or an item of its own, and start an item with the name of the section or the criterion that changed. To amend a version that is already out, add an item to its section that says what changed, without a date.
