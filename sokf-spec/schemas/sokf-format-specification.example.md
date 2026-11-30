---
type: SokfFormatSpecification
id: sokf-format-spec
title: "SOKF: Format specification"
description: A first draft of the format of a knowledge store, with its manifest, its documents and their frontmatter, their links, and the generated blocks of their files.
version: "0.1"
status: draft
---

# SOKF: Format specification

This specification defines the Superdev Open Knowledge Format (SOKF): what a knowledge store is, and what its files hold.

SOKF keeps the knowledge of a project, such as its contracts and its designs, in Markdown files in the project's git repository, so that the people and the agents who work on the project read and change the knowledge where they read and change the code.

- [About this specification](#about-this-specification)
- [1. Terminology](#1-terminology)
- [2. SOKF knowledge store structure](#2-sokf-knowledge-store-structure)
- [3. Documents](#3-documents)
- [4. Write classes](#4-write-classes)
- [5. Identity](#5-identity)
- [6. Sources](#6-sources)
- [7. Verification](#7-verification)
- [8. Relationships](#8-relationships)
- [9. Paths, generated blocks, and markers](#9-paths-generated-blocks-and-markers)
- [10. Conformance](#10-conformance)
- [11. Versioning](#11-versioning)

## About this specification

Each normative rule of this specification is a criterion in the EARS (Easy Approach to Requirements Syntax) form, with a key of the form `SOKF_FORMAT_n`.

## 1. Terminology

- <a id="knowledge-store"></a>`knowledge store` - A directory of documents with a manifest at its root.
- <a id="manifest"></a>`manifest` - The file `manifest.sokf.yaml` at the root of a knowledge store, which names the store (§2).
- <a id="document"></a>`document` - A Markdown file with frontmatter, which holds one unit of knowledge, such as the design `design-worker` (§3).
- <a id="frontmatter"></a>`frontmatter` - The YAML block between the `---` lines at the top of a document (§3).
- <a id="body"></a>`body` - Everything in a document after its frontmatter (§3).
- <a id="source"></a>`source` - An entry of the `sources` of a document, which names material that the document rests on (§6).
- <a id="link"></a>`link` - An entry of the `links` of a document, which gives the target of an edge and its kind (§8).
- <a id="body-link"></a>`body link` - A reference-style Markdown link in the body whose label is `sokf:` and an id (§8.1).
- <a id="definition-block"></a>`definition block` - The block at the end of a file that gives the path of each `sokf:` label of the file (§9.1).
- <a id="agent"></a>`agent` - A program, such as a language model, that writes documents on someone's behalf.
- <a id="human"></a>`human` - A person who writes or checks documents.
- <a id="writer"></a>`writer` - An agent or a human that writes documents.
- <a id="consumer"></a>`consumer` - A program that reads a knowledge store, such as a validator or a viewer.

## 2. SOKF knowledge store structure

A knowledge store is a directory of the repository, such as `/knowledge`, and its writers arrange its documents in subdirectories as they choose. Only the manifest and the directory of schemas have places of their own.

- <a id="sokf_format_1"></a>SOKF_FORMAT_1 [ubiquitous]: the knowledge store SHALL contain a manifest at its root.
- <a id="sokf_format_2"></a>SOKF_FORMAT_2 [ubiquitous]: the manifest SHALL declare a slug `name` and a slug `scope`.

The root of a knowledge store holds these two entries:

- `manifest.sokf.yaml` - The manifest.
- `schemas/` - The directory of the Schema documents.

The manifest of the thumbnail service's store names the store and the version of SOKF that it targets:

```yaml
sokf: "0.1"
name: knowledge
scope: thumbnailer
description: The contracts, the designs, and the decisions of the thumbnail service.
```

## 3. Documents

A document is a UTF-8 Markdown file: a block of YAML frontmatter, then a body in standard Markdown. The schema of a document sets the sections of its body, so every design, such as `design-worker`, has the same sections in the same order.

- <a id="sokf_format_3"></a>SOKF_FORMAT_3 [ubiquitous]: the document SHALL begin with its frontmatter.
- <a id="sokf_format_4"></a>SOKF_FORMAT_4 [ubiquitous]: the frontmatter SHALL give the `type` and the `id` of its document as strings.

```yaml
type: Design
id: design-worker
title: Worker
description: How the worker claims a job, makes its thumbnail, and records the result.
```

### 3.1 Descriptions

The index of a directory lists each document by its title and its description, so a reader meets the description before opening the document.

- <a id="sokf_format_5"></a>SOKF_FORMAT_5 [ubiquitous]: the frontmatter SHALL give `title` and `description`, where present, as strings.

## 4. Write classes

Each frontmatter field has a write class, which decides who writes the field. An agent that rewrites `design-worker` leaves its `verified` entries exactly as they are, because `verified` is a `restricted` field.

- <a id="sokf_format_6"></a>SOKF_FORMAT_6 [ubiquitous]: the agent SHALL leave every `restricted` field of a document unchanged, byte for byte.

The write classes are these:

- `open` - Humans, agents, and tools write a field of this class.
- `restricted` - Only humans and processes write a field of this class.

## 5. Identity

A document keeps its id when a writer moves it to another directory, so every link to `design-worker` still resolves.

- <a id="sokf_format_7"></a>SOKF_FORMAT_7 [ubiquitous]: the document SHALL have an `id` that no other document of its knowledge store has.
- <a id="sokf_format_8"></a>SOKF_FORMAT_8 [event]: WHEN a writer renames or moves a document, the writer SHALL keep its `id` unchanged.

## 6. Sources

The `sources` of a document list the material that the document rests on, and a footnote ties a claim to one of them by its `id`:

```yaml
sources:
  - id: resize-notes
    resource: /docs/resize-notes.md
    title: Notes on resizing large originals
```

- <a id="sokf_format_9"></a>SOKF_FORMAT_9 [ubiquitous]: the source SHALL have no keys other than `resource`, `id`, and `title`.
- <a id="sokf_format_10"></a>SOKF_FORMAT_10 [ubiquitous]: the document SHALL contain only footnotes whose label is the `id` of one of its sources.

## 7. Verification

The `verified` field of a document records who has checked the document against what it describes, and when. An entry stays current until git records a change to the document after the time in its `at`.

- <a id="sokf_format_11"></a>SOKF_FORMAT_11 [ubiquitous]: the human SHALL add to `verified` only entries whose `by` names that human.
- <a id="sokf_format_12"></a>SOKF_FORMAT_12 [ubiquitous]: the consumer SHALL derive the trust tier of a document from its current entries.

```yaml
verified:
  - { by: human:mei, at: 2027-02-01T09:00:00Z }
```

## 8. Relationships

A link is a directed edge from its document to the document that `to` names, so the `implements` link of `design-worker` is an edge to `contract-thumbnail-service`. A consumer adds the inverse of each edge, so the graph also has an `implemented-by` edge the other way.

```yaml
links:
  - rel: implements
    to: contract-thumbnail-service
```

- <a id="sokf_format_13"></a>SOKF_FORMAT_13 [ubiquitous]: the link SHALL have a string `rel` and a string `to`.
- <a id="sokf_format_14"></a>SOKF_FORMAT_14 [event]: WHEN a consumer builds a graph, the consumer SHALL add the inverse of every edge.

The core relationships include these two:

- `depends-on` - Inverse `depended-on-by`. The document relies on the target.
- `implements` - Inverse `implemented-by`. The document satisfies the target, as `design-worker` satisfies `contract-thumbnail-service`.

### 8.1 Body links

A body link refers to a document by its `id`, as a reference-style Markdown link whose label is `sokf:` and the id, so it keeps working when the document moves:

```markdown
The worker meets the [thumbnail service contract][sokf:contract-thumbnail-service].
```

- <a id="sokf_format_15"></a>SOKF_FORMAT_15 [ubiquitous]: the body link SHALL resolve to a document.
- <a id="sokf_format_16"></a>SOKF_FORMAT_16 [unwanted]: IF a body link resolves to no document, THEN the consumer SHALL report it as a broken edge.

## 9. Paths, generated blocks, and markers

A path in the body that starts with `/`, such as `/crates/thumbnailer-worker/src/claim.rs`, resolves from the root of the repository, so it reaches the same file from any document.

- <a id="sokf_format_17"></a>SOKF_FORMAT_17 [ubiquitous]: the body SHALL link only to paths that resolve to a file or a directory of the repository.

### 9.1 Definition blocks

The definition block ends a file and gives the path of each `sokf:` label that the file uses. Tools write the block, and write it again whenever a document moves, so `[sokf:design-worker]` still resolves after the design moves:

```markdown
<!-- sokf:links -->

[sokf:contract-thumbnail-service]: /knowledge/contracts/contract-thumbnail-service.md
[sokf:design-worker]: /knowledge/designs/design-worker.md
```

- <a id="sokf_format_18"></a>SOKF_FORMAT_18 [ubiquitous]: the definition block SHALL begin with the line `<!-- sokf:links -->` and end the file.

## 10. Conformance

A knowledge store conforms to SOKF when it meets each criterion of this specification and of the [schema specification][sokf:sokf-schema-spec] that applies to it.

A consumer reads a knowledge store even when the store has faults, so a broken link in `design-worker` removes only one edge from the graph.

- <a id="sokf_format_19"></a>SOKF_FORMAT_19 [ubiquitous]: the consumer SHALL read a knowledge store that has any of the faults in the following list.

A consumer accepts these faults:

- `Broken link` - A link or a body link that resolves to no document.
- `Unknown relation` - A `rel` outside the core set.
- `Missing index` - An index that is absent or out of date.

## 11. Versioning

The change history of the format is in [the changelog][sokf:changelog].

<!-- sokf:links -->

[sokf:changelog]: /sokf-spec/changelog.md
[sokf:sokf-schema-spec]: /sokf-spec/sokf-schema-spec.md
