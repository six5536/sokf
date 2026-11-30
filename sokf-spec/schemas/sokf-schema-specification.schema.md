---
type: Schema
id: schema-sokf-schema-specification
title: SOKF schema specification schema
description: "This schema governs the one document that specifies SOKF schemas: its rules are criteria in the EARS (Easy Approach to Requirements Syntax) form, and some of its sections hold fixed sentences."
---

```yaml
line-limit: 0

frontmatter:
  type:
    const: SokfSchemaSpecification
  id:
    const: sokf-schema-spec
  title:
    const: "SOKF: Schema specification"
  description: {}
  version:
    template: "${:int}.${:int}"
  status:
    enum: [draft, stable]

types:
  sokf-rule-id: 'SOKF_SCHEMA_\d+'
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
    - unit
    - template
    - placeholder
    - lifecycle
    - dimension
    - example
    - skeleton

formats:
  sokf-criterion:
    key: id
    variants:
      ubiquitous:
        template: "${id:sokf-rule-id} [ubiquitous]: the ${:sokf-subject} SHALL ${}."
        example: "SOKF_SCHEMA_1 [ubiquitous]: the schema SHALL declare `root` where it declares a path-enforced dimension."
      event:
        template: "${id:sokf-rule-id} [event]: WHEN ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_SCHEMA_2 [event]: WHEN an agent rewrites the content of a document, the agent SHALL keep each `verified` entry byte for byte."
      state:
        template: "${id:sokf-rule-id} [state]: WHILE ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_SCHEMA_3 [state]: WHILE a document is in a path-enforced state, the document SHALL be in the directory derived from its states."
      unwanted:
        template: "${id:sokf-rule-id} [unwanted]: IF ${}, THEN the ${:sokf-subject} SHALL ${}."
        example: "SOKF_SCHEMA_4 [unwanted]: IF a link resolves to no document, THEN the consumer SHALL show the link as a broken edge."
      optional:
        template: "${id:sokf-rule-id} [optional]: WHERE ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_SCHEMA_5 [optional]: WHERE a validator offers a fix, the validator SHALL run the fix before it checks the document."
      complex-event:
        template: "${id:sokf-rule-id} [complex]: WHILE ${}, WHEN ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_SCHEMA_6 [complex]: WHILE a sidecar is in a path-enforced state, WHEN its state changes, the writer SHALL move the sidecar with its asset."
      complex-unwanted:
        template: "${id:sokf-rule-id} [complex]: WHILE ${}, IF ${}, THEN the ${:sokf-subject} SHALL ${}."
        example: "SOKF_SCHEMA_7 [complex]: WHILE a writer copies a document, IF the copy has the id of the original, THEN the writer SHALL give the copy a new id."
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
          - text: "This specification defines the schemas of the Superdev Open Knowledge Format (SOKF): how a schema constrains the documents of a knowledge store."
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
          text: "Each normative rule of this specification is a criterion in the EARS (Easy Approach to Requirements Syntax) form, with a key of the form `SOKF_SCHEMA_NUMBER`, where `NUMBER` is the number of the criterion. The descriptions of the keys in the tramlines-md grammar and in the [SOKF schema extension][sokf:sokf-extension] are normative."
  - heading: "1. Terminology"
    level: 2
    rule-id: section-1
    blocks:
      - kind: prose
        max: { hard: 1, when-at-limit: "Define each term in an item of the list that follows." }
        each:
          text: "This specification uses the terms of the [format specification][sokf:sokf-format-spec], and adds these:"
      - kind: bullet-list
        each:
          template: "`${name}`: ${}"
          key: name
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
  - heading: "2. Schema documents"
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
          - template: "`${}`: ${}"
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
  - heading: "3. What a schema governs"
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
          - template: "`${}`: ${}"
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
  - heading: "4. Rules"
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
          - template: "`${}`: ${}"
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
  - heading: "5. New documents and examples"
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
          - template: "`${}`: ${}"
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
  - heading: "6. Lifecycle"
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
          - template: "`${}`: ${}"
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
  - heading: "7. Templates"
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
          - template: "`${}`: ${}"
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
  - heading: "8. Id templates"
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
          - template: "`${}`: ${}"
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
  - heading: "9. Schema terms"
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
          - template: "`${}`: ${}"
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
```

The schema specification defines how a schema constrains the documents of a knowledge store, for the people and the agents who write schemas, and for the validators that check documents against them. It is the only document of its type, so its schema fixes its title, its id, its sections, and the sentences that say what it defines, how it states its rules, and whose terms it uses. Set `version` to the version of SOKF that the document defines, and `status` to `draft` while that version can still change, and to `stable` once it is fixed.

Each normative rule is a criterion in the EARS form, with a key `SOKF_SCHEMA_NUMBER`. Give a new criterion the next free number, and never reuse the number of a removed one, because other documents and the code cite criteria by their keys. The subject of a criterion is the thing that conforms or the role that the rule binds, and it is a term of section 1 or of the format specification. A new subject needs its name in the schema's type `sokf-subject` too, against which the format of a criterion checks each subject.

Everything that isn't a criterion is informative. Prose explains a rule, and a sentence that says what has to be true belongs in a criterion instead, because only a criterion is normative. A code block shows an example of a rule and adds no rule of its own. A named list takes the place of a table: introduce it with a sentence, and start each item with the name of one thing in backticks, then a colon and what it is, with each further fact in a sentence of its own. Put a paragraph or a code block between two lists, because two lists in a row read as one.

Keep the numbers of the sections, because the specification and the documents that cite it refer to a section by its number, as in §7.

# ${title}

After the fixed sentence, say what SOKF is and what a schema does for a store. Then list the sections, each with its number, as its heading has it.

## About this specification

The section holds its fixed text and nothing else.

## 1. Terminology

After the fixed sentence, define each term that the specification adds to those of the format specification, in an item of its own: the term in backticks, a colon, and what it is.

## 2. Schema documents

State how a Schema document holds its schema, its guidance, and the examples beside it.

## 3. What a schema governs

State the ways in which a schema names the files that it governs, and the rules for each of them.

## 4. Rules

State how a document conforms to its schema, and which of its links and citations count towards the entries of the schema.

## 5. New documents and examples

State how a tool derives the skeleton of a new document, how the validator checks the examples and the guidance of a schema, and which markers a document can keep from an earlier tool.

## 6. Lifecycle

State how a schema declares a lifecycle, how a document records its state in each dimension, and how a path-enforced state decides the directory of the document.

## 7. Templates

State how a rule fixes the shape of a unit with a text, a template, or a pattern, and which types a placeholder can have.

## 8. Id templates

State how a schema constrains the id of a document with a template or a const, and how a tool fills in the template.

## 9. Schema terms

List the keys that the SOKF schema extension adds to the terms of the tramlines-md grammar.
