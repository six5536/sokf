//! This module hands the engine the examples and the guidance of each
//! compiled schema to check (EXT-1), and checks the name of each example
//! against the states in its frontmatter (`SOKF_FORMAT_258`,
//! `SOKF_FORMAT_259`). An example is no document of the store, so no check
//! of a document runs on it: the engine checks it against its schema with
//! the rules of the host that read the repository turned off.

use tramlines_md::check::{self as engine, ExampleText, GuidanceText};

use super::{Ctx, SchemaHost};
use crate::{
    Compiled, Expected, Finding, Model, RepoPath, Spanned,
    grammar::SokfSchema,
    model::{KeyIndex, Query, SchemaDocument, SchemaRef},
    source, walk, yaml,
};

/// `examine` checks the examples and the guidance of the compiled schema
/// `r` with the engine, and returns a copy of the schema that keeps them,
/// with the findings of both checks. The engine checks each example at the
/// states in its frontmatter, with every rule of the host that reads the
/// repository turned off, and reports each fault at the example's line, and
/// each combination of states that no example has on the schema. It checks
/// the headings of the guidance against the schema's sections, and reports
/// each fault at its line in the Schema document. A schema with no guidance
/// has none checked, because guidance is optional. The copy keeps the line that each
/// rule took in an example that passes, which a finding on a document of
/// the type then quotes (`SOKF_VALIDATION_10`). It returns `None` for a
/// schema that hasn't compiled.
// sokf-implements: EXT-1_AC-6
// sokf-implements: EXT-1_AC-7
// sokf-implements: EXT-1_AC-8
// sokf-implements: EXT-1_AC-9
// sokf-implements: SOKF_VALIDATION_10
pub fn examine(
    compiled: &Compiled,
    model: &Model,
    r: SchemaRef,
) -> Option<(SokfSchema, Vec<Finding>)> {
    let schema = compiled.schema(r)?;
    let document = model.schema(r);
    let (expected, keys) = (Expected::default(), KeyIndex::default());
    let ctx = Ctx {
        example: true,
        ..Ctx::new(model, compiled, &expected, &keys, Some(r.knowledge))
    };
    let host = SchemaHost::new(&ctx, schema);
    let mut findings = Vec::new();
    let mut texts = Vec::new();
    for path in &document.examples {
        match source::load(&model.tree.root, path) {
            Ok(source) => texts.push(ExampleText {
                path: path.clone(),
                text: source.text,
            }),
            Err(e) => findings.push(Finding::error(
                path.clone(),
                None,
                "SOKF_FORMAT_17",
                format!("sokf cannot read the example: {e}"),
            )),
        }
    }
    let mut copy = schema.clone();
    let path = &document.doc.path;
    findings.extend(engine::check_examples(
        &mut copy.core,
        texts,
        &host,
        path,
        &document.id(),
    ));
    if let Some((line, text)) = document.guidance_text() {
        findings.extend(engine::check_guidance(
            &mut copy.core,
            GuidanceText {
                path: path.clone(),
                line,
                text,
            },
            &host,
        ));
    }
    Some((copy, findings))
}

/// `check_names` checks the name of each example of `document` against the
/// states in the example's frontmatter. It records that it read the
/// examples of the schema, so the cache checks the schema again when an
/// example changes, appears, or goes (CACHE-1_AC-101). Each finding lies at
/// the example, and belongs to the output of the schema.
// sokf-implements: FORMAT-6_AC-4
// sokf-implements: CACHE-1_AC-101
pub fn check_names(document: &SchemaDocument, schema: &SokfSchema, model: &Model) -> Vec<Finding> {
    model.note(Query::Examples(document.doc.path.clone()));
    let Some(name) = walk::schema_name(&document.doc.path) else {
        return Vec::new();
    };
    document
        .examples
        .iter()
        .filter_map(|path| check_name(name, path, schema, model))
        .collect()
}

/// `check_name` returns an error on the example at `path` of the schema
/// named `name` when the example's name differs from the name that its
/// states give, or when its states can't be read. A schema without a
/// lifecycle names its one example after itself, so the check reads the
/// example's file only for a schema with a lifecycle. `examine` reports an
/// example that can't be read.
// sokf-implements: SOKF_FORMAT_258
// sokf-implements: SOKF_FORMAT_259
fn check_name(name: &str, path: &RepoPath, schema: &SokfSchema, model: &Model) -> Option<Finding> {
    let lifecycle = &schema.core.core.lifecycle;
    if lifecycle.is_empty() {
        let expected = walk::example_name(name, &[]);
        return (path.file_name() != expected).then(|| {
            Finding::error(
                path.clone(),
                None,
                "SOKF_FORMAT_259",
                format!("the example's name spells its states, so it is `{expected}`"),
            )
        });
    }
    let error = |message: String| {
        Some(Finding::error(
            path.clone(),
            None,
            "SOKF_FORMAT_258",
            message,
        ))
    };
    let text = source::load(&model.tree.root, path).ok()?;
    let frontmatter: Option<Spanned> = match source::split(&text).frontmatter {
        Some((fm, line)) => match yaml::parse(fm, line) {
            Ok(fm) => Some(fm),
            Err(e) => {
                return error(format!(
                    "the example's name spells its states, but its frontmatter doesn't parse: {e}"
                ));
            }
        },
        None => None,
    };
    let mut states = Vec::new();
    for dimension in lifecycle {
        let Some(value) = frontmatter.as_ref().and_then(|f| f.get(&dimension.key)) else {
            return error(format!(
                "the example's name spells its states, but its frontmatter gives no `{}`",
                dimension.key
            ));
        };
        let Some(state) = value.scalar_text() else {
            return error(format!(
                "the example's name spells its states, but its `{}` holds no single state",
                dimension.key
            ));
        };
        states.push(state);
    }
    let states: Vec<&str> = states.iter().map(String::as_str).collect();
    let expected = walk::example_name(name, &states);
    if path.file_name() == expected {
        return None;
    }
    error(format!(
        "the example's name spells its states, so it is `{expected}`"
    ))
}
