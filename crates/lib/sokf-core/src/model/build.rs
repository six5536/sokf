//! This module builds the model from the tree. It loads each file according
//! to its kind, indexes the documents, matches the `additional-files` and
//! `asset-files` globs, and reports each file that more than one schema
//! matches.

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
};

use globset::GlobMatcher;

use super::{
    AdditionalFile, Asset, Knowledge, Loader, Model, ParseMode, PlanIndex, SchemaDocument,
    SchemaRef, manifest,
};
use crate::{FileKind, Finding, RepoPath, Result, Tree, walk, yaml};

/// `build` builds the model from `tree`. It reports one finding for a file
/// that fails to load, and still builds the rest of the tree.
// sokf-implements: SOKF_SCHEMA_5
// sokf-implements: SOKF_SCHEMA_6
pub fn build(tree: Tree, loader: &mut dyn Loader) -> Result<Model> {
    build_with(tree, loader, None)
}

/// `build_with` builds the model as `build` does, and asks `fallback`, the
/// store, for the documents that the loader doesn't give (CACHE-1_AC-21).
pub fn build_with(
    tree: Tree,
    loader: &mut dyn Loader,
    fallback: Option<Box<dyn super::Fallback>>,
) -> Result<Model> {
    let mut problems = Vec::new();
    let mut knowledges = Vec::new();
    // sokf-implements: CONF-2_AC-2
    for (k, root) in tree.roots.iter().enumerate() {
        knowledges.push(build_knowledge(
            &tree,
            k,
            root,
            loader,
            fallback.as_deref(),
            &mut problems,
        ));
    }

    let (additional, dispatch) = additional_pass(&tree, &knowledges, loader, &mut problems);

    // Assets: an asset is a candidate file that matches the `asset-files`
    // globs of exactly one schema in its knowledge. This pass pairs each asset
    // with the `.md` file beside it (FORMAT-1_AC-1). It runs after the pass
    // over the additional files, so that it can report a glob that matches an
    // additional file. A store's chain of `extends` gives it the asset globs
    // of the schemas that it inherits.
    let chains = super::extends::Chains::of(&knowledges);
    for k in 0..knowledges.len() {
        let chain = &chains.chains[k];
        let (assets, found) =
            asset_pass(&tree, &knowledges, chain, &additional, fallback.as_deref());
        problems.extend(found);
        let knowledge = &mut knowledges[k];
        for asset in assets {
            let i = knowledge.assets.len();
            knowledge.asset_by_path.insert(asset.path.clone(), i);
            if asset.has_sidecar {
                knowledge.asset_of_sidecar.insert(asset.sidecar_path(), i);
            }
            knowledge.assets.push(asset);
        }
    }

    Ok(Model {
        knowledges,
        additional,
        dispatch,
        tree,
        problems,
        reads: RefCell::default(),
        fallback,
        markers: BTreeMap::default(),
        marker_check: crate::MarkerCheck::Off,
        plans: PlanIndex::default(),
        chains,
        history: std::cell::OnceCell::new(),
    })
}

/// `additional_matchers` returns a matcher for each `additional-files` glob
/// of every schema, with the schema that declares the glob and the glob as
/// written.
fn additional_matchers(knowledges: &[Knowledge]) -> Vec<(SchemaRef, String, GlobMatcher)> {
    let mut matchers: Vec<(SchemaRef, String, GlobMatcher)> = Vec::new();
    for (k, knowledge) in knowledges.iter().enumerate() {
        for (i, schema) in knowledge.schemas.iter().enumerate() {
            for g in schema.globs.iter().filter(|g| g.starts_with('/')) {
                if let Ok(glob) = walk::repo_glob(g) {
                    matchers.push((
                        SchemaRef {
                            knowledge: k,
                            index: i,
                        },
                        g.clone(),
                        glob.compile_matcher(),
                    ));
                }
            }
        }
    }
    matchers
}

/// `additional_pass` finds the additional files of `tree` and loads each
/// one, and returns them with the schema that each file of the tree that a
/// glob matches dispatches to. It adds to `problems` a finding for each glob
/// that matches a document or an index, for each file that more than one
/// schema matches, and for each additional file that fails to load.
fn additional_pass(
    tree: &Tree,
    knowledges: &[Knowledge],
    loader: &mut dyn Loader,
    problems: &mut Vec<Finding>,
) -> (Vec<AdditionalFile>, BTreeMap<RepoPath, Option<SchemaRef>>) {
    // Additional files: this pass matches each file of the tree against the
    // `additional-files` globs of every schema. A file that matches is an
    // additional file unless it is a document, a schema, an index, or a
    // manifest.
    let matchers = additional_matchers(knowledges);
    let mut additional = Vec::new();
    let mut dispatch = std::collections::BTreeMap::new();
    for file in &tree.files {
        let matches: Vec<&(SchemaRef, String, GlobMatcher)> = matchers
            .iter()
            .filter(|(_, _, m)| m.is_match(file.path.relative()))
            .collect();
        if matches.is_empty() {
            continue;
        }
        // A glob must not match a document or a knowledge's index, because
        // sokf generates the index (SOKF_SCHEMA_5), nor an example, which
        // belongs to its schema, nor any other file of `schemas/`, which
        // holds nothing else (SOKF_FORMAT_3).
        let in_schemas = || {
            file.root
                .and_then(|k| knowledges[k].root.join("schemas"))
                .is_some_and(|d| file.path.starts_with(&d))
        };
        let what = match file.kind {
            FileKind::Document | FileKind::Schema => Some("document"),
            FileKind::Example => Some("example"),
            FileKind::Index => Some("index"),
            FileKind::Candidate if in_schemas() => Some("file of `schemas/`"),
            _ => None,
        };
        if let Some(what) = what {
            for (r, g, _) in &matches {
                let schema = &knowledges[r.knowledge].schemas[r.index];
                problems.push(schema.finding(
                    "SOKF_SCHEMA_5",
                    format!(
                        "the `additional-files` glob `{g}` matches the {what} `{}`",
                        file.path
                    ),
                ));
            }
            continue;
        }
        if file.kind == FileKind::Manifest {
            continue;
        }
        // sokf-implements: CONF-2_AC-5
        if matches.len() > 1 {
            let mut names: Vec<String> = matches
                .iter()
                .map(|(r, _, _)| knowledges[r.knowledge].schemas[r.index].id())
                .collect();
            names.sort();
            names.dedup();
            for (r, _, _) in &matches {
                let schema = &knowledges[r.knowledge].schemas[r.index];
                problems.push(schema.finding(
                    "SOKF_SCHEMA_6",
                    format!(
                        "{} matches the schemas {}, but a file can match only one schema",
                        file.path,
                        names.join(" and ")
                    ),
                ));
            }
        }
        let schema = if matches.len() == 1 {
            Some(matches[0].0)
        } else {
            None
        };
        dispatch.insert(file.path.clone(), schema);
        match loader.additional(&file.path) {
            Ok(None) => {}
            Ok(Some(source)) => {
                let parsed = loader.parse(&source, ParseMode::Plain);
                additional.push(AdditionalFile {
                    path: file.path.clone(),
                    source,
                    body: parsed.body,
                    segments: parsed.segments,
                    schema,
                });
            }
            Err(e) => problems.push(load_failure(&file.path, &e)),
        }
    }
    (additional, dispatch)
}

/// `asset_pass` returns the assets of knowledge `k`, and the problems that
/// the `asset-files` globs of its schemas cause.
// sokf-implements: FORMAT-1_AC-1
// sokf-implements: EXT-2_AC-1
fn asset_pass(
    tree: &Tree,
    knowledges: &[Knowledge],
    chain: &[usize],
    additional: &[AdditionalFile],
    fallback: Option<&dyn super::Fallback>,
) -> (Vec<Asset>, Vec<Finding>) {
    let k = chain[0];
    let knowledge = &knowledges[k];
    let mut problems = Vec::new();
    let mut matchers: Vec<(SchemaRef, String, GlobMatcher)> = Vec::new();
    // The store's own schemas come first, then the schemas that it inherits,
    // whose globs move to the same place under the store (SOKF_SCHEMA_98).
    let own = (0..knowledge.schemas.len()).map(|index| SchemaRef {
        knowledge: k,
        index,
    });
    for r in own.chain(super::extends::inherited_in(knowledges, chain)) {
        let from = &knowledges[r.knowledge].root;
        for g in &knowledges[r.knowledge].schemas[r.index].asset_globs {
            // The grammar reports a glob that lies outside the knowledge
            // (SOKF_SCHEMA_8), and this pass skips it, so the glob matches nothing.
            if !crate::grammar::glob_inside(g, from) {
                continue;
            }
            let g = super::extends::rebase(g, from, &knowledge.root);
            if let Ok(glob) = walk::repo_glob(&g) {
                matchers.push((r, g, glob.compile_matcher()));
            }
        }
    }
    if matchers.is_empty() {
        return (Vec::new(), problems);
    }
    let schemas_dir = knowledge.root.join("schemas");
    let mut assets = Vec::new();
    for file in tree.files.iter().filter(|f| f.root == Some(k)) {
        let matches: Vec<&(SchemaRef, String, GlobMatcher)> = matchers
            .iter()
            .filter(|(_, _, m)| m.is_match(file.path.relative()))
            .collect();
        if matches.is_empty() {
            continue;
        }
        let refused = match file.kind {
            FileKind::Manifest | FileKind::Index => Some("a reserved file"),
            FileKind::Schema | FileKind::Example => Some("a file under `schemas/`"),
            FileKind::Document => Some("a `.md` file"),
            FileKind::Candidate
                if schemas_dir
                    .as_ref()
                    .is_some_and(|d| file.path.starts_with(d)) =>
            {
                Some("a file under `schemas/`")
            }
            FileKind::Candidate if additional.iter().any(|a| a.path == file.path) => {
                Some("an additional file")
            }
            FileKind::Candidate => None,
        };
        if let Some(what) = refused {
            for (r, g, _) in &matches {
                let schema = &knowledges[r.knowledge].schemas[r.index];
                problems.push(schema.finding(
                    "SOKF_SCHEMA_7",
                    format!("The `asset-files` glob `{g}` matches {what}: {}", file.path),
                ));
            }
            continue;
        }
        let mut claimants: Vec<SchemaRef> = matches.iter().map(|(r, _, _)| *r).collect();
        claimants.sort_unstable();
        claimants.dedup();
        if claimants.len() > 1 {
            let names: Vec<String> = claimants
                .iter()
                .map(|r| knowledges[r.knowledge].schemas[r.index].id())
                .collect();
            for r in &claimants {
                let schema = &knowledges[r.knowledge].schemas[r.index];
                problems.push(schema.finding(
                    "SOKF_SCHEMA_9",
                    format!(
                        "{} matches the `asset-files` globs of the schemas {}, but a file can match only one schema",
                        file.path,
                        names.join(" and ")
                    ),
                ));
            }
            continue;
        }
        let sidecar_path = super::sidecar_path(&file.path);
        let sidecar = knowledge.by_path.get(&sidecar_path).copied();
        let has_sidecar =
            sidecar.is_some() || fallback.is_some_and(|f| f.is_document(&sidecar_path));
        assets.push(Asset {
            path: file.path.clone(),
            schema: claimants[0],
            sidecar,
            has_sidecar,
        });
    }
    (assets, problems)
}

fn load_failure(path: &RepoPath, e: &crate::Error) -> Finding {
    let message = match e {
        crate::Error::Io { source, .. } => format!("sokf cannot read the file: {source}"),
        other => format!("sokf cannot read the file: {other}"),
    };
    Finding::error(path.clone(), None, "SOKF_FORMAT_17", message)
}

// sokf-implements: SOKF_FORMAT_3
fn build_knowledge(
    tree: &Tree,
    k: usize,
    root: &RepoPath,
    loader: &mut dyn Loader,
    fallback: Option<&dyn super::Fallback>,
    problems: &mut Vec<Finding>,
) -> Knowledge {
    let manifest_path = root.join("manifest.sokf.yaml").expect("literal name");
    let mut knowledge = Knowledge {
        root: root.clone(),
        manifest: None,
        manifest_path: manifest_path.clone(),
        schemas: Vec::new(),
        documents: Vec::new(),
        indexes: Vec::new(),
        assets: Vec::new(),
        by_id: HashMap::new(),
        by_path: HashMap::new(),
        by_type: HashMap::new(),
        schemas_by_type: HashMap::new(),
        asset_by_path: HashMap::new(),
        asset_of_sidecar: HashMap::new(),
    };
    let schemas_dir = root.join("schemas");
    let mut examples = Vec::new();
    for file in tree.files.iter().filter(|f| f.root == Some(k)) {
        // `schemas/` holds Schema documents and their examples, which lie
        // directly in it, and indexes. A document in a subdirectory and any
        // other file are none of these (SOKF_FORMAT_3).
        // sokf-implements: FORMAT-6_AC-3
        if matches!(file.kind, FileKind::Document | FileKind::Candidate)
            && schemas_dir
                .as_ref()
                .is_some_and(|d| file.path.starts_with(d))
        {
            problems.push(Finding::error(
                file.path.clone(),
                None,
                "SOKF_FORMAT_3",
                "`schemas/` holds only the index and, each directly in it, Schema documents, named `<name>.schema.md`, and their examples, named `<name>.<states>.example.md`",
            ));
        }
        match file.kind {
            FileKind::Manifest => match loader.load(&file.path) {
                Ok(source) => {
                    knowledge.manifest = Some(manifest(yaml::parse(&source.text, 1), &file.path));
                }
                Err(e) => problems.push(load_failure(&file.path, &e)),
            },
            // When the loader doesn't read a schema, sokf uses the store's
            // metadata for the schema instead. When the store has none, the
            // loader reads the whole schema (CACHE-1_AC-25).
            FileKind::Schema => match loader.schema(&file.path) {
                Ok(read) => {
                    problems.extend(schema_name_problem(&file.path));
                    let schema = match read {
                        Some(doc) => SchemaDocument::new(doc),
                        None => match fallback.and_then(|f| f.schema_meta(&file.path)) {
                            Some(meta) => SchemaDocument::placeholder(file.path.clone(), meta),
                            None => match loader.full_document(&file.path) {
                                Ok(doc) => SchemaDocument::new(doc),
                                Err(e) => {
                                    problems.push(load_failure(&file.path, &e));
                                    continue;
                                }
                            },
                        },
                    };
                    if let Some(t) = &schema.type_const {
                        knowledge
                            .schemas_by_type
                            .entry(t.clone())
                            .or_default()
                            .push(knowledge.schemas.len());
                    }
                    knowledge.schemas.push(schema);
                }
                Err(e) => problems.push(load_failure(&file.path, &e)),
            },
            FileKind::Document => match loader.document(&file.path) {
                Ok(None) => {}
                // The build pairs assets with their sidecars later, so the
                // insert pairs none here.
                Ok(Some(doc)) => knowledge.insert_document(doc),
                Err(e) => problems.push(load_failure(&file.path, &e)),
            },
            FileKind::Index => match loader.index(&file.path) {
                Ok(None) => {}
                Ok(Some(index)) => knowledge.indexes.push(index),
                Err(e) => problems.push(load_failure(&file.path, &e)),
            },
            // An example joins none of the store's documents, so no index,
            // graph, id, key, link, include, or number counts it, and only
            // the check of its schema reads it.
            // sokf-implements: FORMAT-6_AC-6
            // sokf-implements: FORMAT-6_AC-7
            // sokf-implements: SOKF_FORMAT_261
            FileKind::Example => examples.push(file.path.clone()),
            FileKind::Candidate => {}
        }
    }
    pair_examples(tree, &mut knowledge, examples, problems);
    knowledge
}

/// `schema_name_problem` returns an error on the Schema document at `path`
/// when the part of its name before `.schema.md` isn't a slug, because an
/// example pairs with a schema by that part alone (`SOKF_FORMAT_257`).
// sokf-implements: SOKF_FORMAT_257
// sokf-implements: FORMAT-6_AC-9
fn schema_name_problem(path: &RepoPath) -> Option<Finding> {
    let name = walk::schema_name(path)?;
    if crate::markdown::is_slug(name) {
        return None;
    }
    Some(Finding::error(
        path.clone(),
        None,
        "SOKF_FORMAT_257",
        format!(
            "the name of a Schema document is a slug followed by `.schema.md`, but `{name}` isn't a slug"
        ),
    ))
}

/// `pair_examples` gives each example of `examples` to the schema of
/// `knowledge` beside it whose name comes before the first dot of the
/// example's name. It reports an example of no schema, because no check of
/// a schema would read it. A store that inherits the schema reaches the
/// examples through the schema itself, in the store that holds it.
// sokf-implements: FORMAT-6_AC-2
// sokf-implements: FORMAT-6_AC-5
// sokf-implements: FORMAT-5_AC-14
// sokf-implements: SOKF_FORMAT_258
fn pair_examples(
    tree: &Tree,
    knowledge: &mut Knowledge,
    examples: Vec<RepoPath>,
    problems: &mut Vec<Finding>,
) {
    for example in examples {
        let Some(schema) = walk::schema_of_example(&example) else {
            continue;
        };
        if let Some(owner) = knowledge.schemas.iter_mut().find(|s| s.doc.path == schema) {
            owner.examples.push(example);
            continue;
        }
        // A schema that the run failed to read has its own finding, and is
        // still the schema of its examples.
        if tree
            .file(&schema)
            .is_some_and(|f| f.kind == FileKind::Schema)
        {
            continue;
        }
        problems.push(Finding::error(
            example,
            None,
            "SOKF_FORMAT_258",
            format!(
                "the example belongs to no schema: no `{}` lies beside it, and an example is named after the schema whose examples it shows",
                schema.file_name()
            ),
        ));
    }
}

#[cfg(test)]
mod tests;
