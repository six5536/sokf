---
type: Schema
id: schema-sokf-format-specification
title: SOKF format specification schema
description: This schema shapes the one document that specifies the SOKF format. It requires each rule to be a criterion in the EARS (Easy Approach to Requirements Syntax) form, and it sets the title, the opening sentence, the sentence about how rules are stated, and the conformance sentence word for word.
---

```yaml
line-limit: 0

frontmatter:
  type:
    const: SokfFormatSpecification
  id:
    const: sokf-format-spec
  title:
    const: "SOKF: Format specification"
  description: {}
  version:
    template: "${:int}.${:int}"
  status:
    enum: [draft, stable]

types:
  sokf-rule-id: 'SOKF_FORMAT_\d+'
  sokf-subject:
    - knowledge store
    - manifest
    - store identity
    - document
    - frontmatter
    - body
    - source
    - link
    - body link
    - schema
    - Schema document
    - additional file
    - asset
    - sidecar
    - repository file
    - index
    - label
    - fragment
    - slug
    - canonical form
    - key
    - anchor
    - definition block
    - include block
    - region
    - marker
    - trust tier
    - actor
    - role
    - validator
    - agent
    - human
    - writer
    - process
    - consumer

formats:
  sokf-criterion:
    key: id
    variants:
      ubiquitous:
        template: "${id:sokf-rule-id} [ubiquitous]: the ${:sokf-subject} SHALL ${}."
        example: "SOKF_FORMAT_1 [ubiquitous]: the manifest SHALL declare a slug `name` and a slug `scope`."
      event:
        template: "${id:sokf-rule-id} [event]: WHEN ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_FORMAT_2 [event]: WHEN an agent rewrites the content of a document, the agent SHALL keep each `verified` entry unchanged, byte for byte."
      state:
        template: "${id:sokf-rule-id} [state]: WHILE ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_FORMAT_3 [state]: WHILE a document is in a path-enforced state, the document SHALL be in the directory that its state maps to."
      unwanted:
        template: "${id:sokf-rule-id} [unwanted]: IF ${}, THEN the ${:sokf-subject} SHALL ${}."
        example: "SOKF_FORMAT_4 [unwanted]: IF a link resolves to no document, THEN the consumer SHALL show the link as a broken edge."
      optional:
        template: "${id:sokf-rule-id} [optional]: WHERE ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_FORMAT_5 [optional]: WHERE a validator offers a fix for a document, the validator SHALL run the fix before it checks the document."
      complex-event:
        template: "${id:sokf-rule-id} [complex]: WHILE ${}, WHEN ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_FORMAT_6 [complex]: WHILE a sidecar is in a path-enforced state, WHEN its state changes, the writer SHALL keep the sidecar beside its asset."
      complex-unwanted:
        template: "${id:sokf-rule-id} [complex]: WHILE ${}, IF ${}, THEN the ${:sokf-subject} SHALL ${}."
        example: "SOKF_FORMAT_7 [complex]: WHILE a writer copies a document, IF the copy has the original's id, THEN the writer SHALL give the copy a new id."
    prohibited-patterns:
      - pattern: '\b([Ss]hould|[Mm]ust|[Ww]ill|[Mm]ay|[Mm]ight|[Cc]an)\b'
        message: "The line uses no weak modal verb, such as should, must, will, may, might, or can."
      - pattern: '\bSHALL\b.*\bSHALL\b'
        message: "The line holds one SHALL."
      - pattern: '\b([Ff]ast|[Qq]uickly|[Ee]asy|[Ee]asily|[Uu]ser-friendly|[Aa]ppropriate|[Aa]s needed)\b'
        message: "The line uses no vague word, such as fast, easy, appropriate, or as needed."
      - pattern: '\betc\.'
        message: "The line ends no list with etc."
      - pattern: "and/or"
        message: "The line uses no and/or."
      - pattern: '\bSHALL (NOT )?be (\w+ed|\w+[^p\W]en|\w+wn|sent|kept|built|left|lost|made|read|set|put|held|told|found|sold|run|done|shut|meant|spent|paid|laid|said|brought|bought|caught|taught|thought)\b'
        message: "A criterion states its response in the active voice."

sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        rules:
          - text: "This specification defines the Superdev Open Knowledge Format (SOKF): what a knowledge store is, and what its files hold."
            rule-id: defining-sentence
            max:
              {
                hard: 1,
                when-at-limit: "Write anything more as informative paragraphs after the fixed sentence.",
              }
          - pattern: "."
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: bullet-list
        each:
          template: "[${}](#${:slug})"
  - heading: About this specification
    level: 2
    blocks:
      - kind: prose
        max: { hard: 1, when-at-limit: "Put any other text in the section that it concerns." }
        each:
          text: "Each normative rule of this specification is a criterion in the EARS (Easy Approach to Requirements Syntax) form, with a key of the form `SOKF_FORMAT_n`."
  - heading: "1. Terminology"
    level: 2
    rule-id: section-1
    blocks:
      - kind: bullet-list
        each:
          template: "`${name}` - ${}"
          key: name
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
  - heading: "2. SOKF knowledge store structure"
    level: 2
    rule-id: section-2
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "3. Documents"
    level: 2
    rule-id: section-3
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: { template: "3.${:int} ${}" }
    level: 3
    parent: section-3
    optional: true
    repeat: true
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "4. Write classes"
    level: 2
    rule-id: section-4
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "5. Identity"
    level: 2
    rule-id: section-5
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "6. Sources"
    level: 2
    rule-id: section-6
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "7. Verification"
    level: 2
    rule-id: section-7
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "8. Relationships"
    level: 2
    rule-id: section-8
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: { template: "8.${:int} ${}" }
    level: 3
    parent: section-8
    optional: true
    repeat: true
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "9. Paths, generated blocks, and markers"
    level: 2
    rule-id: section-9
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: { template: "9.${:int} ${}" }
    level: 3
    parent: section-9
    optional: true
    repeat: true
    blocks-ordered: false
    blocks:
      - kind: prose
        optional: true
        repeat: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "10. Conformance"
    level: 2
    rule-id: section-10
    blocks:
      - kind: prose
        rules:
          - text: "A knowledge store conforms to SOKF when it meets each criterion of this specification and of the [schema specification][sokf:sokf-schema-spec] that applies to it."
            rule-id: conformance-sentence
            max:
              {
                hard: 1,
                when-at-limit: "Write anything more as informative paragraphs after the fixed sentence.",
              }
          - pattern: "."
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
      - kind: prose
        optional: true
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
      - kind: bullet-list
        optional: true
        repeat: true
        rules:
          - format: sokf-criterion
            unique: repository
            min: 0
          - template: "`${}` - ${}"
            min: 0
            prohibited-patterns:
              [
                {
                  pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                  message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
                },
              ]
  - heading: "11. Versioning"
    level: 2
    rule-id: section-11
    blocks:
      - kind: prose
        each:
          pattern: "."
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
```

The format specification defines what a knowledge store is and what its files hold, for the people who build a validator or another consumer, and for the writers who look after a store. It is the only document of its type, so its schema fixes its title, its id, its sections, and the sentences that say what it defines, how it states its rules, and when a store conforms. Set `version` to the version of SOKF that the document defines, and `status` to `draft` while that version can still change, and to `stable` once it is fixed.

Each normative rule is a criterion in the EARS form, with a key `SOKF_FORMAT_n`. Give a new criterion the next free number, and never reuse the number of a removed one, because the code, the tests, and other documents cite criteria by their keys. The subject of a criterion is the thing that conforms or the role that the rule binds, and section 1 defines it as a term. A new subject needs both its term in section 1 and its name in the schema's type `sokf-subject`, against which the format of a criterion checks each subject.

Everything that isn't a criterion is informative. Prose explains the rules of its section and gives their reasons, and a sentence that says what has to be true belongs in a criterion instead, because only a criterion has a key that the code and the tests can cite. A code block illustrates a criterion, with a manifest or the frontmatter of a document for instance, and states no rule of its own. A named list takes the place of a table: introduce it with a sentence, and start each item with the name of one thing in backticks, then say what it is, with each further fact in a sentence of its own. Put a paragraph or a code block between two lists, because two lists in a row read as one.

Keep the numbers of the sections and their subsections, because the code and other documents cite them, as in §9.3.

# ${title}

After the fixed sentence, say what SOKF is and what it is for. Then list the sections, each with its number, as its heading has it.

## About this specification

The section holds its fixed sentence and nothing else.

## 1. Terminology

Define each term of the specification in an item of its own: the term in backticks, then what it is.

## 2. SOKF knowledge store structure

State the rules for the layout of a store: its root, its manifest, the identity that the manifest gives it, and the directory of its schemas.

## 3. Documents

State the rules for a document as a file: its frontmatter, its body, and the fields that every document shares.

### 3.${:int} ${}

Give one topic of the section, such as the descriptions or the attribution labels, a subsection of its own, numbered within the section.

## 4. Write classes

State who writes each frontmatter field and each key of the manifest.

## 5. Identity

State the rules for the id of a document.

## 6. Sources

State the rules for the `sources` of a document and for the footnotes that cite them.

## 7. Verification

State the rules for the `verified` entries of a document, and for the trust tier that a consumer derives from them.

## 8. Relationships

State the rules for the links of a document and the edges that a consumer builds from them.

### 8.${:int} ${}

Give each kind of reference, such as a body link, a reference to another store, or a citation of part of a document, a subsection of its own, numbered within the section.

## 9. Paths, generated blocks, and markers

State the rules for paths and globs, which the subsections build on.

### 9.${:int} ${}

Give each kind of generated text, and the markers and the regions of a file, a subsection of its own, numbered within the section, because other documents cite one as §9.3 for the include blocks.

## 10. Conformance

After the fixed sentence, list the faults that a consumer accepts, because a consumer reads a knowledge store even when the store has faults.

## 11. Versioning

Say where the change history of the format is.
