//! This module holds sokf's own words in a skeleton and in a check, in the
//! language of the schema (`SOKF_SCHEMA_101`): the words of each
//! attribution label.

use crate::{
    Model,
    config::Texts,
    grammar::{Compiled, SokfSchema},
    model::Manifest,
};

/// `Words` gives sokf's texts in one language: the language of the schema
/// of a skeleton.
#[derive(Debug, Clone)]
pub struct Words<'a> {
    texts: &'a Texts,
    language: String,
}

impl<'a> Words<'a> {
    /// `new` returns the words of `texts` in `language`.
    pub fn new(texts: &'a Texts, language: impl Into<String>) -> Self {
        Words {
            texts,
            language: language.into(),
        }
    }

    /// `label` returns the words of the label `key` in the language, or
    /// `None` where the language has none, and the engine then takes the key
    /// as the label's words (`SOKF_SCHEMA_106`).
    // sokf-implements: SOKF_SCHEMA_105
    // sokf-implements: SOKF_SCHEMA_106
    pub fn label(&self, key: &str) -> Option<String> {
        self.texts.label(&self.language, key)
    }
}

/// `language` returns the language of `schema`, the schema of `type_name`
/// in the store `knowledge`: its `language`, else the `primary-language`
/// of the store that holds the schema, else `en`. The schema of a schema
/// document is the grammar's, so the language comes from `fallback`, the
/// store of the document.
// sokf-implements: SOKF_SCHEMA_101
pub fn language(
    model: &Model,
    compiled: &Compiled,
    schema: &SokfSchema,
    type_name: &str,
    knowledge: Option<usize>,
    fallback: Option<usize>,
) -> String {
    let home = knowledge
        .filter(|_| type_name != "Schema")
        .and_then(|k| compiled.for_type(model, k, type_name))
        .map(|(r, _)| r.knowledge)
        .or(fallback);
    let manifest = home.and_then(|k| model.knowledges[k].manifest.as_ref());
    language_of(schema, manifest)
}

/// `language_of` returns the language of `schema`: its `language`, else
/// the `primary-language` of `manifest`, the manifest of the store that
/// holds the schema, else `en`.
fn language_of(schema: &SokfSchema, manifest: Option<&Manifest>) -> String {
    let given = |l: &Option<String>| l.clone().filter(|l| !l.is_empty());
    given(&schema.core.core.language)
        .or_else(|| manifest.and_then(|m| given(&m.primary_language)))
        .unwrap_or_else(|| "en".to_string())
}
