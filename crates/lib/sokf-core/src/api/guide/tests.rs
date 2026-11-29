//! The unit tests of the guide.

use super::*;
use crate::{
    Source,
    grammar::{RegexCache, compile, embedded_formats, load_grammar},
};

/// `schema_document` parses `text` as the Schema document at `path`, with
/// `examples` paired with it, as the build pairs them from the walk.
fn schema_document(path: &str, text: &str, examples: &[&str]) -> SchemaDocument {
    let source = Source::from_text(RepoPath::parse(path).unwrap(), text);
    let parsed = parse_source(&source, ParseMode::Document);
    let mut document = SchemaDocument::new(Document::new(source, parsed));
    document.examples = examples
        .iter()
        .map(|p| RepoPath::parse(p).unwrap())
        .collect();
    document
}

/// `compiled` compiles the schema in the fence of `document`.
fn compiled(document: &SchemaDocument) -> SokfSchema {
    let grammar = load_grammar().unwrap();
    let regexes = RegexCache::new();
    let registry = embedded_formats(&grammar, &regexes).unwrap();
    compile(
        document.schema_yaml.as_ref().unwrap(),
        &grammar,
        &registry,
        &regexes,
        &document.doc.path,
        "schema-task",
    )
    .unwrap()
    .0
}

/// `states` returns the states of `pairs`, each a key and its state.
fn states(pairs: &[(&str, &str)]) -> States {
    States(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), vec![(*v).to_string()]))
            .collect(),
    )
}

// The guidance is the Markdown after the fence, whole, without the blank
// lines around it and without the definition block of its links. A schema
// with nothing after its fence, or only the definition block, has none.
// sokf-tests: CLI-17_AC-42
#[test]
fn the_guidance_leaves_out_its_definition_block() {
    let text = "---\ntype: Schema\nid: schema-note\ntitle: Note Schema\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Note\n````\n\n# Writing a note\n\nA note records one [decision][sokf:decision].\n\n## Details\n\nEach detail names one quirk.\n\n<!-- sokf:links -->\n\n[sokf:decision]: /k/decision.md\n";
    let document = schema_document("/k/schemas/note.schema.md", text, &[]);
    assert_eq!(
        guidance_of(&document).as_deref(),
        Some(
            "# Writing a note\n\nA note records one [decision][sokf:decision].\n\n## Details\n\nEach detail names one quirk."
        )
    );
    let bare = "---\ntype: Schema\nid: schema-note\ntitle: Note Schema\n---\n\n````yaml\nline-limit: 0\n````\n";
    let document = schema_document("/k/schemas/note.schema.md", bare, &[]);
    assert_eq!(guidance_of(&document), None);
    let links = format!("{bare}\n<!-- sokf:links -->\n\n[sokf:a]: /k/a.md\n");
    let document = schema_document("/k/schemas/note.schema.md", &links, &[]);
    assert_eq!(guidance_of(&document), None);
}

// The example of a schema at some states is the file beside it named after
// it and the states, in the order of the lifecycle's keys. The schema has it
// where the walk paired it with the schema, and otherwise the guide names the
// file that it lacks. A schema without a lifecycle has one example.
// sokf-tests: CLI-17_AC-44
// sokf-tests: CLI-6_AC-136
#[test]
fn the_example_is_the_file_that_the_states_name() {
    let text = "---\ntype: Schema\nid: schema-task\ntitle: Task Schema\n---\n\n````yaml\nline-limit: 0\nlifecycle:\n  - { key: state, states: [open, done] }\n  - { key: kind, states: [bug, chore] }\nfrontmatter:\n  type:\n    const: Task\nsections:\n  - { heading: Body, level: 2, blocks: [] }\n````\n";
    let open = "/k/schemas/task.open-chore.example.md";
    let document = schema_document("/k/schemas/task.schema.md", text, &[open]);
    let schema = compiled(&document);
    let path = |p: &str| Some(RepoPath::parse(p).unwrap());
    assert_eq!(
        example_of(
            &document,
            &schema,
            &states(&[("kind", "chore"), ("state", "open")])
        ),
        (path(open), None)
    );
    assert_eq!(
        example_of(
            &document,
            &schema,
            &states(&[("state", "done"), ("kind", "bug")])
        ),
        (None, path("/k/schemas/task.done-bug.example.md"))
    );
    assert_eq!(
        example_of(&document, &schema, &states(&[("state", "done")])),
        (None, None)
    );
    let plain = "---\ntype: Schema\nid: schema-note\ntitle: Note Schema\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Note\nsections:\n  - { heading: Body, level: 2, blocks: [] }\n````\n";
    let document = schema_document("/k/schemas/note.schema.md", plain, &[]);
    let schema = compiled(&document);
    assert_eq!(
        example_of(&document, &schema, &States::default()),
        (None, path("/k/schemas/note.example.md"))
    );
}
