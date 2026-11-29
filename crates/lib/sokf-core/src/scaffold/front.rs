//! This module holds `SokfScaffold`, the host that writes the frontmatter
//! of the skeleton of a new document when the derivation asks for it. The
//! host first writes `type`, `id`, and `title`, which are the core fields of
//! the SOKF format specification, and an empty `links` last where a rule
//! requires a link. It words each label in the language of the schema, from
//! sokf's texts.

use tramlines_core::frontmatter::Host as FrontmatterHost;
use tramlines_md::{
    check::{Host, LabelFacts, SkeletonFront, Subject},
    markdown::Dialect,
};

use super::Words;
use crate::{
    grammar::{Dispatch, SokfSchema, States},
    markdown::SOKF,
    model::frontmatter::CORE_KEYS,
};

/// `SokfScaffold` is the host for the derivation of the skeleton of a new
/// document of one schema: it tells the derivation the dialect, the
/// reserved keys, the frontmatter to write, and the words of each label. A
/// skeleton has no files or regions around it, so the host reports every
/// image and region as unknown.
pub struct SokfScaffold<'a> {
    schema: &'a SokfSchema,
    words: &'a Words<'a>,
}

impl<'a> SokfScaffold<'a> {
    /// `new` returns the host for the skeleton of a new document of
    /// `schema`, which words each label with `words`, sokf's texts in the
    /// language of the schema.
    pub fn new(schema: &'a SokfSchema, words: &'a Words<'a>) -> Self {
        SokfScaffold { schema, words }
    }
}

/// `slugified` returns a type name as a slug: lower case, with a hyphen
/// before each capital letter after the first. For an empty name,
/// `slugified` returns `document`.
fn slugified(type_name: &str) -> String {
    let mut out = String::new();
    for (i, ch) in type_name.chars().enumerate() {
        if ch.is_uppercase() && i > 0 {
            out.push('-');
        }
        out.extend(ch.to_lowercase());
    }
    if out.is_empty() {
        "document".into()
    } else {
        out
    }
}

impl FrontmatterHost for SokfScaffold<'_> {
    fn scalar_format(&self, _: &str, _: &str) -> Option<Result<(), String>> {
        None
    }

    fn reserved_keys(&self) -> &[&str] {
        CORE_KEYS
    }
}

impl Host for SokfScaffold<'_> {
    fn dialect(&self) -> Dialect {
        SOKF
    }

    fn image(&self, _: &str) -> Subject {
        Subject::Unknown
    }

    fn region(&self, _: &str) -> Subject {
        Subject::Unknown
    }

    /// `label_words` gives the words of the label that `facts` describe from
    /// sokf's texts in the language of the schema, or `None`, so that the
    /// engine writes the label's key.
    // sokf-implements: SOKF_SCHEMA_107
    fn label_words(&self, facts: &LabelFacts<'_>) -> Option<String> {
        self.words.label(facts.key)
    }

    /// `skeleton_label` names `agent` as the label of each unit of a skeleton
    /// that carries one, because an agent writes a new document. Every schema
    /// with labels declares it (`SOKF_SCHEMA_104`).
    // sokf-implements: SOKF_SCHEMA_108
    fn skeleton_label(&self, _labels: &[String]) -> Option<String> {
        Some("agent".to_string())
    }

    /// `skeleton_front` writes `type`, `id`, and `title` first. The type is
    /// the schema's type name. The id is the schema's id template rendered
    /// with the number 1 and, when the template has a slug, the slug
    /// `example`. If the template fails to render, the id is the type's
    /// slug. For a schema with no id template, the id is `<type>-example`.
    /// The title is the slug `example` written as words, or the whole id
    /// when the template has no slug. `sokf new` replaces both with the
    /// document's own. A skeleton holds no link: a rule that the states admit
    /// and that requires a link leaves `links` empty, as a required key is
    /// left, and the check reports the link as missing. An additional file
    /// has no frontmatter, so `skeleton_front` returns `None` for its schema.
    // sokf-implements: CLI-6_AC-128
    fn skeleton_front(&self, states: &States) -> Option<SkeletonFront> {
        let Dispatch::Type(type_name) = &self.schema.dispatch else {
            return None;
        };
        let template = self.schema.core.core.id_template();
        let id = match template {
            Some(t) => t
                .render_with(1, t.has_slug().then_some("example"), states)
                .unwrap_or_else(|_| slugified(type_name)),
            None => format!("{}-example", slugified(type_name)),
        };
        let slug = match template {
            Some(t) if t.has_slug() => "example".to_string(),
            _ => id.clone(),
        };
        let title = crate::scaffold::derived_title(&slug);
        let mut trailing = Vec::new();
        if self
            .schema
            .links
            .iter()
            .any(|r| r.min > 0 && r.common.only.admits(states))
        {
            trailing.push("links:".to_string());
        }
        Some(SkeletonFront {
            leading: vec![
                ("type".into(), Some(type_name.clone())),
                ("id".into(), Some(id)),
                ("title".into(), Some(title)),
            ],
            trailing,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::{
        RepoPath,
        config::Texts,
        grammar::{RegexCache, compile, embedded_formats, load_grammar},
        yaml,
    };

    /// `schema` compiles the schema whose YAML is `text`.
    fn schema(text: &str) -> SokfSchema {
        let grammar = load_grammar().unwrap();
        let regexes = RegexCache::new();
        let registry = embedded_formats(&grammar, &regexes).unwrap();
        let path = RepoPath::parse("/k/schemas/memo.schema.md").unwrap();
        compile(
            &yaml::parse(text, 1).unwrap(),
            &grammar,
            &registry,
            &regexes,
            &path,
            "schema-memo",
        )
        .unwrap()
        .0
    }

    /// `MEMO` is a schema whose prose holds a fixed text that requires a
    /// label, and whose `links` rule requires a link.
    const MEMO: &str = "line-limit: 0\nlabels: [human, agent]\nfrontmatter:\n  type:\n    const: Memo\nlinks:\n  - rel: part-of\nsections:\n  - heading: Memo\n    level: 1\n    blocks:\n      - kind: prose\n        label: required\n        each: { text: The kettle goes back to the shop. }\n";

    // A skeleton labels `[agent]`, in the words of the schema's language,
    // each unit that it writes whose rule requires a label, and a language
    // without words for the labels takes their keys.
    // sokf-tests: SOKF_SCHEMA_106
    // sokf-tests: SOKF_SCHEMA_107
    // sokf-tests: SOKF_SCHEMA_108
    #[test]
    fn a_skeleton_labels_its_units_agent() {
        let memo = schema(MEMO);
        let texts = Texts::english().with("de:\n  labels: { human: Mensch, agent: KI }\n");
        for (language, agent) in [("en", "agent"), ("de", "KI"), ("fr", "agent")] {
            let words = Words::new(&texts, language);
            let host = SokfScaffold::new(&memo, &words);
            let skeleton = tramlines_md::derive::skeleton(
                &memo.core,
                &States::default(),
                &host,
                &BTreeMap::new(),
            )
            .unwrap();
            assert!(
                skeleton.contains(&format!("\n[{agent}] The kettle goes back to the shop.\n")),
                "{language}: {skeleton}"
            );
        }
    }

    // A skeleton holds no link, and leaves `links` empty where a rule
    // requires one.
    // sokf-tests: CLI-6_AC-128
    #[test]
    fn a_required_link_leaves_links_empty() {
        let memo = schema(MEMO);
        let texts = Texts::english();
        let words = Words::new(&texts, "en");
        let front = SokfScaffold::new(&memo, &words)
            .skeleton_front(&States::default())
            .unwrap();
        assert_eq!(front.trailing, ["links:"]);
        let optional =
            schema(&MEMO.replace("  - rel: part-of\n", "  - rel: part-of\n    min: 0\n"));
        let front = SokfScaffold::new(&optional, &words)
            .skeleton_front(&States::default())
            .unwrap();
        assert!(front.trailing.is_empty(), "{:?}", front.trailing);
    }
}
