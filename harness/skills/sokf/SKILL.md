---
name: sokf
description: Read this skill before you run sokf, before you write or change a `sokf-` marker (such as `sokf-implements` or `sokf-tests`) in any file, and before you read or edit anything under a knowledge root, a directory that contains a `manifest.sokf.yaml`.
---

# SOKF v0.8 agent reference

SOKF, the Superdev Open Knowledge Format, is a format for keeping a project's knowledge as Markdown documents in its Git repository. `sokf` is the command-line tool that manages that knowledge.

This reference gives the command for each task and the rules to follow.

## Terms

- **Document**: A Markdown file that starts with YAML frontmatter describing it.
- **Knowledge store**: A directory of documents with a manifest file. The directory is the store's _knowledge root_.
- **Schema**: The document that sets out what a document of its type must contain. Each document has a type.
- **Lifecycle**: The states that a schema can define for the documents of its type. Each state can have its own directory.
- **Key**: An identifier that a schema rule extracts from a document's text, such as the criterion id `CLI-1_AC-2`.
- **Asset**: A file that is not Markdown, such as an image. Each asset has a _sidecar_: a document beside it that describes it.
- **Marker**: A comment line that cites one key or one document, in a source file outside every knowledge root.
- **Skeleton**: The partial document that `sokf new` writes from a schema, with the parts that the schema fixes and the required keys left empty. You write the rest.
- **Example**: A complete document of a type, in one combination of its states, written about another project, and never one of the store's documents.
- **Guidance**: Advice in Markdown, after a schema's YAML fence, for whoever writes a document of its type. A schema can have none.

## Layout

```
<KNOWLEDGE>/
  manifest.sokf.yaml                  # the manifest, described below, which `sokf init` writes
  index.md                            # `sokf validate --fix` writes one in every directory. Never edit it
  schemas/<NAME>.schema.md            # one Schema document for each type, such as issue.schema.md
  schemas/<NAME>.<STATES>.example.md  # one example for each combination of the schema's states, such as issue.open-bug.example.md
  **/*.md                             # documents
  <FILE>                              # an asset: a non-.md file that a schema's `asset-files` glob matches
  <FILE>.md                           # the asset's sidecar
```

The manifest contains `sokf: "0.8"`, a `name` slug, and a `scope` slug, which identifies the store's owner. It can also contain these optional keys:

- `unique: knowledge` makes the store's keys unique only within the store.
- `primary-language: de` sets the language of the store's text (default `en`).
- `extends: <SCOPE>/<NAME>` makes the store inherit the named store's schemas.

A file that must stay outside every store, such as a JSON Schema that consumers fetch from a fixed path, cannot be an asset. Describe it in an ordinary document whose `resource` is the file's path, and link to the file by its path.

## A document

```markdown
---
type: Subsystem # required, free-form
id: subsystem-logging # required: a unique kebab-case slug, which the schema's id template can constrain
title: Logging subsystem
description: How each crate writes its log, and which configuration settings it reads.
resource: /crates/lib/example-core/src/logging.rs # the file that the document describes, or a list of paths. Omit it for an abstract document.
tags: [core, logging]
status: draft # draft, stable (the default), or deprecated
sources:
  - id: log4rs
    resource: https://crates.io/log4rs
    title: log4rs documentation
links:
  - rel: depends-on
    to: config
    note: The logging subsystem reads its settings from the configuration.
---

# Logging

The logging subsystem reads its settings from the [configuration][sokf:config].[^log4rs]

[^log4rs]: log4rs documentation

<!-- sokf:links -->

[sokf:config]: /knowledge/config.md
```

Write each path in `to` and `resource` as sokf prints paths: relative to the repository root, with a leading `/`, such as `/src/main.rs`.

Each `sources` entry has a `title`, a `resource` (a path from the repository root, or a URL), and an `id` if the body cites the source. Cite the source of a claim with a footnote labelled with the id, such as `claim.[^log4rs]`.

## Commands

`/.sokf/config.toml` lists the project's own knowledge roots (by default `/knowledge`) and the paths that sokf skips. Another tool can add roots in a file below `/.sokf/roots.d/`, and paths to skip in a file below `/.sokf/excludes.d/`. Never edit another tool's file in either directory, because that tool rewrites it.

- `sokf graph [START]` shows how documents link to each other and to code, as text, as JSON with `--json`, or as a Mermaid diagram with `--mermaid`. `START` can be a document id, a file, a key as `#KEY`, or a directory. When a session begins, run it without `START` to see each store's layout. Before you change a file, run `sokf graph` on the file to see the documents that describe it and the keys that its markers cite.
  - `-l`, `--to`, and `--edge` filter by a JMESPath predicate over the fields that `--json` shows, such as `-l "type=='Decision'"`. Before you write one, read `sokf graph --json-schema`.
- `sokf locate <ID>` is the only command that prints a document's path on disk, so read a document with `cat "$(sokf locate <ID>)"`.
- `sokf guide <ID|PATH>` prints the guidance in the document's schema and names the example to follow for the document's states. With `--state <KEY>=<STATE>`, it names the example for a state that the document is moving to. Run it before you write or change a document.
- `sokf new <TYPE> --slug <SLUG> [--state <KEY>=<STATE>]... --write` writes a skeleton from the schema to the path that its states require, with the id, title, and states filled in. Then follow [New documents](#new-documents). `sokf new --help` lists the options for a title, a sidecar, an id without a template, and a type that two stores declare.
- `sokf validate [PATHS]` checks the knowledge, and `--fix` repairs what it can. `--fix` changes no file whose schema breaks the schema grammar, so repair the schema first. Run `sokf validate --warnings` after you write a document, because some faults are only warnings.
- `sokf init [DIR]` creates a store, in `/knowledge` by default, and makes it a knowledge root. `DIR` can already contain documents. Use `init` instead of writing a manifest by hand.
- `sokf harness install <HARNESS>...` writes this skill, the agent's instructions, and the permission to run sokf into the files of each harness, such as `claude`, `codex`, or `all`. Run it again after you upgrade sokf.
  - `--scope` selects the repository's files (the default), your home directory, or the repository's files that stay out of Git.
  - `install` keeps a part that someone edited: `sokf harness diff` shows the edit, and `--force <PART>` overwrites the part.
  - Under `[harness.<HARNESS>]` in `/.sokf/config.toml`, `with = ["hooks"]` turns on a hook that runs `sokf validate` at each prompt, and `without` lists the parts to skip. No command writes either.
- `sokf info grammar` prints the schema language and what each of its keys does. Read the grammar before you write or change a schema.
- `sokf info formats [--schema <ID>]` prints the line formats and placeholder types that a schema can use.

For anything else, run `sokf <COMMAND> --help`.

## Rules for documents

`sokf validate` checks only some of these rules.

- Write each fact in one place. If a README or another file already states a fact, summarise the fact and cite that file in `sources` instead of copying it.
- Record no author or date in the frontmatter, because Git records who changed each file and when.
- Write each `description` for a reader of the index, which shows it beside the title. Tell that reader what they need, beyond the title, to decide whether to open the document. Write the description in terms they already know, usually in one sentence. Follow the schema's guidance on `description`, and judge what each description needs rather than follow a pattern, such as a list of the document's parts.
- You can choose a new document's `id`, but never change an existing one, even when you rename or move the document, because other documents and markers cite it.
- Create every document, including a sidecar (`--for <ASSET>`), with `sokf new --write` in one step, because `new` allocates the id and writes the file where its states require. If you place the file yourself, take the id from `sokf new <TYPE> --slug <SLUG> --id-only`.
- Never guess a sequence number. `new` cannot see another clone's unpushed branch, so after a merge `sokf validate` can report two documents of one type with the same sequence number. If it does, renumber the one from your branch: take a free number from `sokf new <TYPE> --slug <SLUG> --id-only`, rename its file and its `id`, and update every link, `links` entry, and marker that cites it.
- Never add, edit, reorder, or delete a `verified` entry: only the person or process that the entry names writes it. Leave the warning about a lapsed entry to the entry's author.
- To change a document's lifecycle state, set its state keys in the frontmatter and let `--fix` move the file. Never move it by hand.
- Where the schema requires a label on a part, write `[agent]` on a part that you propose, and `[human]` only on one that the developer stated or explicitly confirmed. One label covers a whole unit, such as a paragraph, a list item, or a table row, and identifies no person. The schema's examples show which parts take a label, and give each label's words in the schema's language.
- For a language other than English, give the words of the labels in `/.sokf/texts.yaml` or a file below `/.sokf/texts.d/`, as a map from each language tag to a `labels` entry. The schema's `language`, or else the manifest's `primary-language`, selects the language.

## New documents

`sokf new` names the example to follow: the schema's example for the new document's states. Before you write, read the whole example and run `sokf guide <ID>` for the schema's guidance. Then write your document in the example's form and style, but about your own subject. Take nothing else from the example: its facts, ids, and links belong to another project, and a link copied from it breaks in your store. Link only to documents that exist, by their real ids, and label each part by the rule on labels above, whatever label the example gives it.

An example can include parts that the schema makes optional, and the guidance often says when a document needs them. Write such a part only where your document has something to say in it.

A document that an older sokf wrote can still contain a `sokf:guidance` line or a `sokf:optional` region. Write the part that a guidance line describes, then delete the line. Keep a region's content and delete both of its comments, or delete the whole region.

## Links

- `rel` is the kind of link, and sokf derives its inverse, so declare each link once, from one side: relates-to↔relates-to, part-of→has-part, depends-on→depended-on-by, references→referenced-by, supersedes→superseded-by, implements→implemented-by, tests→tested-by, and contradicts↔contradicts. Use a custom kebab-case rel only where none of these fits. Record what a document derives from in `sources`, not with a `derived-from` rel.
- `to` is the target's id, preceded by its store when the target is in another store, such as `sokf-spec:glossary`. For a file that is neither a document nor an asset, `to` is the file's path, such as `/src/main.rs`.
- In the body, link to a document or an asset as `[TEXT][sokf:<ID>]`, which keeps working when the target moves, and to anything else by a path or a URL. A path that starts with `/` resolves from the repository root, and any other path from the file that contains it.
- For a sidecar, `sokf:<ID>` refers to its asset, so `![Flowers][sokf:flowers]` shows the picture, and `sokf:<ID>#` refers to the sidecar itself.
- To cite part of a document, add the slug of a heading or a key as the fragment: `[CLI-1_AC-2][sokf:req-cli#cli-1_ac-2]` or `[sokf:req-cli#acceptance-criteria]`. Cite a key that its schema makes unique in the store or the repository as `[sokf:#cli-1_ac-2]`, and part of the current document as `[TEXT](#cli-1_ac-2)`.
- To cite a document or a key in another store, put the store's name first, as in `[TEXT][sokf:sokf-spec:glossary]`, `[sokf:sokf-spec:#user]`, or `<!-- sokf:include sokf-spec:graph-schema -->`. Write a store in another scope as `<SCOPE>/<NAME>`.

## Markers

For example, `// sokf-implements: CLI-1_AC-2` goes above the code that implements the criterion `CLI-1_AC-2`, and `# sokf-tests: CLI_P-5` above the test of the property `CLI_P-5`. `--fix` never rewrites a marker, so fix markers by hand.

- The tag `sokf-<REL>:` comes first on the line, after the comment leader, in lower case. `REL` is a `links` rel, such as `implements`, `tests`, or `references`. One reference follows the tag, so two keys need two lines.
- A bare lower-case kebab-case word is a document id, such as `design-cache`. Any other bare word is a key's text, such as `CLI-1_AC-2`, and matches only a key whose schema declares `unique: repository`. Cite any other key as `<ID>#<KEY>`. The forms `<STORE>:<ID>` and `<STORE>:#<KEY>` work as they do after `sokf:`. Put the store's name first where the target's store declares `unique: knowledge`, or where two stores have a document with the same id, as in `six5536/login:#login-2_ac-1`.
- Write a marker in a plain comment, such as `//` or `#`, not in a doc comment such as `///`, which puts it in the generated documentation.
- When `validate` reports that no `sokf-implements:` or `sokf-tests:` marker cites a key, add one above the code that implements the key or the test that tests it. Never put one on code that does neither.
- Keep markers accurate: when you change what code implements or tests, update its markers in the same edit.
- To write text that looks like a marker but is not one, such as a sample line in a test, put it between `sokf:ignore-begin` and `sokf:ignore-end` lines, or after a `sokf:ignore-next-line` line. In HTML or Markdown, put each directive in a separate comment, such as `<!-- sokf:ignore-begin -->`. A fenced code block in a `.md` file outside the knowledge roots needs none.

## Generated blocks

`--fix` writes the generated content: the definition block after `<!-- sokf:links -->` at the end of a document, the anchor `<a id="…"></a>` of each key, and every `index.md` file. Write the `sokf:` links and the comment lines that start a block, never a block's content.

An include block runs from `<!-- sokf:include <ID | /PATH[#REGION]> -->` to `<!-- /sokf:include -->`, and `--fix` fills it. Include a document or an asset by its id, and a source file by its path. A region of a file is the text between `sokf:begin <NAME>` and `sokf:end <NAME>` comment lines, and `<ID>#<NAME>` includes an asset's region `NAME`.

## Schemas

Each schema is a file `schemas/<NAME>.schema.md`, where `<NAME>` is usually its type as a slug, such as `issue.schema.md` for the type `Issue`. Its body starts with the schema itself, in one YAML fence.

- `sokf new Schema --id schema-<NAME> --write` creates a schema. In a repository with several stores, `--dir` selects the `schemas/` directory to write it in.
- Write a reference in a template as `[${}][sokf:${:ref}]`, never as a regex, because the `ref` type matches every target that a `sokf:` link can have.

Lay out a schema's guidance like a document of its type:

- Put notes on the frontmatter and on the type as a whole before the first heading.
- Give each section of the schema one heading, at the section's level and in the schema's order.
- Write each heading as it appears in the schema: as text, as a template such as `### Subsystem: ${name}`, or as a pattern between slashes such as `## /^Step \d+$/`. For a section whose heading comes from a frontmatter key, write `${<KEY>}`, such as `# ${title}` for the section headed by the document's title.
- You can end a heading with the states in which its section appears, in parentheses, as in `## Outcome (closed)`.

Beside each schema in `schemas/`, write one example for each combination of its states, with those states in its frontmatter. Name each after the schema and the states, in the order of the lifecycle's keys: `issue.open-bug.example.md` is the example of an issue whose `state` is `open` and whose `kind` is `bug`. A schema without a lifecycle has a single example, such as `architecture.example.md`.
