---
type: SokfSchemaSpecification
id: sokf-schema-spec
title: "SOKF: Schema specification"
description: A first draft of how a schema constrains the documents of a knowledge store, from the Schema document and what it governs to its rules, its lifecycle, and its templates.
version: "0.1"
status: draft
---

# SOKF: Schema specification

This specification defines the schemas of the Superdev Open Knowledge Format (SOKF): how a schema constrains the documents of a knowledge store.

A schema gives every document of a type the same shape, so that a reader who knows one design of the thumbnail service, such as `design-worker`, finds each part of the next design in the same place.

- [About this specification](#about-this-specification)
- [1. Terminology](#1-terminology)
- [2. Schema documents](#2-schema-documents)
- [3. What a schema governs](#3-what-a-schema-governs)
- [4. Rules](#4-rules)
- [5. New documents and examples](#5-new-documents-and-examples)
- [6. Lifecycle](#6-lifecycle)
- [7. Templates](#7-templates)
- [8. Id templates](#8-id-templates)
- [9. Schema terms](#9-schema-terms)

## About this specification

Each normative rule of this specification is a criterion in the EARS (Easy Approach to Requirements Syntax) form, with a key of the form `SOKF_SCHEMA_NUMBER`, where `NUMBER` is the number of the criterion. The descriptions of the keys in the tramlines-md grammar and in the [SOKF schema extension][sokf:sokf-extension] are normative.

## 1. Terminology

This specification uses the terms of the [format specification][sokf:sokf-format-spec], and adds these:

- <a id="unit"></a>`unit`: A heading, paragraph, list item, table row, line of a fence, or frontmatter value in a document.
- <a id="template"></a>`template`: The text of a unit, with a typed placeholder wherever the text varies (§7).
- <a id="placeholder"></a>`placeholder`: The part of a template, `${name:type}`, that matches any value of its type (§7).
- <a id="example"></a>`example`: A whole document of a schema's type, which lies beside the schema (§5).

## 2. Schema documents

A Schema document holds its schema in one YAML fence at the top of its body. The thumbnail service keeps the schema of its designs in `schemas/design.schema.md`, and the validator reads every design of the store against it.

- <a id="sokf_schema_1"></a>SOKF_SCHEMA_1 [ubiquitous]: the Schema document SHALL contain its schema as a single fenced YAML block before any other block of its body.
- <a id="sokf_schema_2"></a>SOKF_SCHEMA_2 [ubiquitous]: the schema SHALL parse as YAML 1.2 with the core schema.

## 3. What a schema governs

A schema declares what it governs with one of two keys:

- `type`: A `type` const in the `frontmatter` of the schema. The schema governs every document of that type.
- `additional-files`: One or more `/`-rooted globs. The schema governs every repository file that a glob matches.

The schema of the designs governs them by their type:

```yaml
frontmatter:
  type:
    const: Design
```

- <a id="sokf_schema_3"></a>SOKF_SCHEMA_3 [ubiquitous]: the schema SHALL declare exactly one of a `type` const and `additional-files`.

## 4. Rules

A rule of a schema constrains one part of a document, such as a section, a block, or a unit, and the validator reports each part that breaks its rule.

- <a id="sokf_schema_4"></a>SOKF_SCHEMA_4 [ubiquitous]: the validator SHALL check each document against every rule of its schema.

## 5. New documents and examples

A tool creates a new document from the skeleton of its schema, and points its writer to the example of the type, because a writer learns a type faster from a whole document than from its rules.

- <a id="sokf_schema_5"></a>SOKF_SCHEMA_5 [ubiquitous]: the schema SHALL have one example beside it for each combination of its states.
- <a id="sokf_schema_6"></a>SOKF_SCHEMA_6 [ubiquitous]: the validator SHALL check each example as a document of the schema's type.

## 6. Lifecycle

A lifecycle names the states that a document of a type moves through, such as an issue that starts `open` and ends `closed`. Each state can map to a directory, so `closed` issues gather in `issues/closed/`.

- <a id="sokf_schema_7"></a>SOKF_SCHEMA_7 [state]: WHILE a document is in a path-enforced state, the document SHALL lie in the directory that its state maps to.

## 7. Templates

A template matches the whole text of a unit. The template `${n:int}. ${}` matches the heading `2. Schema documents`, and its placeholder `n` captures `2`.

- <a id="sokf_schema_8"></a>SOKF_SCHEMA_8 [ubiquitous]: the placeholder SHALL match only the values of its type.

## 8. Id templates

An id template gives the ids of a type one shape, such as `design-${:slug}`, so `design-worker` is a valid id of a design and `worker` is not.

- <a id="sokf_schema_9"></a>SOKF_SCHEMA_9 [ubiquitous]: the document SHALL have an `id` that the id template of its schema matches, where the schema has one.

## 9. Schema terms

The SOKF schema extension adds keys to the terms of the tramlines-md grammar, so that a schema can say where the documents of its type lie and which other files it governs.

- <a id="sokf_schema_10"></a>SOKF_SCHEMA_10 [ubiquitous]: the validator SHALL check each key of a schema against the tramlines-md grammar and the SOKF schema extension together.

The extension adds these two keys, among others:

- `root`: The directory of the store in which the documents of the type lie, such as `/knowledge/designs`.
- `additional-files`: The globs of the repository files that the schema governs (§3).

<!-- sokf:links -->

[sokf:sokf-extension]: /sokf-spec/sokf.tramlines.yaml
[sokf:sokf-format-spec]: /sokf-spec/sokf-format-spec.md
