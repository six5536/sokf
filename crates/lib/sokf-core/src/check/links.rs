//! This module checks links: labels, fragments, paths, images, footnotes,
//! and mirroring (`SOKF_FORMAT_30`, `SOKF_FORMAT_37`, `SOKF_FORMAT_41`,
//! `SOKF_FORMAT_53`, `SOKF_FORMAT_60` to `SOKF_FORMAT_76`, and `SOKF_FORMAT_157` to
//! `SOKF_FORMAT_159`).

use super::{Citations, Ctx, DocView, deprecated::Citer};
use crate::{
    Finding, RepoPath,
    graph::{Target, resolve_to},
    include::PathFix,
    markdown::{Link, LinkTarget, is_url, sokf_label},
    model::{
        CoreFields,
        frontmatter::Resource,
        keys::{self, Label, Unresolved},
    },
};

/// `check_document` checks every body link, image, and footnote of a
/// document or additional file, and the `resource`, `sources`, and `links`
/// of its frontmatter. It records each `sokf:` label that resolves in a typed
/// document or an additional file in `citations`. The coverage pass and the
/// pass of a deprecated document read `citations`.
// sokf-implements: SOKF_FORMAT_53
// sokf-implements: SOKF_FORMAT_60
// sokf-implements: SOKF_FORMAT_64
// sokf-implements: SOKF_FORMAT_65
// sokf-implements: SOKF_FORMAT_66
// sokf-implements: SOKF_FORMAT_70
// sokf-implements: SOKF_FORMAT_71
// sokf-implements: SOKF_FORMAT_72
// sokf-implements: SOKF_FORMAT_73
// sokf-implements: SOKF_FORMAT_74
// sokf-implements: SOKF_FORMAT_75
// sokf-implements: SOKF_FORMAT_76
// sokf-implements: SOKF_FORMAT_157
// sokf-implements: SOKF_FORMAT_158
// sokf-implements: SOKF_FORMAT_159
// sokf-implements: FORMAT-2_AC-7
// sokf-implements: FORMAT-2_AC-8
pub fn check_document(doc: DocView<'_>, ctx: &Ctx<'_>, citations: &mut Citations) -> Vec<Finding> {
    let mut findings = Vec::new();
    let path = doc.path;
    let fail =
        |findings: &mut Vec<Finding>, line: Option<usize>, msg: String, key: &'static str| {
            findings.push(Finding::error(path.clone(), line, key, msg));
        };
    let knowledge = ctx.knowledge;
    let citer = Citer::of(doc, ctx);
    for link in &doc.body.links {
        check_link(link, doc, ctx, &mut findings, citations, citer.as_ref());
    }
    suffix_clashes(doc, ctx, &mut findings);
    let Some(core) = doc.core else {
        return findings;
    };
    check_footnotes(doc, core, &mut findings);
    check_resources(doc, core, ctx, &mut findings);
    // Each `links` entry must resolve, and a body link must mirror it.
    let Some(k) = knowledge else {
        return findings;
    };
    for entry in &core.links {
        let Some(target) = resolve_to(ctx.model, k, &entry.to) else {
            let (message, key) = unresolved_entry(ctx, k, &entry.to);
            fail(&mut findings, Some(entry.line), message, key);
            continue;
        };
        // A `supersedes` entry names a replacement of its target, which the
        // pass of a deprecated target reads (SOKF_VALIDATION_64).
        // sokf-implements: SOKF_VALIDATION_64
        if entry.rel == "supersedes"
            && let (
                Target::Document {
                    path: target_path, ..
                },
                Some(citer),
            ) = (&target, &citer)
        {
            citations.add(target_path.clone(), citer.declare(entry.line));
        }
        // An entry must refer to a document or an asset by its canonical id, not
        // by a path or by an id with a longer store prefix.
        if let Some(canonical) = canonical_to(ctx, k, &target)
            && canonical != entry.to
        {
            fail(
                &mut findings,
                Some(entry.line),
                format!(
                    "write the `links` entry `to: {}` as `to: {canonical}`",
                    entry.to
                ),
                "SOKF_FORMAT_65",
            );
        }
        if !mirrored(doc, ctx, k, &target) {
            fail(
                &mut findings,
                Some(entry.line),
                format!(
                    "`links` entry `to: {}` has no body link that mirrors it",
                    entry.to
                ),
                "SOKF_FORMAT_75",
            );
        }
    }
    findings
}

/// `check_footnotes` reports each footnote of a document whose label
/// matches no `sources[].id`.
// sokf-implements: SOKF_FORMAT_41
fn check_footnotes(doc: DocView<'_>, core: &CoreFields, findings: &mut Vec<Finding>) {
    // Each footnote label must match a `sources[].id`.
    for (label, line) in &doc.body.footnote_refs {
        if !core.sources.iter().any(|s| s.id.as_deref() == Some(label)) {
            findings.push(Finding::error(
                doc.path.clone(),
                Some(*line),
                "SOKF_FORMAT_41",
                format!("footnote `[^{label}]` matches no `sources[].id`"),
            ));
        }
    }
}

/// `check_resources` reports each path in the `resource` and the
/// `sources[].resource` of a document that names no file, and each
/// `sources[].resource` that is neither a path nor a URL.
// sokf-implements: SOKF_FORMAT_30
// sokf-implements: SOKF_FORMAT_37
fn check_resources(
    doc: DocView<'_>,
    core: &CoreFields,
    ctx: &Ctx<'_>,
    findings: &mut Vec<Finding>,
) {
    let fail =
        |findings: &mut Vec<Finding>, line: Option<usize>, msg: String, key: &'static str| {
            findings.push(Finding::error(doc.path.clone(), line, key, msg));
        };
    // Each path in `resource` and `sources[].resource` must name a file that
    // exists, or, in `resource`, a file that a document plans.
    // sokf-implements: SOKF_SCHEMA_53
    for resource in core.resource.iter().flat_map(Resource::entries) {
        if let Some(p) = RepoPath::parse(resource)
            && !ctx.model.exists(&p)
            && !ctx.model.is_planned(&p)
        {
            fail(
                findings,
                core.line_of("resource"),
                format!("`resource` refers to a file that doesn't exist: `{resource}`"),
                "SOKF_FORMAT_30",
            );
        }
    }
    for source in &core.sources {
        if let Some(p) = RepoPath::parse(&source.resource) {
            if !ctx.model.exists(&p) {
                fail(
                    findings,
                    Some(source.line),
                    format!(
                        "`sources[].resource` refers to a file that doesn't exist: {}",
                        source.resource
                    ),
                    "SOKF_FORMAT_37",
                );
            }
        } else if !is_url(&source.resource) {
            fail(
                findings,
                Some(source.line),
                format!(
                    "`sources[].resource` must be a `/` path or a URL: {}",
                    source.resource
                ),
                "SOKF_FORMAT_37",
            );
        }
    }
}

/// `unresolved_entry` returns the message and the criterion of a `links`
/// entry of the store `k` whose `to` resolves to nothing.
fn unresolved_entry(ctx: &Ctx<'_>, k: usize, to: &str) -> (String, &'static str) {
    // When the entry refers to a store that is not a knowledge root, the
    // message mentions that store, as it does for a label.
    match crate::model::split_store(to) {
        (Some(store), _) if !to.starts_with('/') && ctx.model.store(k, store).is_none() => (
            format!(
                "`links` entry `to: {to}` refers to the store `{store}`, which is not a knowledge root of this repository"
            ),
            "SOKF_FORMAT_64",
        ),
        _ => (
            format!("`links` entry `to: {to}` resolves to nothing"),
            "SOKF_FORMAT_53",
        ),
    }
}

/// `mirrored` returns whether a body link of a document of the store `k`
/// refers to `target`, and so mirrors a `links` entry that resolves to it. A
/// sidecar and its asset are one target, so a link to either one mirrors an
/// entry that names either one. A relative link mirrors only a file or a
/// sidecar, as both spellings of an entry to an asset must give one answer.
// sokf-implements: FORMAT-2_AC-9
fn mirrored(doc: DocView<'_>, ctx: &Ctx<'_>, k: usize, target: &Target) -> bool {
    let (target_path, twin) = match target {
        Target::Document { path, .. } => {
            (path, ctx.model.asset_of(path).map(|(_, a)| a.path.clone()))
        }
        Target::File(path) => (
            path,
            ctx.model
                .asset_at(path)
                .filter(|(_, a)| a.has_sidecar)
                .map(|(_, a)| a.sidecar_path()),
        ),
    };
    let names = |p: &RepoPath| p == target_path || twin.as_ref() == Some(p);
    let relative_mirrors = matches!(target, Target::File(_)) || twin.is_some();
    doc.body.links.iter().any(|l| match &l.target {
        // A bare key does not identify a document, so it cannot mirror a `links` entry.
        LinkTarget::Host(rest) => {
            let label = Label::parse(rest);
            label.id.is_some()
                && keys::resolve(ctx.model, ctx.keys, k, label).is_ok_and(|r| names(&r.path))
        }
        LinkTarget::Repo { path, .. } => names(path),
        LinkTarget::Relative { target: rel, .. } => {
            relative_mirrors && doc.path.resolve_relative(rel).is_some_and(|p| names(&p))
        }
        _ => false,
    })
}

/// `fail_at` reports the error `msg`, with the key `key`, at the line `line`
/// of the document at `path`.
fn fail_at(
    findings: &mut Vec<Finding>,
    path: &RepoPath,
    line: usize,
    msg: String,
    key: &'static str,
) {
    findings.push(Finding::error(path.clone(), Some(line), key, msg));
}

/// `check_link` checks one body link or image of a document: a `sokf:`
/// label, a reference, a path, or an anchor.
fn check_link(
    link: &Link,
    doc: DocView<'_>,
    ctx: &Ctx<'_>,
    findings: &mut Vec<Finding>,
    citations: &mut Citations,
    citer: Option<&Citer>,
) {
    let path = doc.path;
    let what = if link.is_image { "image" } else { "link" };
    match &link.target {
        LinkTarget::Host(_) => check_label(link, doc, ctx, findings, citations, citer),
        LinkTarget::Reference(label) => {
            fail_at(
                findings,
                path,
                link.line,
                format!("reference-style link `[{label}]` matches no definition"),
                "SOKF_FORMAT_74",
            );
        }
        LinkTarget::Repo {
            path: target, dir, ..
        } => {
            // A path that ends with `/` names only a directory, as it does
            // under POSIX (SOKF_FORMAT_157, SOKF_FORMAT_158).
            // sokf-implements: SOKF_FORMAT_157
            // sokf-implements: SOKF_FORMAT_158
            if *dir && !ctx.model.is_dir(target) && ctx.model.exists(target) {
                fail_at(
                    findings,
                    path,
                    link.line,
                    format!("{what} `{target}/` names a file, not a directory"),
                    "SOKF_FORMAT_76",
                );
            } else {
                check_path(target, link, doc, ctx, findings);
            }
        }
        LinkTarget::Relative { target, .. } => match doc.path.resolve_relative(target) {
            Some(resolved) => check_path(&resolved, link, doc, ctx, findings),
            None => fail_at(
                findings,
                path,
                link.line,
                format!("{what} `{target}` points outside the repository"),
                "SOKF_FORMAT_76",
            ),
        },
        // sokf-implements: SOKF_FORMAT_159
        LinkTarget::Invalid(url) => fail_at(
            findings,
            path,
            link.line,
            format!("{what} `{url}` is not a valid repository path"),
            "SOKF_FORMAT_76",
        ),
        // A fragment alone refers to an anchor of this document by its slug.
        LinkTarget::Anchor(fragment) => {
            if let Err(u) = keys::resolve_in(ctx.keys, path, doc.body, fragment) {
                let message = match u {
                    Unresolved::KeyForm(slug) => format!(
                        "`#{fragment}` uses the heading text. Use the slug `#{slug}` instead"
                    ),
                    _ => format!("`#{fragment}` matches no heading or key in this document"),
                };
                fail_at(findings, path, link.line, message, "SOKF_FORMAT_73");
            }
        }
        LinkTarget::Url(_) => {}
    }
}

/// `check_label` checks a body link or image whose target is a `sokf:`
/// label: it reports a label outside any knowledge root, a label that is
/// not in its canonical form or resolves to nothing, and an image whose
/// label names no sidecar. It records each label that resolves in
/// `citations`.
// sokf-implements: SOKF_FORMAT_61
// sokf-implements: SOKF_FORMAT_67
fn check_label(
    link: &Link,
    doc: DocView<'_>,
    ctx: &Ctx<'_>,
    findings: &mut Vec<Finding>,
    citations: &mut Citations,
    citer: Option<&Citer>,
) {
    let label = sokf_label(link).unwrap_or_default();
    let parts = Label::of(&link.target).unwrap_or_default();
    match ctx.knowledge {
        None => fail_at(
            findings,
            doc.path,
            link.line,
            format!("`[{label}]` cites a document from a file that is outside any knowledge root"),
            "SOKF_FORMAT_61",
        ),
        Some(k) => {
            let resolved = keys::resolve(ctx.model, ctx.keys, k, parts);
            // A resolved label from a typed document or an additional
            // file is a citation of its target (SOKF_SCHEMA_17,
            // SOKF_VALIDATION_57).
            // sokf-implements: EXT-9_AC-2
            if let Ok(r) = &resolved
                && let Some(citer) = citer
            {
                citations.add(
                    r.path.clone(),
                    citer.cite(&r.path, r.slug.clone(), link.line, false),
                );
            }
            // Each target has one spelling: the label with the
            // shortest store prefix that identifies it.
            if let Ok(r) = &resolved
                && let Some(canonical) =
                    ctx.model
                        .canonical_label(k, r.knowledge, parts.id, parts.fragment)
                && canonical != label
            {
                fail_at(
                    findings,
                    doc.path,
                    link.line,
                    format!("write `[{label}]` as `[{canonical}]`"),
                    "SOKF_FORMAT_65",
                );
            }
            match resolved {
                Err(u) => fail_at(
                    findings,
                    doc.path,
                    link.line,
                    u.message(&label),
                    unresolved_key(&u, parts),
                ),
                // An image embeds a file, so its label must identify a
                // sidecar, whose asset is that file.
                Ok(resolved) if link.is_image && ctx.model.asset_of(&resolved.path).is_none() => {
                    fail_at(
                        findings,
                        doc.path,
                        link.line,
                        format!(
                            "image `[{label}]` refers to the document `{}`, which is not a sidecar. An image must refer to an asset through its sidecar's id",
                            resolved.path
                        ),
                        "SOKF_FORMAT_67",
                    );
                }
                Ok(_) => {}
            }
        }
    }
}

/// `suffix_clashes` reports each key whose slug equals the suffixed slug
/// of a heading, such as a key `foo-1` beside a second heading `Foo`. The
/// engine compares a key with the plain slug of each heading (`TLMD_101`),
/// and the suffix is the host's rule, which sokf models (`SOKF_FORMAT_155`).
/// The clash is between one slug and one heading, so a key that the document
/// captures on several lines is reported once, at the capture that
/// `KeyIndex::anchor_capture` chooses.
// sokf-implements: SOKF_FORMAT_68
// sokf-implements: EXT-5_AC-5
fn suffix_clashes(doc: DocView<'_>, ctx: &Ctx<'_>, findings: &mut Vec<Finding>) {
    for (line, slug) in crate::markdown::suffixed_headings(doc.body) {
        // A heading that captures the key is the key's own heading.
        if ctx
            .keys
            .captures_of(doc.path, &slug)
            .iter()
            .any(|c| c.heading_slug.is_some() && c.line == line)
        {
            continue;
        }
        let Some(at) = ctx.keys.anchor_capture(doc.path, &slug) else {
            continue;
        };
        findings.push(Finding::error(
            doc.path.clone(),
            Some(at.line),
            "SOKF_FORMAT_68",
            format!(
                "key `{}` has the slug `{slug}` of the heading at line {line}; keys and headings share one namespace",
                at.key
            ),
        ));
    }
}

/// `unresolved_key` returns the criterion that a label breaks when it
/// resolves to nothing.
fn unresolved_key(u: &Unresolved, label: Label<'_>) -> &'static str {
    match u {
        Unresolved::NoStore(_) => "SOKF_FORMAT_64",
        Unresolved::NoDocument if label.id.is_none() && label.fragment == Some("") => {
            "SOKF_FORMAT_66"
        }
        Unresolved::NoDocument | Unresolved::DuplicateId => "SOKF_FORMAT_61",
        Unresolved::BareDocumentScope => "SOKF_FORMAT_70",
        Unresolved::KeyForm(_) => "SOKF_FORMAT_72",
        Unresolved::NoFragment | Unresolved::BareNotFound | Unresolved::BareAmbiguous => {
            "SOKF_FORMAT_71"
        }
    }
}

/// `canonical_to` returns the canonical `to` of a `links` entry that refers to
/// a document or an asset: the id of the document or of the asset's sidecar,
/// with the shortest store prefix that identifies it (`SOKF_FORMAT_65`). It
/// returns `None` when that id resolves to no document or to another one, such
/// as an id that two documents share, so that `--fix` never turns an entry
/// that resolves into one that doesn't.
pub(crate) fn canonical_to(ctx: &Ctx<'_>, citing: usize, target: &Target) -> Option<String> {
    let (canonical, document) = match target {
        Target::Document {
            id,
            knowledge,
            path,
        } => (
            ctx.model.canonical_include(citing, *knowledge, id, None)?,
            path.clone(),
        ),
        Target::File(path) => {
            let (_, asset) = ctx.model.asset_at(path)?;
            (
                super::asset_include(ctx.model, citing, path, None)?,
                asset.sidecar_path(),
            )
        }
    };
    matches!(
        resolve_to(ctx.model, citing, &canonical),
        Some(Target::Document { path, .. }) if path == document
    )
    .then_some(canonical)
}

/// `check_path` checks a path link or image. A link to a document or an asset
/// of any store must use its canonical `sokf:` label instead, which `--fix`
/// writes when it can (`SOKF_FORMAT_60`). A link whose label doesn't resolve,
/// such as one whose fragment names nothing in its target, draws the finding
/// of that label instead (`SOKF_FORMAT_71`). A link to any other file must
/// point to a file or a directory that exists, or that a document plans.
fn check_path(
    target: &RepoPath,
    link: &Link,
    doc: DocView<'_>,
    ctx: &Ctx<'_>,
    findings: &mut Vec<Finding>,
) {
    let what = if link.is_image {
        "the image"
    } else {
        "the link"
    };
    let named = ctx.knowledge.and_then(|k| {
        crate::include::path_link_label(ctx.model, ctx.keys, k, doc.path, link, &doc.body.links)
            .map(|named| (k, named))
    });
    if let Some((k, (label, fix))) = named {
        // A fragment that names nothing in the target is the mistake to
        // settle first, and `--fix` writes the label only once it resolves
        // (SOKF_FORMAT_71).
        if let Some(parts) = crate::markdown::label_parts(&label)
            && let (Err(u), _) = keys::resolve_slugged(ctx.model, ctx.keys, k, parts)
        {
            let message = match (&u, parts.fragment) {
                (Unresolved::NoFragment, Some(fragment)) => format!(
                    "{what} refers to the fragment `#{fragment}` of `{target}`, which is neither a captured key nor a heading"
                ),
                _ => format!("{what} refers to `{target}`: {}", u.message(&label)),
            };
            fail_at(
                findings,
                doc.path,
                link.line,
                message,
                unresolved_key(&u, parts),
            );
            return;
        }
        let kind = if ctx.model.asset_at(target).is_some() {
            "the asset"
        } else {
            "the document"
        };
        // The finding of a link that `--fix` declines says so, and
        // `report::fixable` reads its words (CLI-4_AC-30).
        let by_hand = match fix {
            PathFix::Writes => String::new(),
            PathFix::Title => format!("{}would drop {what}'s title", crate::report::BY_HAND),
            PathFix::Unread => format!(
                "{}can't be sure to rewrite only {what}'s destination on its line",
                crate::report::BY_HAND
            ),
            PathFix::ByHand => format!(
                "{}rewrites only an inline link whose target lies on one line",
                crate::report::BY_HAND
            ),
        };
        findings.push(Finding::error(
            doc.path.clone(),
            Some(link.line),
            "SOKF_FORMAT_60",
            format!(
                "{what} refers to {kind} `{target}` by path. Refer to it by id as `[text][{label}]`{by_hand}"
            ),
        ));
        return;
    }
    // sokf-implements: SOKF_SCHEMA_53
    if !ctx.model.exists(target) && !ctx.model.is_planned(target) {
        findings.push(Finding::error(
            doc.path.clone(),
            Some(link.line),
            "SOKF_FORMAT_76",
            format!("{what} refers to a file that doesn't exist: {target}"),
        ));
    }
}
