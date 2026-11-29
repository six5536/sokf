//! This module holds the wire types of `sokf guide --json` (CLI-17_AC-17).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Serialize;

use crate::RepoPath;

// sokf:begin guide-report
/// `GuideReport` is the report of `sokf guide --json`: the guide of each
/// document that an argument names, in the order of the arguments
/// (CLI-17_AC-17).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(title = "sokf guide report")]
pub struct GuideReport {
    /// `documents` holds one guide for each argument, in the order of the
    /// arguments.
    pub documents: Vec<DocumentGuide>,
}

/// `DocumentGuide` is the guide of one document: the guidance of its schema,
/// and the path of the example to follow at the document's lifecycle states
/// (CLI-17_AC-43).
// sokf-implements: CLI-17_AC-43
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DocumentGuide {
    /// `path` is the path of the document.
    pub path: RepoPath,
    /// `id` is the `id` of the document. It is absent when the frontmatter
    /// has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub id: Option<String>,
    /// `type` is the `type` of the document.
    #[serde(rename = "type")]
    pub type_name: String,
    /// `schema` is the path of the schema that governs the document. It is
    /// absent for a schema, which the grammar of the schema language
    /// governs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "RepoPath")]
    pub schema: Option<RepoPath>,
    /// `states` maps each lifecycle key, in the order of the lifecycle, to
    /// the state at which the guide shows the document: the document's own
    /// state, or the state that `--state` gives.
    #[schemars(with = "BTreeMap<String, String>")]
    pub states: serde_json::Map<String, serde_json::Value>,
    /// `guidance` is the schema's guidance: the Markdown that follows the
    /// fence of the Schema document, without the definition block at its
    /// end. For a schema, it is sokf's own text on writing a schema
    /// (CLI-17_AC-45). It is absent when the schema has no guidance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub guidance: Option<String>,
    /// `example` is the path of the schema's example for the states: the
    /// file beside the schema that is named after it and the states. It is
    /// absent when the schema has no such example, and for a schema
    /// (CLI-17_AC-44).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "RepoPath")]
    pub example: Option<RepoPath>,
    /// `missing_example` is the path that the example for the states would
    /// have, when the schema has no example there. The JSON report leaves
    /// this field out.
    #[serde(skip)]
    #[schemars(skip)]
    pub missing_example: Option<RepoPath>,
}
// sokf:end guide-report
