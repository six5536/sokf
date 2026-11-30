---
type: Schema
id: schema-sokf-validation-specification
title: SOKF Validation Specification Schema
description: "This schema defines the one document that specifies validation in the Superdev Open Knowledge Format (SOKF). The document contains the rules, written as criteria in the EARS (Easy Approach to Requirements Syntax) form, and the fixed text that each document of this type repeats word for word."
---

```yaml
line-limit: 0

frontmatter:
  type:
    const: SokfValidationSpecification
  id:
    const: sokf-validation-spec
  title:
    const: "SOKF: Validation specification"
  description: {}
  version:
    template: "${:int}.${:int}"
  status:
    enum: [draft, stable]

types:
  sokf-rule-id: 'SOKF_VALIDATION_\d+'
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
    - scaffold
    - document check
    - fix
    - failure
    - warning

formats:
  sokf-criterion:
    key: id
    variants:
      ubiquitous:
        template: "${id:sokf-rule-id} [ubiquitous]: the ${:sokf-subject} SHALL ${}."
        example: "SOKF_VALIDATION_2 [ubiquitous]: the validator SHALL treat LF and CRLF as the same line ending in each comparison."
      event:
        template: "${id:sokf-rule-id} [event]: WHEN ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_VALIDATION_14 [event]: WHEN the validator fixes a tree, the validator SHALL rewrite each stale definition block and each stale include block, in dependency order."
      state:
        template: "${id:sokf-rule-id} [state]: WHILE ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_VALIDATION_3 [state]: WHILE a document is in a path-enforced state, the document SHALL lie in the directory that its schema maps the state to."
      unwanted:
        template: "${id:sokf-rule-id} [unwanted]: IF ${}, THEN the ${:sokf-subject} SHALL ${}."
        example: "SOKF_VALIDATION_4 [unwanted]: IF a link uses a custom relationship, THEN the validator SHALL report a warning."
      optional:
        template: "${id:sokf-rule-id} [optional]: WHERE ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_VALIDATION_5 [optional]: WHERE a validator offers the fix, the validator SHALL run the fix before the document check."
      complex-event:
        template: "${id:sokf-rule-id} [complex]: WHILE ${}, WHEN ${}, the ${:sokf-subject} SHALL ${}."
        example: "SOKF_VALIDATION_6 [complex]: WHILE a sidecar is in a path-enforced state, WHEN the validator fixes a tree, the validator SHALL move the sidecar together with its asset."
      complex-unwanted:
        template: "${id:sokf-rule-id} [complex]: WHILE ${}, IF ${}, THEN the ${:sokf-subject} SHALL ${}."
        example: "SOKF_VALIDATION_7 [complex]: WHILE the validator fixes a tree, IF a move would overwrite a file, THEN the validator SHALL leave every file of that move in place."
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
          - text: "This specification defines validation in the Superdev Open Knowledge Format (SOKF): what a validator checks, reports, and repairs."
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
          text: "Each normative rule of this specification is a criterion in the EARS (Easy Approach to Requirements Syntax) form, and each has a key of the form `SOKF_VALIDATION_N`, where `N` is the number of the criterion."
  - heading: "1. Terminology"
    level: 2
    rule-id: section-1
    blocks:
      - kind: prose
        max: { hard: 1, when-at-limit: "Define each term in an item of the list that follows." }
        each:
          text: "This specification uses the terms of the [format specification][sokf:sokf-format-spec] and the [schema specification][sokf:sokf-schema-spec], and adds these:"
      - kind: bullet-list
        each:
          template: "**${name}**: ${}"
          key: name
          prohibited-patterns:
            [
              {
                pattern: '\b(SHALL|MUST|SHOULD|MAY|REQUIRED|RECOMMENDED|OPTIONAL|[Ss]hall|[Mm]ust|[Ss]hould|[Mm]ay)\b',
                message: "The prose of a specification uses no requirement keyword, such as SHALL or must, because only a criterion states a requirement.",
              },
            ]
  - heading: "2. Document check"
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
        rules:
          - template: "${id:sokf-rule-id} [ubiquitous]: the validator SHALL report a failure for each criterion of the [format specification][sokf:sokf-format-spec] and the [schema specification][sokf:sokf-schema-spec] that the knowledge store breaks."
            rule-id: first-criterion
            key: id
            unique: repository
            max: { hard: 1, when-at-limit: "State each further criterion in an item of its own." }
          - format: sokf-criterion
            unique: repository
            min: 0
      - kind: code
        optional: true
        repeat: true
        lang: any
  - heading: "3. Fix"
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
          - template: "**${}**: ${}"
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

The validation specification defines what a validator checks in a knowledge store, what it reports, and what its fix repairs, for the people who build a validator and for the writers who read its findings. It is the only document of its type, so its schema fixes its title, its id, its sections, its first criterion, and the sentences that say what it defines, how it states its rules, and whose terms it uses. Set `version` to the version of SOKF that the document defines, and `status` to `draft` while that version can still change, and to `stable` once it is fixed.

Each normative rule is a criterion in the EARS form, with a key `SOKF_VALIDATION_N`. Give a new criterion the next free number, and never reuse the number of a removed one, because a key names one rule for good, and contracts and issues cite criteria by their keys. The subject of a criterion is the thing that conforms or the role that the rule binds, and it is a term of section 1 or of the specifications that section 1 names. A new subject needs its name in the schema's type `sokf-subject` too, against which the format of a criterion checks each subject.

Everything that isn't a criterion is informative. Prose explains the rules of its section and gives their reasons, and a sentence that says what has to be true belongs in a criterion instead, because only a criterion has a key that the code and the tests can cite. A code block illustrates a rule, with a finding or a reference before and after the fix for instance, and states no rule of its own.

Keep the numbers of the sections, because the specification cites its sections by number, as in §2, just as the format specification does.

# ${title}

After the fixed sentence, say what SOKF is and how a validator checks a knowledge store. Then list the sections, each with its number, as its heading has it.

## About this specification

The section holds its fixed sentence and nothing else.

## 1. Terminology

After the fixed sentence, define each term that the specification adds to those of the format and the schema specifications, in an item of its own: the term in bold, a colon, and what it is.

## 2. Document check

Define what the validator checks and what each finding says. SOKF_VALIDATION_1 comes first, because it makes the check cover every rule of the format and the schema specifications, and each criterion after it adds to that one: how the validator reports a finding, and what it checks beyond those rules.

## 3. Fix

Define the mechanical errors that the fix repairs in place, and the order of the repairs. A named list here starts each item with the name of one thing in bold and a colon, then says what it is, and a paragraph or a code block separates it from a list of criteria, because two lists in a row read as one.
