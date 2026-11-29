//! This module implements `sokf guide` (CLI-17), which prints the guidance of
//! a document's schema, the Markdown that follows the schema's fence, and
//! names the example of the type to follow at the document's lifecycle
//! states. `sokf new` names the same example for the document that it
//! creates.

use std::{collections::BTreeSet, path::PathBuf};

use crate::{
    Cache, CacheMode, Document, Error, Model, RepoPath, RepoRoot, Result, config,
    grammar::{self, SokfSchema, States},
    graph,
    model::{ParseMode, SchemaDocument, SchemaRef, parse_source},
    scaffold, source, walk,
};

/// `GuideOptions` holds the options of `sokf guide`.
#[derive(Debug, Clone)]
pub struct GuideOptions {
    /// `documents` holds the arguments, each an id or a path of a document.
    pub documents: Vec<String>,
    /// `states` holds the values of `--state`, each a key and a state, in the
    /// order of the arguments.
    pub states: Vec<(String, String)>,
    /// `cwd` is the current directory, from which a relative path resolves.
    pub cwd: PathBuf,
    /// `cache` is the cache mode.
    pub cache: CacheMode,
}

mod report;

pub use report::*;

/// `SCHEMA_GUIDANCE` is sokf's own text on writing a schema, which the guide
/// of a Schema document gives in place of a schema's guidance, and which
/// `sokf new Schema` prints, because the grammar's `schema-document` schema
/// has neither guidance nor examples (CLI-17_AC-45, CLI-6_AC-138).
pub const SCHEMA_GUIDANCE: &str = "\
A Schema document holds its schema in one YAML fence, before any other \
block of its body. The schema's guidance \
follows the fence in Markdown, with a heading for each section that the \
schema declares. Beside the schema in `schemas/`, an example for each \
combination of its states shows a whole document of the type, named after \
the schema and the states, such as `issue.open-bug.example.md`. \
`sokf info grammar` lists every key that a schema can use, and the store's \
other schemas show how they are written.";

/// `guide` returns the guide of each document that `opts.documents` names,
/// in the order of the arguments. It reads the tree as a lookup does, reads
/// each document from its file, and compiles the schemas of their types.
/// It refuses an argument that names no document of a store, a document
/// without a `type` or without a schema that passes the grammar, and a
/// `--state` that the document's lifecycle doesn't declare, before it
/// returns anything. `guide` writes only the cache.
// sokf-implements: CLI-9_AC-3
// sokf-implements: CLI-17_AC-5
// sokf-implements: CACHE-1_AC-27
pub fn guide(root: &RepoRoot, opts: &GuideOptions) -> Result<GuideReport> {
    let config = config::load_config(root)?;
    let (grammar, repo) = super::load::load_formats(root)?;
    let cache = Cache::open(root, opts.cache);
    // Only a reference to a key alone needs the keys that the schemas
    // capture, as for `locate`.
    let (mut model, keys) = if opts.documents.iter().any(|d| graph::is_key_reference(d)) {
        let slugs = super::locate::key_slugs(&opts.documents, graph::is_key_reference);
        let (model, keys) = super::load_keys_for(root, &config, &cache, &slugs)?;
        (model, Some(keys))
    } else {
        (super::load_for_lookup(root, &config, &cache)?, None)
    };
    let mut documents = Vec::new();
    for arg in &opts.documents {
        let path = graph::resolve_document(&model, keys.as_ref(), &opts.cwd, arg)?;
        documents.push(read(root, &path)?);
    }
    let types: BTreeSet<&str> = documents.iter().map(|(_, t)| t.as_str()).collect();
    for type_name in types {
        if type_name != "Schema" {
            super::admit_schemas_of_type(&mut model, root, &cache, type_name)?;
        }
    }
    // sokf-implements: CONF-12_AC-7
    let texts = config::load_texts(root)?;
    let compiled = grammar::compile_all(&model, grammar, &repo, texts);
    let mut guides = Vec::new();
    for (doc, type_name) in &documents {
        let (schema, schema_ref) = schema_of(&model, &compiled, doc, type_name)?;
        let mut states = schema.core.states(doc.frontmatter.as_ref());
        // sokf-implements: CLI-17_AC-11
        let given = scaffold::given_states(schema, &opts.states)
            .map_err(|e| Error::Guide(format!("{}: {e}", doc.path)))?;
        states.0.extend(given.0);
        own_states(doc, schema, &states)?;
        guides.push(document_guide(
            &model, doc, type_name, schema, schema_ref, &states,
        ));
    }
    Ok(GuideReport { documents: guides })
}

/// `read` reads the document at `path` from its file, with its type. It
/// refuses a document whose frontmatter gives no `type`.
// sokf-implements: CLI-17_AC-4
fn read(root: &RepoRoot, path: &RepoPath) -> Result<(Document, String)> {
    let src = source::load(root, path)?;
    let parsed = parse_source(&src, ParseMode::Document);
    let doc = Document::new(src, parsed);
    let Some(type_name) = doc.type_name().map(str::to_string) else {
        return Err(Error::Guide(format!(
            "{path} has no `type`, or its frontmatter does not parse, so it has no schema"
        )));
    };
    Ok((doc, type_name))
}

/// `schema_of` returns the compiled schema of the document's type in the
/// document's store, as `sokf new` chooses it for a type of that store, with
/// the reference of its Schema document, or the grammar's schema of a
/// schema document, with no reference. It refuses what
/// `scaffold::schema_for` refuses, with the document's path.
// sokf-implements: CLI-17_AC-4
fn schema_of<'a>(
    model: &Model,
    compiled: &'a grammar::Compiled,
    doc: &Document,
    type_name: &str,
) -> Result<(&'a SokfSchema, Option<SchemaRef>)> {
    let path = &doc.path;
    let Some(k) = model.knowledge_of(path) else {
        return Err(Error::Guide(format!("{path} lies in no knowledge store")));
    };
    let (_, schema) =
        scaffold::schema_for(model, compiled, type_name, Some(k)).map_err(|e| match e {
            Error::New(why) => Error::Guide(format!("{path}: {why}")),
            e => e,
        })?;
    let schema_ref = compiled
        .for_type(model, k, type_name)
        .filter(|_| type_name != "Schema")
        .map(|(r, _)| r);
    Ok((schema, schema_ref))
}

/// `own_states` refuses a document whose frontmatter sets no state, or a
/// state that the lifecycle doesn't declare, for a dimension that `--state`
/// doesn't give, because the guide could then name no example.
// sokf-implements: CLI-17_AC-24
fn own_states(doc: &Document, schema: &SokfSchema, states: &States) -> Result<()> {
    for dim in &schema.core.core.lifecycle {
        let key = &dim.key;
        let why = match states.0.get(key).and_then(|v| v.first()) {
            Some(state) if dim.states.contains(state) => continue,
            Some(state) => format!(
                "`{key}: {state}` is not a state of `{key}`. The states are {}",
                dim.states.join(", ")
            ),
            None => format!("the frontmatter sets no `{key}`"),
        };
        return Err(Error::Guide(format!(
            "{}: {why}, so give `--state {key}=STATE`",
            doc.path
        )));
    }
    Ok(())
}

/// `document_guide` builds the guide of `doc` at `states`: the guidance of
/// the Schema document `schema_ref` and the example of the schema at those
/// states, or, for a schema document, which has no reference, sokf's own
/// text on writing a schema and no example.
// sokf-implements: CLI-17_AC-42
// sokf-implements: CLI-17_AC-45
// sokf-implements: CLI-17_AC-46
fn document_guide(
    model: &Model,
    doc: &Document,
    type_name: &str,
    schema: &SokfSchema,
    schema_ref: Option<SchemaRef>,
    states: &States,
) -> DocumentGuide {
    let document = schema_ref.map(|r| model.schema(r));
    let (guidance, (example, missing_example)) = match document {
        Some(d) => (guidance_of(d), example_of(d, schema, states)),
        None => (Some(SCHEMA_GUIDANCE.to_string()), (None, None)),
    };
    DocumentGuide {
        path: doc.path.clone(),
        id: doc.id().map(str::to_string),
        type_name: type_name.to_string(),
        schema: document.map(|d| d.doc.path.clone()),
        states: schema
            .core
            .core
            .lifecycle
            .iter()
            .filter_map(|d| {
                let state = states.0.get(&d.key)?.first()?;
                Some((d.key.clone(), state.clone().into()))
            })
            .collect(),
        guidance,
        example,
        missing_example,
    }
}

/// `guidance_of` returns the guidance of the Schema document `document`:
/// the Markdown after its fence, up to the definition block at its end,
/// without the blank lines around it, or `None` where the schema has none.
// sokf-implements: CLI-17_AC-42
fn guidance_of(document: &SchemaDocument) -> Option<String> {
    let (_, text) = document.guidance_text()?;
    let lines: Vec<&str> = text.lines().collect();
    let first = lines.iter().position(|l| !l.trim().is_empty())?;
    let last = lines.iter().rposition(|l| !l.trim().is_empty())?;
    Some(lines[first..=last].join("\n"))
}

/// `example_of` returns the example of the Schema document `document`, whose
/// compiled schema is `schema`, at `states`: the file beside it that is
/// named after it and the states in the order of its lifecycle's keys. It
/// returns the example's path where the walk paired an example of that name
/// with the schema, and otherwise the path that the example would have, as
/// the second of the pair. It returns neither where a dimension of the
/// lifecycle has no state.
// sokf-implements: CLI-17_AC-44
// sokf-implements: CLI-6_AC-136
pub(super) fn example_of(
    document: &SchemaDocument,
    schema: &SokfSchema,
    states: &States,
) -> (Option<RepoPath>, Option<RepoPath>) {
    let named: Option<Vec<&str>> = schema
        .core
        .core
        .lifecycle
        .iter()
        .map(|d| states.0.get(&d.key)?.first().map(String::as_str))
        .collect();
    let Some(path) = named.and_then(|s| walk::example_path(&document.doc.path, &s)) else {
        return (None, None);
    };
    if document.examples.contains(&path) {
        (Some(path), None)
    } else {
        (None, Some(path))
    }
}

#[cfg(test)]
mod tests;
