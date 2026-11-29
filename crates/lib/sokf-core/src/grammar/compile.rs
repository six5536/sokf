//! `compile_all` checks the schema of every Schema document against the
//! grammar and turns it into the form that the checks use, and has the
//! engine check the examples and the guidance of each schema that compiles.
//! It does this once per run.
//!
//! Check, Fix, and Scaffold share the compiled schemas.

use super::{FormatRegistry, Grammar, RegexCache, SokfSchema, compile, embedded_formats};
use crate::{
    Finding, Model, RepoPath,
    config::{RepoFormats, Texts},
    model::SchemaRef,
};

/// `Compiled` holds the grammar and the compiled schemas of one run.
#[derive(Debug)]
pub struct Compiled {
    /// `grammar` holds the grammar that each schema is checked against.
    pub grammar: Grammar,
    /// `registry` holds the formats that schemas can use: the embedded
    /// formats, then the layer `formats.d`, then the repository's formats, each
    /// layer replacing a format of the same name in the layers under it.
    pub registry: FormatRegistry,
    /// `regexes` holds each regular expression that the schemas use, so that
    /// each one is compiled only once.
    pub regexes: RegexCache,
    /// `schema_document` is the schema that Schema documents follow, compiled
    /// from the grammar's `schema-document` section.
    pub schema_document: SokfSchema,
    /// `schemas` holds the schema of each Schema document, which keeps its
    /// examples and its guidance as the engine checked them. An entry is
    /// `None` when the schema doesn't conform to the grammar, or when the run
    /// hasn't read the document.
    pub schemas: Vec<(SchemaRef, Option<SokfSchema>)>,
    /// `texts` holds sokf's own texts, from which each host takes the words
    /// of a label in the language of a schema, so that a check and a
    /// skeleton give a label the same words (`SOKF_SCHEMA_107`).
    pub texts: Texts,
    /// `problems` holds the findings that compiling the schemas produced.
    pub problems: Vec<Finding>,
    /// `examined` holds, for each schema that compiled, the findings of the
    /// engine's check of its examples and its guidance, which lie at the
    /// examples and at the Schema document.
    examined: std::collections::HashMap<SchemaRef, Vec<Finding>>,
    /// `done` holds every schema compiled so far, including those that failed.
    done: std::collections::HashSet<SchemaRef>,
    /// `rebased` holds, for each store and each schema that the store
    /// inherits and that declares a `root` or `asset-files` globs, a copy
    /// of the compiled schema whose paths lie under the inheriting store
    /// (`SOKF_SCHEMA_98`).
    rebased: std::collections::HashMap<(usize, SchemaRef), SokfSchema>,
}

impl Compiled {
    /// `compile_more` compiles every schema that the model has read since the
    /// last call. Those are the schemas that a check looked up for a
    /// document's type (CACHE-1_AC-25). The engine then checks the examples
    /// and the guidance of each of them that compiled, before any document
    /// of its type is checked, so that a finding on a document quotes the
    /// examples (`SOKF_VALIDATION_10`).
    pub fn compile_more(&mut self, model: &Model) {
        let mut fresh = Vec::new();
        for (k, knowledge) in model.knowledges.iter().enumerate() {
            for (i, schema) in knowledge.schemas.iter().enumerate() {
                let r = SchemaRef {
                    knowledge: k,
                    index: i,
                };
                if !schema.loaded || self.done.contains(&r) {
                    continue;
                }
                let compiled = compile_one(
                    schema,
                    &knowledge.root,
                    &self.grammar,
                    &self.registry,
                    &self.regexes,
                    &mut self.problems,
                );
                if compiled.is_some() {
                    fresh.push(r);
                }
                match self.schemas.iter_mut().find(|(s, _)| *s == r) {
                    Some(slot) => slot.1 = compiled,
                    None => self.schemas.push((r, compiled)),
                }
                self.done.insert(r);
            }
        }
        self.examine(model, &fresh);
        self.rebase_inherited(model);
    }

    /// `examine` has the engine check the examples and the guidance of each
    /// schema of `fresh`, and keeps the schema that the check leaves, with
    /// the check's findings. The host of the check reads the other compiled
    /// schemas, such as for the language of a schema's labels, so every
    /// schema of the call is compiled before the first check.
    fn examine(&mut self, model: &Model, fresh: &[SchemaRef]) {
        let checked: Vec<(SchemaRef, SokfSchema, Vec<Finding>)> = fresh
            .iter()
            .filter_map(|&r| {
                crate::check::examine(self, model, r).map(|(schema, found)| (r, schema, found))
            })
            .collect();
        for (r, schema, found) in checked {
            if let Some(slot) = self.schemas.iter_mut().find(|(s, _)| *s == r) {
                slot.1 = Some(schema);
            }
            self.examined.insert(r, found);
        }
    }

    /// `examined` returns the findings of the engine's check of the examples
    /// and the guidance of the schema `r`, which are none for a schema that
    /// hasn't compiled.
    pub fn examined(&self, r: SchemaRef) -> &[Finding] {
        self.examined.get(&r).map_or(&[], Vec::as_slice)
    }

    /// `rebase_inherited` adds a rebased copy of each compiled schema that a
    /// store inherits, where the schema declares a `root` or `asset-files`
    /// globs and the run holds no copy for that store yet.
    // sokf-implements: SOKF_SCHEMA_98
    // sokf-implements: FORMAT-5_AC-6
    fn rebase_inherited(&mut self, model: &Model) {
        for k in 0..model.knowledges.len() {
            for r in model.inherited(k) {
                if self.rebased.contains_key(&(k, r)) {
                    continue;
                }
                let Some(source) = self.schema(r) else {
                    continue;
                };
                if source.root.is_none() && source.asset_files.is_empty() {
                    continue;
                }
                let (from, to) = (
                    &model.knowledges[r.knowledge].root,
                    &model.knowledges[k].root,
                );
                let mut copy = source.clone();
                copy.root = copy
                    .root
                    .as_deref()
                    .map(|root| crate::model::extends::rebase(root, from, to));
                copy.asset_files = copy
                    .asset_files
                    .iter()
                    .map(|g| crate::model::extends::rebase(g, from, to))
                    .collect();
                self.rebased.insert((k, r), copy);
            }
        }
    }
    /// `schema` returns the schema of Schema document `r`, or `None` when the
    /// schema hasn't compiled.
    pub fn schema(&self, r: SchemaRef) -> Option<&SokfSchema> {
        self.schemas
            .iter()
            .find(|(s, _)| *s == r)
            .and_then(|(_, c)| c.as_ref())
    }

    /// `for_type` returns the schema that governs `type_name` in `knowledge`,
    /// its own or an inherited one, when exactly one schema declares the type
    /// and that schema compiled. An inherited schema comes as its copy for
    /// `knowledge`, where it has one. It records that the caller asked for
    /// the type's schema in each store of the chain that it read
    /// (CACHE-1_AC-25).
    // sokf-implements: SOKF_SCHEMA_96
    // sokf-implements: SOKF_SCHEMA_97
    // sokf-implements: FORMAT-5_AC-5
    pub fn for_type(
        &self,
        model: &Model,
        knowledge: usize,
        type_name: &str,
    ) -> Option<(SchemaRef, &SokfSchema)> {
        match model.claimants(knowledge, type_name).as_slice() {
            [r] => self.for_ref(knowledge, *r).map(|s| (*r, s)),
            _ => None,
        }
    }

    /// `for_ref` returns the compiled schema `r` as it governs the documents
    /// of `knowledge`: its copy for `knowledge` when `knowledge` inherits it
    /// and its paths move, and the schema itself otherwise.
    pub fn for_ref(&self, knowledge: usize, r: SchemaRef) -> Option<&SokfSchema> {
        self.rebased.get(&(knowledge, r)).or_else(|| self.schema(r))
    }

    /// `for_doc` returns the schema that governs the type of `doc` in
    /// `knowledge`, as `for_type` does, or `None` for a document without a
    /// type.
    pub fn for_doc(
        &self,
        model: &Model,
        knowledge: usize,
        doc: &crate::Document,
    ) -> Option<(SchemaRef, &SokfSchema)> {
        doc.type_name()
            .and_then(|t| self.for_type(model, knowledge, t))
    }

    /// `broken_for_doc` returns whether exactly one schema declares the type
    /// of `doc` in `knowledge` and that schema hasn't compiled. The check
    /// reports such a document under `SOKF_VALIDATION_41`.
    pub fn broken_for_doc(&self, model: &Model, knowledge: usize, doc: &crate::Document) -> bool {
        doc.type_name()
            .is_some_and(|t| match model.claimants(knowledge, t).as_slice() {
                [r] => self.for_ref(knowledge, *r).is_none(),
                _ => false,
            })
    }
}

/// `compile_all` compiles the grammar's `schema-document` schema and every
/// schema that the model has read, with `texts`, sokf's own texts, for the
/// hosts that read them.
// sokf-implements: SOKF_SCHEMA_15
// sokf-implements: SOKF_SCHEMA_43
// sokf-implements: SOKF_SCHEMA_107
pub fn compile_all(
    model: &Model,
    grammar: Grammar,
    formats: &RepoFormats,
    texts: Texts,
) -> Compiled {
    let regexes = RegexCache::new();
    let mut problems = Vec::new();
    let embedded = embedded_formats(&grammar, &regexes).unwrap_or_default();
    let registry = formats.effective(&embedded);
    // The schema extension is embedded, and a test checks that it has a
    // `schema-document` section.
    let written = grammar
        .section("schema-document")
        .expect("SOKF's schema extension has a `schema-document` section");
    let (schema_document, findings) = compile(
        written,
        &grammar,
        &registry,
        &regexes,
        &RepoPath::root(),
        "grammar",
    )
    .unwrap_or_else(|findings| {
        (
            SokfSchema::of_schema_document(super::Schema::demand_nothing()),
            findings,
        )
    });
    problems.extend(findings);

    let mut compiled = Compiled {
        grammar,
        registry,
        regexes,
        schema_document,
        schemas: Vec::new(),
        texts,
        problems,
        examined: std::collections::HashMap::new(),
        done: std::collections::HashSet::new(),
        rebased: std::collections::HashMap::new(),
    };
    // Every schema gets an entry, so that each reference to a schema resolves.
    // `compile_more` compiles the schemas that the run has read, and the rest
    // wait for a later call.
    for (k, knowledge) in model.knowledges.iter().enumerate() {
        for i in 0..knowledge.schemas.len() {
            compiled.schemas.push((
                SchemaRef {
                    knowledge: k,
                    index: i,
                },
                None,
            ));
        }
    }
    compiled.compile_more(model);
    compiled
}

/// `compile_one` compiles one Schema document and pushes its problems onto
/// `problems`.
fn compile_one(
    schema: &crate::model::SchemaDocument,
    knowledge_root: &RepoPath,
    grammar: &Grammar,
    registry: &FormatRegistry,
    regexes: &RegexCache,
    problems: &mut Vec<Finding>,
) -> Option<SokfSchema> {
    if let Some(p) = &schema.schema_problem {
        problems.push(p.clone());
    }
    let yaml = schema.schema_yaml.as_ref()?;
    match compile(
        yaml,
        grammar,
        registry,
        regexes,
        &schema.doc.path,
        &schema.id(),
    ) {
        Ok((c, warnings)) => {
            // A warning leaves the schema in force, and the run reports it on
            // the Schema document (`EXT-1_AC-5`).
            problems.extend(warnings);
            if let Some(root) = &c.root {
                let inside = RepoPath::parse(root).is_some_and(|r| r.starts_with(knowledge_root));
                if !inside {
                    problems.push(Finding::error(
                        schema.doc.path.clone(),
                        yaml.key_line("root"),
                        "SOKF_SCHEMA_27",
                        format!("`root` {root} lies outside the knowledge {knowledge_root}"),
                    ));
                }
            }
            Some(c)
        }
        Err(findings) => {
            problems.extend(findings);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use super::*;
    use crate::{Config, FsLoader, RepoRoot, build, collect, grammar::Dispatch, load_grammar};

    fn temp(name: &str) -> PathBuf {
        let dir = crate::test_support::fresh_dir(&format!("compile-{name}"));
        fs::create_dir_all(dir.join("knowledge/schemas")).unwrap();
        fs::write(
            dir.join("knowledge/manifest.sokf.yaml"),
            "sokf: \"0.8\"\nname: k\nscope: test\n",
        )
        .unwrap();
        fs::write(
            dir.join("knowledge/schemas/note.schema.md"),
            "---\ntype: Schema\nid: schema-note\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Note\nsections: []\n````\n",
        )
        .unwrap();
        fs::write(
            dir.join("knowledge/schemas/bad.schema.md"),
            "---\ntype: Schema\nid: schema-bad\n---\n\n````yaml\nbogus: 1\n````\n",
        )
        .unwrap();
        fs::write(
            dir.join("knowledge/schemas/outside.schema.md"),
            "---\ntype: Schema\nid: schema-outside\n---\n\n````yaml\nline-limit: 0\nroot: /elsewhere\nlifecycle:\n  - {key: s, states: [a], path: true}\nfrontmatter:\n  type:\n    const: Issue\nsections: []\n````\n",
        )
        .unwrap();
        fs::write(
            dir.join("knowledge/schemas/none.schema.md"),
            "---\ntype: Schema\nid: schema-none\n---\n\nno fence\n",
        )
        .unwrap();
        dir
    }

    #[test]
    fn compiles_every_schema_and_the_grammar_schema_document() {
        let dir = temp("compile");
        let root = RepoRoot::new(dir.clone());
        let tree = collect(&root, &Config::default()).unwrap();
        let model = build(tree, &mut FsLoader::new(&root)).unwrap();
        let compiled = compile_all(
            &model,
            load_grammar().unwrap(),
            &RepoFormats::default(),
            Texts::english(),
        );
        assert_eq!(
            compiled.schema_document.dispatch,
            Dispatch::Type("Schema".into())
        );
        assert!(compiled.schema_document.core.preamble.is_some());
        assert_eq!(compiled.schemas.len(), 4);
        // The schemas sort by path: bad, none, note, outside.
        assert!(
            compiled
                .schema(SchemaRef {
                    knowledge: 0,
                    index: 2
                })
                .is_some()
        );
        assert!(
            compiled
                .schema(SchemaRef {
                    knowledge: 0,
                    index: 0
                })
                .is_none()
        );
        assert!(
            compiled
                .schema(SchemaRef {
                    knowledge: 0,
                    index: 1
                })
                .is_none()
        );
        assert!(compiled.for_type(&model, 0, "Note").is_some());
        assert!(compiled.for_type(&model, 0, "Nope").is_none());
        assert!(compiled.for_type(&model, 1, "Note").is_none());
        let messages: Vec<&str> = compiled
            .problems
            .iter()
            .map(|f| f.message.as_str())
            .collect();
        assert!(
            messages.iter().any(|m| m.contains("unknown key `bogus`")),
            "{messages:?}"
        );
        assert!(
            messages
                .iter()
                .any(|m| m.contains("lies outside the knowledge")),
            "{messages:?}"
        );
        assert!(
            messages.iter().any(|m| m.contains("no YAML fence")),
            "{messages:?}"
        );
        assert!(compiled.registry.types_seen().get("ref").is_some());
        fs::remove_dir_all(&dir).unwrap();
    }
}
