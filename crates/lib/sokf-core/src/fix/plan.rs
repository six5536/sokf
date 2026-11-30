//! Within `Scope`, `plan` composes every rewrite of a file into the file's
//! new text, lists every move, and lists every index to write. A refused
//! move becomes a finding.

use std::{
    borrow::Cow,
    collections::{BTreeSet, HashMap},
};

use super::{
    AnchorEdit, Edit, Rename,
    edits::{ResourceEdit, definition_edit, include_edit, rewrite},
};
use crate::{
    Compiled, Expected, Finding, LineEnding, Located, Locator, Model, RepoPath, Result, Scope,
    check::{self, Ctx, DocView, LabelRepair, Placement, Repair},
    grammar::{SokfSchema, States},
    graph::resolve_to,
    include::{self, DefinitionEntry, render_definitions},
    index,
    markdown::{Body, IncludeTarget, LinkTarget, sokf_label},
    model::{
        Document, KeyIndex, ParseMode, SchemaDocument, SchemaRef,
        keys::{self, Label},
        parse_source,
    },
    source,
};

/// `Rewrite` is the new text of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rewrite {
    /// `path` is the path of the file after any move.
    pub path: RepoPath,
    /// `text` is the new text, with LF line endings.
    pub text: String,
    /// `eol` is the line ending to write the file with.
    pub eol: LineEnding,
}

/// `Move` is the move of a document from one path to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    /// `from` is the old path.
    pub from: RepoPath,
    /// `to` is the new path.
    pub to: RepoPath,
}

// sokf:begin fix-plan
/// `FixPlan` holds the changes that `--fix` makes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FixPlan {
    /// `rewrites` lists the files to rewrite.
    pub rewrites: Vec<Rewrite>,
    /// `creates` lists the indexes to create, with LF line endings
    /// (`SOKF_VALIDATION_36`).
    pub creates: Vec<Rewrite>,
    /// `moves` lists the documents to move.
    pub moves: Vec<Move>,
    /// `refused` holds the findings for the moves that the plan refuses
    /// because their target exists.
    pub refused: Vec<Finding>,
}
// sokf:end fix-plan

/// `plan` computes the repairs that `--fix` makes within `scope`. When `only`
/// is given, it plans repairs only for the documents in `only`. The reason is
/// that an incremental run loads more than the documents to repair: it also
/// loads the documents that the plan reads (CACHE-3_AC-1). `plan` computes the expected indexes from the
/// planned moves, so they describe the tree that the plan leaves.
// sokf-implements: SOKF_VALIDATION_14
// sokf-implements: SOKF_VALIDATION_19
// sokf-implements: SOKF_VALIDATION_22
// sokf-implements: SOKF_VALIDATION_24
// sokf-implements: SOKF_VALIDATION_32
// sokf-implements: SOKF_VALIDATION_33
// sokf-implements: CLI-4_AC-5
// sokf-implements: CLI-4_AC-34
pub fn plan(
    model: &Model,
    compiled: &Compiled,
    expected: &Expected,
    keys: &KeyIndex,
    scope: &Scope,
    only: Option<&std::collections::BTreeSet<RepoPath>>,
) -> Result<FixPlan> {
    let mut out = FixPlan::default();
    // Plan the moves first, because they change the paths that definition
    // blocks link to.
    let remap = plan_moves(&mut out, model, compiled, scope, only);

    let ctx = |knowledge: Option<usize>| Ctx::new(model, compiled, expected, keys, knowledge);
    // A fix touches no file of a store whose `extends` is broken
    // (FORMAT-5_AC-12), and no file whose schema breaks the grammar, because
    // without the schema's rules every anchor of the file reads as one that
    // names no key, and the repair of the anchors would remove them all
    // (CLI-4_AC-106).
    // sokf-implements: FORMAT-5_AC-12
    // sokf-implements: CLI-4_AC-106
    for (k, doc) in model.documents() {
        if only.is_some_and(|o| !o.contains(&doc.path)) || model.in_broken_store(&doc.path) {
            continue;
        }
        let schema = compiled.for_doc(model, k, doc).map(|(_, c)| c);
        if schema.is_none() && compiled.broken_for_doc(model, k, doc) {
            continue;
        }
        let states = schema
            .map(|c| check::states_of(doc.frontmatter.as_ref(), c))
            .unwrap_or_default();
        let view = check::doc_view(doc);
        plan_file(
            &mut out,
            view,
            schema,
            &states,
            &ctx(Some(k)),
            doc.source.eol,
            scope,
            &remap,
        )?;
    }
    for (k, knowledge) in model.knowledges.iter().enumerate() {
        for (i, schema) in knowledge.schemas.iter().enumerate() {
            // A schema that the run didn't read is a placeholder from the
            // cache store, with no text, so the plan never rewrites it.
            if !schema.loaded
                || only.is_some_and(|o| !o.contains(&schema.doc.path))
                || model.in_broken_store(&schema.doc.path)
            {
                continue;
            }
            // `schema-document` governs a Schema document only up to the
            // line that closes its fence, and captures no key and binds no
            // text there, so the plan takes no repair and no anchor from it,
            // and keeps each anchor of the guidance as written. It still
            // writes the includes and the definition block of the whole
            // file (SOKF_SCHEMA_15, SOKF_SCHEMA_111).
            let view = check::doc_view(&schema.doc);
            plan_file(
                &mut out,
                view,
                None,
                &States::default(),
                &ctx(Some(k)),
                schema.doc.source.eol,
                scope,
                &remap,
            )?;
            let r = SchemaRef {
                knowledge: k,
                index: i,
            };
            if let Some(compiled) = compiled.schema(r) {
                plan_examples(&mut out, schema, compiled, &ctx(Some(k)), scope)?;
            }
        }
    }
    for file in &model.additional {
        let schema = file.schema.and_then(|r| compiled.schema(r));
        // sokf-implements: CLI-4_AC-106
        if file.schema.is_some() && schema.is_none() {
            continue;
        }
        let view = check::additional_view(file);
        let k = include::knowledge_of_additional(model, file);
        plan_file(
            &mut out,
            view,
            schema,
            &States::default(),
            &ctx(k),
            file.source.eol,
            scope,
            &remap,
        )?;
    }
    plan_indexes(&mut out, model, expected, scope, only);
    out.rewrites.sort_by(|a, b| a.path.cmp(&b.path));
    out.creates.sort_by(|a, b| a.path.cmp(&b.path));
    out.moves.sort_by(|a, b| a.from.cmp(&b.from));
    Ok(out)
}

/// `plan_examples` plans the anchors of each example of the Schema document
/// `document`, whose compiled schema is `schema`, where the scope holds the
/// example or its schema. The engine checks the example at its states, with
/// the rules that read the repository turned off, as the check of the schema
/// does, and the plan writes the anchor of each key that the example
/// captures where its anchors are stale. It writes nothing else of the
/// example, because the example's links and includes name the files of
/// another project.
// sokf-implements: EXT-1_AC-10
fn plan_examples(
    out: &mut FixPlan,
    document: &SchemaDocument,
    schema: &SokfSchema,
    ctx: &Ctx<'_>,
    scope: &Scope,
) -> Result<()> {
    let ctx = Ctx {
        example: true,
        ..*ctx
    };
    for path in &document.examples {
        if !scope.contains(path) && !scope.contains(&document.doc.path) {
            continue;
        }
        // The check of the schema reports an example that can't be read.
        let Ok(source) = source::load(&ctx.model.tree.root, path) else {
            continue;
        };
        let parsed = parse_source(&source, ParseMode::Document);
        let doc = Document::new(source, parsed);
        let states = check::states_of(doc.frontmatter.as_ref(), schema);
        let view = check::doc_view(&doc);
        let checked = check::check_against(view, schema, &states, &ctx, Locator::schema(""));
        if !checked.anchors_stale {
            continue;
        }
        let anchors = AnchorEdit {
            body: &doc.body,
            placements: &checked.anchors,
            text: &doc.source.text,
            renames: &[],
        };
        let text = rewrite(
            &doc.source.text,
            &doc.segments,
            Vec::new(),
            &[],
            &[],
            Some(&anchors),
        )?;
        if text != doc.source.text {
            out.rewrites.push(Rewrite {
                path: path.clone(),
                text,
                eol: doc.source.eol,
            });
        }
    }
    Ok(())
}

/// `plan_moves` plans the move of each document in `scope`, and in `only`
/// when it is given, whose schema places it in another directory. A sidecar
/// moves with its asset. It adds each move to `out`, or a finding when a
/// target is taken, and returns the new path of each moved file by its old
/// path.
// sokf-implements: SOKF_VALIDATION_17
// sokf-implements: SOKF_VALIDATION_54
// sokf-implements: SOKF_VALIDATION_18
// sokf-implements: SOKF_VALIDATION_20
// sokf-implements: SOKF_VALIDATION_21
// sokf-implements: CLI-4_AC-23
fn plan_moves(
    out: &mut FixPlan,
    model: &Model,
    compiled: &Compiled,
    scope: &Scope,
    only: Option<&std::collections::BTreeSet<RepoPath>>,
) -> HashMap<RepoPath, RepoPath> {
    let mut remap: HashMap<RepoPath, RepoPath> = HashMap::new();
    let mut targets: BTreeSet<RepoPath> = BTreeSet::new();
    let planned = |path: &RepoPath| {
        scope.contains(path)
            && only.is_none_or(|o| o.contains(path))
            && !model.in_broken_store(path)
    };
    for (k, doc) in model.documents() {
        if !planned(&doc.path) {
            continue;
        }
        let Some((_, schema)) = compiled.for_doc(model, k, doc) else {
            continue;
        };
        let states = check::states_of(doc.frontmatter.as_ref(), schema);
        let Some(derived) = check::derived_dir(schema, &states) else {
            continue;
        };
        if check::placed(&doc.path, schema, &derived) {
            continue;
        }
        let Some(target) = derived.join(doc.path.file_name()) else {
            continue;
        };
        // A sidecar moves with its asset to the same directory, and both
        // keep their filenames. When either target exists, neither moves
        // (SOKF_VALIDATION_18, SOKF_VALIDATION_20).
        let mut pair: Vec<(RepoPath, RepoPath)> = vec![(doc.path.clone(), target)];
        if let Some((_, asset)) = model.asset_of(&doc.path)
            && let Some(asset_target) = derived.join(asset.path.file_name())
        {
            pair.push((asset.path.clone(), asset_target));
        }
        // sokf-implements: CLI-4_AC-33
        let occupied: Vec<&RepoPath> = pair
            .iter()
            .filter(|(_, to)| model.exists(to) || targets.contains(to))
            .map(|(_, to)| to)
            .collect();
        if !occupied.is_empty() {
            let names: Vec<String> = occupied.iter().map(ToString::to_string).collect();
            let what = if pair.len() > 1 {
                "the sidecar and its asset"
            } else {
                "the document"
            };
            out.refused.push(Finding::error(
                doc.path.clone(),
                None,
                "SOKF_VALIDATION_21",
                format!(
                    "cannot move {what} to {}: a file is already there",
                    names.join(", ")
                ),
            ));
            continue;
        }
        // sokf-implements: CLI-4_AC-24
        for (from, to) in pair {
            targets.insert(to.clone());
            remap.insert(from.clone(), to.clone());
            out.moves.push(Move { from, to });
        }
    }
    remap
}

/// `reference_renames` returns each reference that `--fix` respells, as
/// written and as rewritten (`SOKF_VALIDATION_24`, `SOKF_VALIDATION_32`):
///
/// - `--fix` respells a fragment that refers to a key or a heading by its
///   text with its slug: `[sokf:#User]` to `[sokf:#user]`, `](#User)` to
///   `](#user)`, and `]: #User` to `]: #user`.
/// - `--fix` respells a `sokf:` label with its canonical store prefix.
/// - `--fix` respells a path link to a document or an asset of any store as
///   its canonical label: `](/k/a.md#x)` to `][sokf:a#x]`, unless the link
///   has a title, which no link by label can keep (`SOKF_VALIDATION_67`).
/// - `--fix` respells the `to` of a `links` entry as its canonical id.
/// - `--fix` respells an include marker with its canonical target, which
///   identifies an asset by its sidecar's id rather than by its path.
///
/// Only the spelling changes: each rewritten reference leads to the same
/// target as before.
fn reference_renames(view: DocView<'_>, ctx: &Ctx<'_>) -> Vec<Rename> {
    let mut out = Vec::new();
    link_renames(&mut out, view, ctx);
    links_entry_renames(&mut out, view, ctx);
    include_renames(&mut out, view, ctx);
    out.sort();
    out.dedup();
    out
}

/// `link_renames` adds to `out` each link of the body of `view` that
/// `--fix` respells: a `sokf:` label, a path link without a title, and a
/// fragment that refers to a key by its text.
fn link_renames(out: &mut Vec<Rename>, view: DocView<'_>, ctx: &Ctx<'_>) {
    for link in &view.body.links {
        match &link.target {
            LinkTarget::Host(_) => {
                let (Some(k), Some(written), Some(parts)) =
                    (ctx.knowledge, sokf_label(link), Label::of(&link.target))
                else {
                    continue;
                };
                let (Ok(resolved), slug) = keys::resolve_slugged(ctx.model, ctx.keys, k, parts)
                else {
                    continue;
                };
                let fragment = slug.as_deref().or(parts.fragment);
                if let Some(canonical) =
                    ctx.model
                        .canonical_label(k, resolved.knowledge, parts.id, fragment)
                    && canonical != written
                {
                    out.push((
                        Some(link.lines()),
                        format!("[{written}]"),
                        format!("[{canonical}]"),
                    ));
                }
            }
            LinkTarget::Repo { .. } | LinkTarget::Relative { .. } => {
                let Some((label, include::PathFix::Writes)) = ctx.knowledge.and_then(|k| {
                    include::path_link_label(
                        ctx.model,
                        ctx.keys,
                        k,
                        view.path,
                        link,
                        &view.body.links,
                    )
                }) else {
                    continue;
                };
                let Some(written) = &link.inline else {
                    continue;
                };
                // The rename replaces each copy of the destination outside a
                // code span on the link's lines, read without their generated
                // anchors, as tramlines-md reads them, so it goes ahead only when
                // each copy is a link that it rewrites, and none lies in other
                // text, such as an escaped bracket or an attribute
                // (SOKF_VALIDATION_67).
                let (first, last) = link.lines();
                let on_lines = |from: usize, to: usize| from <= last && first <= to;
                let copies: usize = (first..=last)
                    .zip(view.text.lines().skip(first - 1))
                    .map(|(n, line)| {
                        view.body
                            .clean_line(n, line)
                            .match_indices(written.as_str())
                            .filter(|&(pos, _)| !view.body.in_code_span(n, pos))
                            .count()
                    })
                    .sum();
                let rewritten = view
                    .body
                    .links
                    .iter()
                    .filter(|other| {
                        let (from, to) = other.lines();
                        on_lines(from, to) && other.inline.as_ref() == Some(written)
                    })
                    .count();
                if copies > rewritten {
                    continue;
                }
                out.push((Some(link.lines()), written.clone(), format!("][{label}]")));
            }
            LinkTarget::Anchor(fragment) => {
                if let Err(keys::Unresolved::KeyForm(slug)) =
                    keys::resolve_in(ctx.keys, view.path, view.body, fragment)
                {
                    out.push((
                        Some(link.lines()),
                        format!("](#{fragment})"),
                        format!("](#{slug})"),
                    ));
                    out.push((None, format!("]: #{fragment}"), format!("]: #{slug}")));
                }
            }
            _ => {}
        }
    }
}

/// `links_entry_renames` adds to `out` the `to` of each `links` entry of
/// `view` that `--fix` respells as its canonical id: the id of the document,
/// or of the asset's sidecar, that it names.
fn links_entry_renames(out: &mut Vec<Rename>, view: DocView<'_>, ctx: &Ctx<'_>) {
    let (Some(k), Some(core)) = (ctx.knowledge, view.core) else {
        return;
    };
    // An entry runs to the line before the next entry, and the last
    // entry runs to the end of the frontmatter.
    let mut starts: Vec<usize> = core.links.iter().map(|e| e.line).collect();
    starts.sort_unstable();
    let last_of = |line: usize| {
        starts
            .iter()
            .find(|&&next| next > line)
            .map_or(view.body_line.saturating_sub(1), |next| next - 1)
    };
    for entry in &core.links {
        let Some(canonical) = resolve_to(ctx.model, k, &entry.to)
            .and_then(|target| check::canonical_to(ctx, k, &target))
            .filter(|canonical| *canonical != entry.to)
        else {
            continue;
        };
        // The value can be written plain, in double quotes, or in single
        // quotes, so the plan tries each spelling. It rewrites only a `to`
        // on a line of its own, whose value ends the line, because a longer
        // value can start with the same text, as a sidecar's path starts
        // with its asset's.
        let spellings = [
            entry.to.clone(),
            format!("\"{}\"", entry.to),
            format!("'{}'", entry.to),
        ];
        let lines = view.text.lines().enumerate();
        for (i, raw) in lines
            .take(last_of(entry.line))
            .skip(entry.line.saturating_sub(1))
        {
            let item = raw.trim_start();
            let value = item.strip_prefix("- ").unwrap_or(item).trim_end();
            let value = value.split_once(" #").map_or(value, |(v, _)| v.trim_end());
            if let Some(written) = spellings.iter().find(|w| value == format!("to: {w}")) {
                out.push((
                    Some((i + 1, i + 1)),
                    format!("to: {written}"),
                    format!("to: {canonical}"),
                ));
            }
        }
    }
}

/// `include_renames` adds to `out` each include marker of `view` that
/// `--fix` respells with its canonical target.
fn include_renames(out: &mut Vec<Rename>, view: DocView<'_>, ctx: &Ctx<'_>) {
    let Some(k) = ctx.knowledge else {
        return;
    };
    for block in &view.segments.regions {
        let written = block.target.clone();
        let canonical = match &IncludeTarget::parse(&block.target) {
            IncludeTarget::Document {
                store,
                id,
                fragment,
            } => ctx
                .model
                .document_in(k, store.as_deref(), id)
                .and_then(|(target, _)| {
                    ctx.model
                        .canonical_include(k, target, id, fragment.as_deref())
                }),
            IncludeTarget::File { path, region } => RepoPath::parse(path)
                .and_then(|rp| check::asset_include(ctx.model, k, &rp, region.as_deref())),
        };
        if let Some(canonical) = canonical
            && canonical != written
        {
            out.push((
                Some((block.open_line, block.open_line)),
                format!("sokf:include {written} -->"),
                format!("sokf:include {canonical} -->"),
            ));
        }
    }
}

/// `value_end` returns the number of the line after the value of the
/// top-level frontmatter key on line `line`: the value continues on each
/// following line that is indented or that is an item of a list, and on the
/// blank lines between them.
fn value_end(text: &str, line: usize) -> usize {
    let mut end = line + 1;
    for (i, l) in text.lines().enumerate().skip(line) {
        if l.starts_with([' ', '\t']) && !l.trim().is_empty() || l.starts_with("- ") || l == "-" {
            end = i + 2;
        } else if !l.trim().is_empty() {
            break;
        }
    }
    end
}

/// `plan_indexes` checks each index in `scope` and each index in a directory
/// that a move touches. When the text of such an index differs from its
/// expected text, `plan_indexes` adds the index to `out`. The plan rewrites
/// the index when it exists in the generated form, leaves it when it exists
/// in another form, and creates it when it doesn't exist.
/// When `only` is given, it plans only the directories of the index paths in
/// `only` and the directories that the moves touch. When the run hasn't
/// loaded an index, it reads the index from disk (CACHE-1_AC-18).
fn plan_indexes(
    out: &mut FixPlan,
    model: &Model,
    expected: &Expected,
    scope: &Scope,
    only: Option<&std::collections::BTreeSet<RepoPath>>,
) {
    let touched = index::touched(model, &out.moves);
    let dirs: Option<std::collections::BTreeSet<RepoPath>> = only.map(|o| {
        o.iter()
            .filter(|p| p.file_name() == "index.md")
            .filter_map(RepoPath::parent)
            .chain(touched.iter().cloned())
            .collect()
    });
    let indexes = index::expected_for(model, &out.moves, dirs.as_ref());
    for (path, text) in indexes.expected {
        let wanted = scope.contains(&path) || path.parent().is_some_and(|d| touched.contains(&d));
        if !wanted || model.in_broken_store(&path) {
            continue;
        }
        let held: Option<(Cow<'_, str>, LineEnding)> = match model.by_path(&path) {
            Some(Located::Index(_, file)) => {
                Some((Cow::Borrowed(&file.source.text), file.source.eol))
            }
            _ => model
                .tree
                .file(&path)
                .and_then(|_| crate::source::load(&model.tree.root, &path).ok())
                .map(|s| (Cow::Owned(s.text), s.eol)),
        };
        match held {
            // An index that is not in the generated form holds text that
            // the fix would destroy, so the fix leaves it, and the check
            // reports it (SOKF_VALIDATION_56).
            // sokf-implements: SOKF_VALIDATION_56
            Some((current, eol)) => {
                let held = expected
                    .layout
                    .same(&crate::include::index_pair(&path, &text, &current))
                    && crate::include::index_labels_as_written(&text, &current);
                if !held && index::is_generated(&current) {
                    out.rewrites.push(Rewrite { path, text, eol });
                }
            }
            // sokf-implements: CLI-12_AC-1
            None => out.creates.push(Rewrite {
                path,
                text,
                eol: LineEnding::Lf,
            }),
        }
    }
}

/// `include_edits` returns the edits that rewrite each stale include block
/// of `view` with its expected interior. A block that same-same finds the
/// same as its expected text stays as it is, and a stale one gets its
/// source's text as the source holds it, with no run of a formatter
/// (CLI-4_AC-50, CLI-4_AC-51, CLI-4_AC-115).
// sokf-implements: CLI-4_AC-50
// sokf-implements: CLI-4_AC-115
// sokf-implements: CLI-4_AC-51
fn include_edits(view: DocView<'_>, expected: &Expected) -> Vec<Edit> {
    let path = view.path;
    view.segments
        .regions
        .iter()
        .filter_map(|block| {
            let interior = expected.include(path, block.open_line)?;
            (expected.include_current(path, block.open_line, &block.content) == Some(false))
                .then(|| include_edit(block.open_line, block.close_line, interior))
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn plan_file(
    out: &mut FixPlan,
    view: DocView<'_>,
    schema: Option<&SokfSchema>,
    states: &States,
    ctx: &Ctx<'_>,
    eol: LineEnding,
    scope: &Scope,
    remap: &HashMap<RepoPath, RepoPath>,
) -> Result<()> {
    let expected = ctx.expected;
    let path = view.path;
    let in_scope = scope.contains(path);
    let mut includes: Vec<Edit> = Vec::new();
    let mut repairs: Vec<Repair> = Vec::new();
    let mut labels: Vec<LabelRepair> = Vec::new();
    let mut placements: Option<(Vec<Placement>, Vec<Rename>)> = None;
    // A sidecar's `resource` is its asset's path after the moves
    // (SOKF_VALIDATION_22). The edit replaces the whole value, which can run
    // over several lines, or inserts a missing `resource` after the `id`
    // line, or after the line that opens the frontmatter.
    let resource: Option<ResourceEdit> = if in_scope {
        ctx.model.asset_of(path).and_then(|(_, asset)| {
            let core = view.core?;
            let wanted = remap.get(&asset.path).unwrap_or(&asset.path);
            if core.resource.as_ref().and_then(|r| r.one()) == Some(wanted.as_str()) {
                return None;
            }
            Some(ResourceEdit {
                lines: core.line_of("resource").map(|l| l..value_end(view.text, l)),
                after: core.line_of("id").unwrap_or(1),
                value: wanted.as_str().to_string(),
            })
        })
    } else {
        None
    };
    if in_scope {
        includes = include_edits(view, expected);
        let renames = reference_renames(view, ctx);
        let checked =
            schema.map(|c| check::check_against(view, c, states, ctx, Locator::schema("")));
        if let Some(checked) = checked {
            repairs = checked.repairs;
            // sokf-implements: CLI-4_AC-108
            labels = checked.label_repairs;
            if checked.anchors_stale || !renames.is_empty() {
                placements = Some((checked.anchors, renames));
            }
        } else if !renames.is_empty() {
            placements = Some((Vec::new(), renames));
        }
    }
    let definition = definition_of(view, expected, remap, in_scope);
    if includes.is_empty()
        && repairs.is_empty()
        && labels.is_empty()
        && definition.is_none()
        && resource.is_none()
        && placements.is_none()
    {
        return Ok(());
    }
    // Without a schema, the edit of the anchors places none, so over the body
    // as parsed it would remove each anchor of the file. Over the body as
    // written, it keeps each anchor as text and still respells the
    // references (CLI-4_AC-107).
    // sokf-implements: CLI-4_AC-107
    let written = (schema.is_none() && placements.is_some() && !view.body.anchors.is_empty())
        .then(|| as_written(view.body));
    let anchors = placements.as_ref().map(|(placements, renames)| AnchorEdit {
        body: written.as_ref().unwrap_or(view.body),
        placements,
        text: view.text,
        renames,
    });
    let mut edits = includes;
    edits.extend(definition);
    edits.extend(resource.map(|r| r.edit()));
    let text = rewrite(
        view.text,
        view.segments,
        edits,
        &repairs,
        &labels,
        anchors.as_ref(),
    )?;
    if text == view.text {
        return Ok(());
    }
    out.rewrites.push(Rewrite {
        path: remap.get(path).cloned().unwrap_or_else(|| path.clone()),
        text,
        eol,
    });
    Ok(())
}

/// `definition_of` returns the edit that regenerates the definition block of
/// `view`, with each target that `remap` moves at its new path, where the
/// block differs from what `expected` holds for it. Outside `in_scope`, it
/// regenerates only a block that a move changes.
fn definition_of(
    view: DocView<'_>,
    expected: &Expected,
    remap: &HashMap<RepoPath, RepoPath>,
    in_scope: bool,
) -> Option<Edit> {
    let path = view.path;
    expected
        .definitions
        .get(path)
        .and_then(|d| d.as_ref())
        .and_then(|entries| {
            let remapped: Vec<DefinitionEntry> = entries
                .iter()
                .map(|e| DefinitionEntry {
                    label: e.label.clone(),
                    path: remap
                        .get(&e.path)
                        .cloned()
                        .unwrap_or_else(|| e.path.clone()),
                    slug: e.slug.clone(),
                })
                .collect();
            let regenerated = entries.iter().any(|e| remap.contains_key(&e.path));
            if !in_scope && !regenerated {
                return None;
            }
            let rendered = render_definitions(&remapped);
            let current = view.segments.definition.as_ref();
            let differs = match current {
                None => !rendered.is_empty(),
                Some(d) => {
                    d.trailing
                        || !crate::include::labels_as_written(&remapped, d)
                        || !expected.layout.same(&crate::include::definition_pair(
                            path,
                            rendered.trim_end(),
                            d.text.trim_end(),
                        ))
                }
            };
            differs.then(|| definition_edit(view.text, current.map(|d| d.line), &rendered))
        })
}

/// `as_written` returns `body` without its anchors, with each code span at
/// its columns in the text as written, where the anchors still stand. An
/// edit of the anchors over it removes no anchor, and makes each rename
/// outside the code spans.
fn as_written(body: &Body) -> Body {
    // The anchors on `line` that stand before column `col` of the text
    // without anchors, or at it when `at` holds, in bytes.
    let before = |line: usize, col: usize, at: bool| -> usize {
        body.anchors
            .iter()
            .filter(|a| a.line == line && (a.col < col || at && a.col == col))
            .map(|a| a.rendered().len())
            .sum()
    };
    let mut out = body.clone();
    for span in &mut out.code_spans {
        let (line, start, end) = *span;
        *span = (
            line,
            start + before(line, start, true),
            end + before(line, end, false),
        );
    }
    out.anchors.clear();
    out
}

#[cfg(test)]
mod tests;
