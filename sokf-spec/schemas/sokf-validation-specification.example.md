---
type: SokfValidationSpecification
id: sokf-validation-spec
title: "SOKF: Validation specification"
description: A first draft of how a validator checks a knowledge store, how it reports what it finds, and what its fix repairs.
version: "0.1"
status: draft
---

# SOKF: Validation specification

This specification defines validation in the Superdev Open Knowledge Format (SOKF): what a validator checks, reports, and repairs.

A validator reads every document of a knowledge store and reports each rule that a document breaks. Its fix repairs the errors that need no judgement, such as a stale index, so that a writer corrects only the rest.

- [About this specification](#about-this-specification)
- [1. Terminology](#1-terminology)
- [2. Document check](#2-document-check)
- [3. Fix](#3-fix)

## About this specification

Each normative rule of this specification is a criterion in the EARS (Easy Approach to Requirements Syntax) form, and each has a key of the form `SOKF_VALIDATION_N`, where `N` is the number of the criterion.

## 1. Terminology

This specification uses the terms of the [format specification][sokf:sokf-format-spec] and the [schema specification][sokf:sokf-schema-spec], and adds these:

- <a id="document-check"></a>**document check**: The check that the validator runs on every file of the working tree (§2).
- <a id="fix"></a>**fix**: The repair of mechanical errors, which the validator runs before the document check (§3).
- <a id="failure"></a>**failure**: A finding that a knowledge store breaks a criterion, so that the store doesn't conform.
- <a id="warning"></a>**warning**: A finding that leaves a knowledge store conforming.

## 2. Document check

The validator runs one check, the document check, on the working tree, and reports each finding at the line where a writer fixes it. A finding on `design-worker` names the design's file, the line, and the rule that the line breaks.

- <a id="sokf_validation_1"></a>SOKF_VALIDATION_1 [ubiquitous]: the validator SHALL report a failure for each criterion of the [format specification][sokf:sokf-format-spec] and the [schema specification][sokf:sokf-schema-spec] that the knowledge store breaks.
- <a id="sokf_validation_2"></a>SOKF_VALIDATION_2 [ubiquitous]: the validator SHALL report each finding with the path of its file, its line where one applies, and its severity.
- <a id="sokf_validation_3"></a>SOKF_VALIDATION_3 [unwanted]: IF a link uses a custom relationship, THEN the validator SHALL report a warning.

A finding reads as one line, so a writer or an agent can jump from it to the place that it names:

```text
/knowledge/designs/design-worker.md:42: error: the section "Data" has no lead-in before its include
```

## 3. Fix

The fix repairs the errors that have one right answer, so that the document check reports only the errors that the fix can't repair. A validator that offers the fix runs it before the document check.

- <a id="sokf_validation_4"></a>SOKF_VALIDATION_4 [event]: WHEN the validator fixes a tree, the validator SHALL write each missing index and rewrite each stale index.
- <a id="sokf_validation_5"></a>SOKF_VALIDATION_5 [event]: WHEN the validator fixes a tree, the validator SHALL move each document to the directory that its path-enforced states determine.
- <a id="sokf_validation_6"></a>SOKF_VALIDATION_6 [unwanted]: IF a move by the fix would overwrite a file, THEN the validator SHALL leave every file of that move in place.

Within a document, the fix rewrites these generated parts:

- **Definition block**: the block of `sokf:` labels at the end of the file.
- **Anchors**: the anchor of each key that the schema captures.

<!-- sokf:links -->

[sokf:sokf-format-spec]: /sokf-spec/sokf-format-spec.md
[sokf:sokf-schema-spec]: /sokf-spec/sokf-schema-spec.md
