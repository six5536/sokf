---
type: Schema
id: schema-grammar
title: Grammar schema
description: The usage guide that sits beside the grammar file of the schema extension of SOKF (Superdev Open Knowledge Format) and shows how to write text that the grammar accepts.
---

```yaml
line-limit: 0

asset-files: /sokf-spec/sokf.tramlines.yaml

frontmatter:
  type:
    const: Grammar
  version:
    template: "${:int}.${:int}"

# A section body holds any of the following blocks, in any order and any
# number of times. Every fence has a language tag.
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
      - kind: bullet-list
        each:
          template: "[${}](#${:int})"

  - heading: { template: "${n:int}. ${}", key: n }
    level: 2
    repeat: true
    subheadings-open: true
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
      - kind: bullet-list
        optional: true
        repeat: true
      - kind: numbered-list
        optional: true
        repeat: true
      - kind: blockquote
        optional: true
        repeat: true
      - kind: table
        optional: true
        repeat: true
        columns: []
        columns-open: true
      - kind: code
        optional: true
        repeat: true
        lang: any
```

A grammar guide explains the grammar file beside it one construct at a time, so that a writer can write text that the grammar accepts without reading the grammar first. The grammar file is the authority, and the guide says so: where the two differ, the grammar is right. The guide is the sidecar of its grammar file, so its `resource` is that file. Set `version` to the `version` of the grammar file, so that a reader knows which grammar the guide describes.

# ${title}

Say who the guide is for, what the grammar governs, and which documents define what the grammar leaves out, such as what a program does with the text once it has read it. Then list the sections, each linked by its number.

## ${n:int}. ${}

Explain one construct in each section, with an example of text that the construct accepts, and tag each code block with the language of that text. The number of a section is its key, so the guide cites a section as §5, and a link reaches it with the anchor `#5`. A guide usually ends with the mistakes that writers make most often and a table of every keyword.
