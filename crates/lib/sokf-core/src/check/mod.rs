//! This module checks documents against the validation specification, with
//! one submodule for each group of criteria. The check engine checks the
//! grammar's rules, and the `host` module answers the engine's questions
//! about the repository.

mod assets;
mod config;
mod conflicts;
mod coverage;
mod current_links;
mod deprecated;
mod examples;
mod frontmatter;
mod generated;
pub(crate) mod headings;
mod host;
mod index;
mod lifecycle;
mod link_rules;
mod links;
mod manifest;
mod markers;
mod plans;
mod schema_document;
mod unit_types;
mod verified;
mod warnings;

use std::collections::{BTreeMap, BTreeSet, HashSet};

pub use config::{check_config, leftover_packs};
pub use coverage::{Citation, Citations};
pub(crate) use examples::examine;
pub use generated::asset_include;
pub use host::{SchemaHost, SokfHost, check_against};
pub use index::check_indexes;
pub use lifecycle::{derived_dir, placed};
pub(crate) use links::canonical_to;
pub use plans::{capture_plans_of, planned_by};
pub use tramlines_md::check::{
    Capture, CheckOutput, LabelRepair, Placement, Repair, Spot, heading_col, placements,
};

use crate::{
    Body, Compiled, Expected, Finding, Indexes, Locator, Model, RepoPath, Segments, Spanned,
    grammar::{KeyScope, SokfSchema, States},
    model::{CoreFields, KeyEntry, KeyIndex, Query},
};

/// A `DocView` is what a check sees of a document, an example, or an
/// additional file.
#[derive(Debug, Clone, Copy)]
pub struct DocView<'a> {
    /// The file.
    pub path: &'a RepoPath,
    /// The core fields, or `None` for an additional file.
    pub core: Option<&'a CoreFields>,
    /// The frontmatter as written.
    pub frontmatter: Option<&'a Spanned>,
    /// The body.
    pub body: &'a Body,
    /// The markers.
    pub segments: &'a Segments,
    /// The number of lines.
    pub line_count: usize,
    /// The whole text, with LF line endings.
    pub text: &'a str,
    /// The line that the body starts on.
    pub body_line: usize,
}

impl<'a> DocView<'a> {
    /// `engine` returns the view that the check engine sees. The view
    /// carries the frontmatter only when the core check found frontmatter
    /// to read.
    pub fn engine(&self) -> tramlines_md::check::DocView<'a> {
        tramlines_md::check::DocView {
            path: self.path,
            frontmatter: self.core.filter(|c| c.present).and(self.frontmatter),
            body: self.body,
            segments: self.segments,
            line_count: self.line_count,
            text: self.text,
            body_line: self.body_line,
        }
    }
}

/// A `Ctx` holds the state that every check of a run shares.
#[derive(Debug, Clone, Copy)]
pub struct Ctx<'a> {
    /// The model.
    pub model: &'a Model,
    /// The compiled schemas.
    pub compiled: &'a Compiled,
    /// The expected generated content.
    pub expected: &'a Expected,
    /// The captured keys of every document.
    pub keys: &'a KeyIndex,
    /// The knowledge that the checked file belongs to.
    pub knowledge: Option<usize>,
    /// Whether the checked file is an example of a schema, which turns off
    /// every rule that depends on the repository, because an example
    /// describes another project.
    pub example: bool,
}

impl<'a> Ctx<'a> {
    /// `new` returns the context of a check of a file in `knowledge` that
    /// is no example.
    pub fn new(
        model: &'a Model,
        compiled: &'a Compiled,
        expected: &'a Expected,
        keys: &'a KeyIndex,
        knowledge: Option<usize>,
    ) -> Self {
        Ctx {
            model,
            compiled,
            expected,
            keys,
            knowledge,
            example: false,
        }
    }
}

/// `states_of` returns a document's lifecycle states, one for each
/// dimension that the document carries.
pub fn states_of(frontmatter: Option<&Spanned>, schema: &SokfSchema) -> States {
    schema.core.states(frontmatter)
}

/// `capture_keys_of` captures the keys of the loaded documents in `only`,
/// or the keys of every loaded document when `only` is `None`, and the
/// anchors that the engine keeps in them for the units that break their
/// rules. The key index needs this pre-pass before any fragment can
/// resolve.
pub fn capture_keys_of(
    model: &Model,
    compiled: &Compiled,
    only: Option<&BTreeSet<RepoPath>>,
) -> KeyIndex {
    let mut keys = KeyIndex::default();
    let empty = KeyIndex::default();
    let expected = &Expected::default();
    for (k, doc) in model.documents() {
        if only.is_some_and(|o| !o.contains(&doc.path)) {
            continue;
        }
        let Some((_, schema)) = compiled.for_doc(model, k, doc) else {
            continue;
        };
        let ctx = Ctx::new(model, compiled, expected, &empty, Some(k));
        model.watch(&doc.path);
        let out = check_against(
            doc_view(doc),
            schema,
            &states_of(doc.frontmatter.as_ref(), schema),
            &ctx,
            Locator::schema(""),
        );
        model.unwatch();
        // Each capture takes the id of the anchor that names its key, which
        // the engine gives (`Capture::anchor`): a reference to a key, such as
        // a line of a fence that pairs with an item, can spell the key
        // otherwise, and its own id would file one key under two ids. The
        // engine lists the anchor of each key, then each anchor that a unit
        // which breaks its rule holds, which names no key.
        let ids: Vec<String> = out.captures.iter().map(|c| c.anchor.clone()).collect();
        let captured: HashSet<&str> = ids.iter().map(String::as_str).collect();
        for anchor in &out.anchors {
            if !captured.contains(anchor.id.as_str()) {
                keys.add_anchor(doc.path.clone(), anchor.id.clone());
            }
        }
        let capped = model.knowledges[k].capped();
        let holders = anchor_holders(&out, &ids);
        for ((c, id), holds_anchor) in out.captures.iter().cloned().zip(ids).zip(holders) {
            keys.add(KeyEntry {
                id,
                key: c.key,
                path: doc.path.clone(),
                line: c.line,
                heading_slug: c.heading_slug,
                holds_anchor,
                scope: cap(c.scope, capped),
                knowledge: k,
                rule_id: c.rule_id,
            });
        }
    }
    keys
}

/// `anchor_holders` tells, for each capture of `out`, whether it holds the
/// anchor of its key, whose id `ids` gives at the same index: a heading
/// whose own slug is the id, which is its anchor already, or the capture
/// that the engine places the anchor at. The captures of one block, such as
/// the lines of one fence, share the block's spot, so of the captures of
/// the anchor's key at its spot, the holder is the one that the engine's
/// `holder` chooses: a heading, else the first whose rule neither pairs nor
/// declares `key-repeats`, else the first that doesn't pair, because the
/// others only refer to the key. The engine places the anchor at its
/// holder's spot, and names the key as the holder reads it, but doesn't
/// export which capture that is.
// sokf-implements: EXT-9_AC-12
fn anchor_holders(out: &CheckOutput, ids: &[String]) -> Vec<bool> {
    let caps = &out.captures;
    let mut holds: Vec<bool> = caps
        .iter()
        .zip(ids)
        .map(|(c, id)| c.heading_slug.as_deref() == Some(id.as_str()))
        .collect();
    for anchor in &out.anchors {
        let at: Vec<usize> = (0..caps.len())
            .filter(|&i| {
                let c = &caps[i];
                ids[i] == anchor.id && c.spot == anchor.spot && c.key == anchor.key
            })
            .collect();
        let holder = at
            .iter()
            .find(|&&i| caps[i].heading_slug.is_some())
            .or_else(|| {
                at.iter()
                    .find(|&&i| caps[i].pairs.is_none() && !caps[i].repeats)
            })
            .or_else(|| at.iter().find(|&&i| caps[i].pairs.is_none()));
        if let Some(&i) = holder {
            holds[i] = true;
        }
    }
    holds
}

/// `cap` returns `scope` capped at the store when the store's manifest
/// declares `unique: knowledge`: a key of repository scope is then unique
/// only within its store (`SOKF_FORMAT_208`).
// sokf-implements: SOKF_FORMAT_69
// sokf-implements: SOKF_FORMAT_208
// sokf-implements: FORMAT-5_AC-1
fn cap(scope: KeyScope, capped: bool) -> KeyScope {
    match scope {
        KeyScope::Host(h) if capped && h == "repository" => KeyScope::Host("knowledge".into()),
        other => other,
    }
}

/// `doc_view` returns a document as a check sees it.
pub fn doc_view(doc: &crate::Document) -> DocView<'_> {
    DocView {
        path: &doc.path,
        core: Some(&doc.core),
        frontmatter: doc.frontmatter.as_ref(),
        body: &doc.body,
        segments: &doc.segments,
        line_count: doc.line_count(),
        text: &doc.source.text,
        body_line: doc.body_line,
    }
}

/// `additional_view` returns an additional file as a check sees it.
pub fn additional_view(file: &crate::model::AdditionalFile) -> DocView<'_> {
    DocView {
        path: &file.path,
        core: None,
        frontmatter: None,
        body: &file.body,
        segments: &file.segments,
        line_count: file.source.line_count(),
        text: &file.source.text,
        body_line: 1,
    }
}

/// A `RunOutput` is what one run of the checker produces: the findings of the
/// checks that run every time, the findings of each checked document, and
/// the citations that the checked documents resolved (CACHE-1_AC-14).
#[derive(Debug, Default)]
pub struct RunOutput {
    /// The findings of the build, the manifests, and the assets, which
    /// every run makes afresh.
    pub fresh: Vec<Finding>,
    /// The findings of each checked document, schema document, index, and
    /// additional file, by its path. The findings of a schema document
    /// include its compile problems.
    pub documents: BTreeMap<RepoPath, Vec<Finding>>,
    /// The citations that the checked documents resolved, by source.
    pub citations: BTreeMap<RepoPath, Vec<(RepoPath, Citation)>>,
}

impl RunOutput {
    /// `findings` returns every finding of the run.
    pub fn findings(&self) -> Vec<Finding> {
        let mut all = self.fresh.clone();
        for list in self.documents.values() {
            all.extend(list.iter().cloned());
        }
        all
    }
}

/// `run` runs every step of the check over every knowledge and every
/// additional file, and returns the findings.
// sokf-implements: SOKF_VALIDATION_1
// sokf-implements: CLI-4_AC-1
pub fn run(
    model: &Model,
    compiled: &Compiled,
    expected: &Expected,
    keys: &KeyIndex,
    indexes: &Indexes,
) -> Vec<Finding> {
    run_units(
        model,
        compiled,
        expected,
        keys,
        indexes,
        None,
        Vec::new(),
        true,
    )
    .findings()
}

/// `run_units` runs the checks of the documents in `units`, or of every
/// document when `units` is `None`. With `fresh`, it also runs the checks
/// that run every time. Before the coverage pass, it adds the stored
/// citations of the units to the citations that the run resolves. It adds
/// only the stored citations from sources outside this run's checks
/// (CACHE-1_AC-14).
// sokf-implements: SOKF_VALIDATION_1
// sokf-implements: CLI-4_AC-20
// sokf-implements: CACHE-1_AC-4
#[allow(clippy::too_many_arguments)]
pub fn run_units(
    model: &Model,
    compiled: &Compiled,
    expected: &Expected,
    keys: &KeyIndex,
    indexes: &Indexes,
    units: Option<&BTreeSet<RepoPath>>,
    stored_citations: Vec<(RepoPath, Citation)>,
    fresh: bool,
) -> RunOutput {
    let mut out = RunOutput::default();
    // The run checks no file of a store whose `extends` is broken, and
    // checks every other store as usual (FORMAT-5_AC-10).
    // sokf-implements: FORMAT-5_AC-10
    let broken: Vec<bool> = (0..model.knowledges.len())
        .map(|k| model.broken(k).is_some())
        .collect();
    let checked =
        |path: &RepoPath| units.is_none_or(|u| u.contains(path)) && !model.in_broken_store(path);
    let ctx = |knowledge: Option<usize>| Ctx::new(model, compiled, expected, keys, knowledge);
    if fresh {
        out.fresh.extend(repository_findings(model, compiled));
    }
    // The link check keeps every citation that it resolves, and the
    // coverage pass reads them after the run checks every document. The
    // model records the reads of each file against that file
    // (CACHE-1_AC-4).
    let mut citations = Citations::default();
    for (k, knowledge) in model.knowledges.iter().enumerate() {
        let ctx = ctx(Some(k));
        if fresh {
            out.fresh.extend(manifest::check(knowledge));
            if !broken[k] {
                out.fresh.extend(assets::check_assets(model, knowledge));
            }
        }
        for doc in &knowledge.documents {
            // A document of a broken store gets no findings, but its links
            // still cite the documents of other stores, whose coverage
            // counts them (FORMAT-5_AC-11).
            // sokf-implements: FORMAT-5_AC-11
            if broken[k] && units.is_none_or(|u| u.contains(&doc.path)) {
                check_unit(model, &mut out, &mut citations, &doc.path, |c| {
                    let _ = links::check_document(doc_view(doc), &ctx, c);
                    Vec::new()
                });
                continue;
            }
            if !checked(&doc.path) {
                continue;
            }
            check_unit(model, &mut out, &mut citations, &doc.path, |c| {
                check_document(k, doc, &ctx, c)
            });
        }
        // A schema document is a unit, as a document is. The run checks it
        // when it's dirty, and stores its output under its path
        // (CACHE-1_AC-4).
        for (i, schema) in knowledge.schemas.iter().enumerate() {
            if !checked(&schema.doc.path) {
                continue;
            }
            check_unit(model, &mut out, &mut citations, &schema.doc.path, |c| {
                check_schema_unit(k, i, &ctx, c)
            });
        }
    }
    // The index of each directory in `indexes` is a unit. In an incremental
    // run, `indexes` holds only the touched directories. The run stores the
    // output of each index under its path, and the output is empty when the
    // index is current (CACHE-1_AC-19).
    // The warning that the formatter failed on an index lies at the
    // formatter's configuration file, and belongs to the index's output.
    let mut index_findings = index::check_indexes_by_index(model, indexes, &expected.layout);
    for path in indexes.expected.keys() {
        if !checked(path) {
            continue;
        }
        out.documents.insert(
            path.clone(),
            index_findings.remove(path).unwrap_or_default(),
        );
    }
    // An additional file is a unit, as a document is (CACHE-1_AC-20).
    for file in &model.additional {
        if !checked(&file.path) {
            continue;
        }
        let knowledge = crate::include::knowledge_of_additional(model, file);
        let ctx = ctx(knowledge);
        check_unit(model, &mut out, &mut citations, &file.path, |c| {
            check_additional(file, &ctx, c)
        });
    }
    // A file outside the knowledge roots is a unit for its markers. When
    // the file is also an additional file, both checks share one output.
    for (path, rows) in &model.markers {
        if !checked(path) {
            continue;
        }
        let ctx = ctx(None);
        check_unit(model, &mut out, &mut citations, path, |c| {
            markers::check(path, rows, &ctx, c)
        });
    }
    for (target, citation) in stored_citations {
        citations.add(target, citation);
    }
    // After the run checks every document, it checks what other documents
    // say about each document: whether its keys are unique, whether it has
    // the citations it needs, and, for a deprecated document, which
    // citations still point to it.
    for (k, doc) in model.documents() {
        if !checked(&doc.path) {
            continue;
        }
        model.watch(&doc.path);
        let mut findings = uniqueness_of(model, keys, doc);
        findings.extend(coverage::check_document(
            model, compiled, keys, &citations, k, doc,
        ));
        findings.extend(deprecated::check_document(model, &citations, k, doc));
        model.unwatch();
        out.documents
            .entry(doc.path.clone())
            .or_default()
            .extend(findings);
    }
    out
}

/// `repository_findings` returns the findings that every run makes afresh
/// before it checks each knowledge: the problems of the model, the compile
/// problems that belong to no schema, and the findings of the identities of
/// the stores.
fn repository_findings(model: &Model, compiled: &Compiled) -> Vec<Finding> {
    // A compile problem of a schema goes in that schema's output. A compile
    // problem that belongs to no schema, such as one in the grammar
    // itself, goes in the findings that every run makes afresh.
    let schema_paths: BTreeSet<&RepoPath> = model
        .knowledges
        .iter()
        .flat_map(|k| k.schemas.iter().map(|s| &s.doc.path))
        .collect();
    // The problems of a file of a broken store are among the checks that
    // the run skips (FORMAT-5_AC-10).
    let mut findings: Vec<Finding> = model
        .problems
        .iter()
        .filter(|p| {
            model
                .knowledge_of(&p.path)
                .is_none_or(|k| model.broken(k).is_none())
        })
        .cloned()
        .collect();
    findings.extend(
        compiled
            .problems
            .iter()
            .filter(|p| !schema_paths.contains(&p.path))
            .cloned(),
    );
    findings.extend(manifest::check_identities(model));
    findings.extend(manifest::check_extends(model));
    findings
}

/// `check_schema_unit` runs the checks of the schema document `i` of the
/// knowledge `k`. It reports the schema's compile problems, then checks the
/// document's conflicts, its schema, its frontmatter and ids, its links,
/// and its generated blocks.
fn check_schema_unit(k: usize, i: usize, ctx: &Ctx<'_>, citations: &mut Citations) -> Vec<Finding> {
    let knowledge = &ctx.model.knowledges[k];
    let schema = &knowledge.schemas[i];
    let mut findings: Vec<Finding> = ctx
        .compiled
        .problems
        .iter()
        .filter(|p| p.path == schema.doc.path)
        .cloned()
        .collect();
    findings.extend(conflicts::check(&schema.doc));
    let structure = schema_document::check_schema(knowledge, i, ctx);
    // A document without a fence draws a missing block from the check of its
    // structure (TLMD_152), so the problem that it has no fence would report
    // the one mistake twice, as a new Schema document shows before its
    // writer writes the schema.
    if structure.iter().any(|f| f.criterion == "TLMD_152") {
        findings.retain(|f| f.criterion != "SOKF_SCHEMA_1");
    }
    findings.extend(structure);
    findings.extend(frontmatter::check_core(&schema.doc));
    findings.extend(frontmatter::check_ids(ctx.model, k, &schema.doc));
    findings.extend(links::check_document(doc_view(&schema.doc), ctx, citations));
    findings.extend(generated::check(doc_view(&schema.doc), ctx, citations));
    findings.extend(verified::check(&schema.doc, ctx));
    findings
}

/// `check_unit` runs `check` on the unit at `path`. The model records the
/// reads of the check against `path`. `check_unit` adds the findings of the
/// check, and the citations that the check resolves, to the unit's output.
fn check_unit(
    model: &Model,
    out: &mut RunOutput,
    citations: &mut Citations,
    path: &RepoPath,
    check: impl FnOnce(&mut Citations) -> Vec<Finding>,
) {
    model.watch(path);
    let before = citations.len();
    let findings = check(citations);
    out.citations
        .entry(path.clone())
        .or_default()
        .extend(citations.since(before));
    model.unwatch();
    out.documents
        .entry(path.clone())
        .or_default()
        .extend(findings);
}

/// `check_document` runs the checks of one document. These checks need no
/// result from another check. They check the document's frontmatter and
/// ids, its schema, its asset, its links, its generated blocks, its `rel`
/// values, and whether its `verified` entries have lapsed.
// sokf-implements: FORMAT-1_AC-2
pub fn check_document(
    k: usize,
    doc: &crate::Document,
    ctx: &Ctx<'_>,
    citations: &mut Citations,
) -> Vec<Finding> {
    let mut findings = frontmatter::check(k, doc, ctx);
    findings.extend(conflicts::check(doc));
    findings.extend(schema_document::check_typed(doc, ctx));
    findings.extend(assets::check_document(doc, ctx));
    findings.extend(links::check_document(doc_view(doc), ctx, citations));
    findings.extend(generated::check(doc_view(doc), ctx, citations));
    findings.extend(warnings::check(doc));
    findings.extend(verified::check(doc, ctx));
    findings
}

/// `check_additional` runs the checks of one additional file, which check
/// its links, its generated blocks, and its schema.
pub fn check_additional(
    file: &crate::model::AdditionalFile,
    ctx: &Ctx<'_>,
    citations: &mut Citations,
) -> Vec<Finding> {
    let view = additional_view(file);
    let mut findings = links::check_document(view, ctx, citations);
    findings.extend(generated::check(view, ctx, citations));
    if let Some(r) = file.schema {
        findings.extend(schema_document::check_additional(view, r, ctx));
    }
    findings
}

/// `uniqueness_of` checks that each key of one document is unique beyond
/// that document, in the key's scope. The finding for a clash names the key
/// and the other documents that capture it (grammar `unique`).
// sokf-implements: EXT-3_AC-1
// sokf-implements: EXT-5_AC-1
// sokf-implements: EXT-5_AC-4
fn uniqueness_of(model: &Model, keys: &KeyIndex, doc: &crate::Document) -> Vec<Finding> {
    let mut findings = Vec::new();
    // The clashes are gathered by the key's slug, the id of its anchor,
    // because the slug is what must be unique: a key that the document
    // captures on two lines, such as an item and the heading that pairs with
    // it, clashes once.
    let mut clashes: BTreeMap<String, Vec<RepoPath>> = BTreeMap::new();
    for e in keys.of_document(&doc.path) {
        let s = e.id.clone();
        // Two captures in one document belong to the document's own check
        // (grammar `unique`, document scope). That check can tell a pairing
        // that `for-each-key-of` demands from a clash. A report here would list
        // the document as clashing with itself.
        let entries: &[KeyEntry] = match &e.scope {
            KeyScope::Host(scope) if scope == "knowledge" => {
                model.note(Query::KeyKnowledge {
                    knowledge: e.knowledge,
                    slug: s.clone(),
                });
                keys.knowledge
                    .get(&(e.knowledge, s))
                    .map(Vec::as_slice)
                    .unwrap_or_default()
            }
            KeyScope::Host(scope) if scope == "repository" => {
                model.note(Query::KeyRepository(s.clone()));
                keys.repository
                    .get(&s)
                    .map(Vec::as_slice)
                    .unwrap_or_default()
            }
            _ => continue,
        };
        let others: Vec<RepoPath> = entries
            .iter()
            .filter(|o| o.path != e.path)
            .map(|o| o.path.clone())
            .collect();
        if others.is_empty() {
            continue;
        }
        clashes.entry(e.id.clone()).or_default().extend(others);
    }
    for (id, mut others) in clashes {
        others.sort();
        others.dedup();
        // The finding stands at the first capture by line that holds the
        // key's anchor, as the finding of an uncited key does (EXT-9_AC-12),
        // else at the key's first capture by any rule, and it names the key
        // as that capture spells it.
        let Some(at) = keys.anchor_capture(&doc.path, &id) else {
            continue;
        };
        let names: Vec<String> = others.iter().map(ToString::to_string).collect();
        findings.push(Finding::error(
            doc.path.clone(),
            Some(at.line),
            "SOKF_FORMAT_69",
            format!("key `{}` is also captured by {}", at.key, names.join(", ")),
        ));
    }
    findings
}
