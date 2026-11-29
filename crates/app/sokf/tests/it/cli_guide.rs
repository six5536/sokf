//! These tests run `sokf guide` from end to end on the fixture `guide`, and
//! check the guide's text against a snapshot, its JSON, each form of an
//! argument, `--state`, a missing example, and the exit code of every
//! refusal.

use common::Fixture;

use crate::{common, json_schemas::valid};

/// `guide` runs `sokf guide` with `args` on `f`, and returns its stdout,
/// after it checks that the command succeeded and wrote nothing to stderr.
fn guide(f: &Fixture, args: &[&str]) -> String {
    let args: Vec<&str> = ["guide"].iter().chain(args).copied().collect();
    let (stdout, stderr, code) = f.run(&args);
    assert_eq!((code, stderr.as_str()), (0, ""), "{args:?}: {stdout}");
    stdout
}

// The guide of each document names it, gives the guidance of its schema
// whole, without the definition block of its links, and names the example
// of its states, and holds no limit, no label, and no rule of sokf's own.
// The cache changes nothing that the guide prints.
// sokf-tests: CLI-17_AC-5
// sokf-tests: CLI-17_AC-22
// sokf-tests: CLI-17_AC-42
// sokf-tests: CLI-17_AC-46
#[test]
fn guide_prints_the_guidance_and_the_example_of_each_document() {
    let f = Fixture::new("guide");
    let text = guide(&f, &["task-001-descale", "note-kettle"]);
    insta::assert_snapshot!("guide_of_an_open_task_and_a_note", text);
    assert!(
        text.contains("\n\nWrite the document like the example in /knowledge/schemas/task.open.example.md\n\n/knowledge/notes/note-kettle.md (Note)\n")
            && text.ends_with("\n\nWrite the document like the example in /knowledge/schemas/note.example.md\n"),
        "{text}"
    );
    for absent in [
        "sokf:links",
        "[sokf:task-001-descale]: ",
        "At most",
        "Labels:",
        "Example:",
        "The text that the index shows",
    ] {
        assert!(!text.contains(absent), "{absent:?} in {text}");
    }
    assert_eq!(
        guide(&f, &["--no-cache", "task-001-descale", "note-kettle"]),
        text
    );
}

// `--state` replaces one dimension of the document's own states, so the
// open task names the example of a done task. A done task names it at its
// own state.
// sokf-tests: CLI-17_AC-11
// sokf-tests: CLI-17_AC-42
#[test]
fn state_replaces_one_dimension_of_the_documents_own() {
    let f = Fixture::new("guide");
    let text = guide(&f, &["task-001-descale", "--state", "state=done"]);
    assert!(
        text.starts_with("/knowledge/tasks/open/task-001-descale.md (Task, state=done)\n"),
        "{text}"
    );
    assert!(
        text.ends_with(
            "\n\nWrite the document like the example in /knowledge/schemas/task.done.example.md\n"
        ),
        "{text}"
    );
    let done = guide(&f, &["task-002-buy-a-kettle"]);
    assert!(
        done.ends_with(
            "\n\nWrite the document like the example in /knowledge/schemas/task.done.example.md\n"
        ),
        "{done}"
    );
}

// An id in each form that a reference takes, a key that the document
// captures, and a path from the current directory or from the repository
// root each name the same document.
// sokf-tests: CLI-17_AC-1
#[test]
fn every_form_of_an_id_and_a_path_names_the_document() {
    let f = Fixture::new("guide");
    let text = guide(&f, &["note-kettle"]);
    for arg in [
        "sokf:note-kettle",
        "guide-fixture:note-kettle",
        "test/guide-fixture:note-kettle",
        "note-kettle#details",
        "#lid",
        "/knowledge/notes/note-kettle.md",
    ] {
        assert_eq!(guide(&f, &[arg]), text, "{arg}");
    }
    let (stdout, stderr, code) = f.run_here(&["guide", "knowledge/notes/note-kettle.md"]);
    assert_eq!(
        (stdout.as_str(), stderr.as_str(), code),
        (text.as_str(), "", 0)
    );
}

// The guide of a schema gives sokf's own text on writing a schema, which
// sends the writer to the grammar and to the store's other schemas, and
// names no example.
// sokf-tests: CLI-17_AC-45
#[test]
fn a_schema_takes_sokfs_text_on_writing_a_schema() {
    let f = Fixture::new("guide");
    let text = guide(&f, &["schema-note"]);
    assert!(
        text.starts_with("/knowledge/schemas/note.schema.md (Schema)\n\nA Schema document holds its schema in one YAML fence")
            && text.contains("`sokf info grammar` lists every key")
            && !text.contains("example in /"),
        "{text}"
    );
    let (stdout, _, code) = f.run(&[
        "guide",
        "--json",
        "--query",
        "documents[0].[schema, example]",
        "schema-note",
    ]);
    assert_eq!((stdout.as_str(), code), ("[null,null]\n", 0));
}

// The JSON passes its schema and gives each guide the schema's path, the
// states, the guidance as one string without its definition block, and the
// example's path, and `--query` selects from it.
// sokf-tests: CLI-17_AC-17
// sokf-tests: CLI-17_AC-18
// sokf-tests: CLI-17_AC-43
#[test]
fn the_json_matches_its_schema_and_the_query_selects_from_it() {
    let f = Fixture::new("guide");
    let stdout = guide(&f, &["--json", "task-001-descale", "note-kettle"]);
    let value = valid("guide-report.schema.json", &stdout);
    let task = &value["documents"][0];
    assert_eq!(task["path"], "/knowledge/tasks/open/task-001-descale.md");
    assert_eq!(task["id"], "task-001-descale");
    assert_eq!(task["type"], "Task");
    assert_eq!(task["schema"], "/knowledge/schemas/task.schema.md");
    assert_eq!(task["states"], serde_json::json!({ "state": "open" }));
    assert_eq!(task["example"], "/knowledge/schemas/task.open.example.md");
    let guidance = task["guidance"].as_str().unwrap();
    assert!(
        guidance.starts_with("A task records one piece of work for one person.")
            && guidance.ends_with("each piece as a task of its own."),
        "{guidance}"
    );
    assert_eq!(value["documents"][1]["states"], serde_json::json!({}));
    let (stdout, stderr, code) = f.run(&[
        "guide",
        "task-001-descale",
        "--json",
        "--query",
        "documents[0].example",
    ]);
    assert_eq!(
        (stdout.as_str(), stderr.as_str(), code),
        ("\"/knowledge/schemas/task.open.example.md\"\n", "", 0)
    );
    let (stdout, _, code) = f.run(&["guide", "note-kettle", "--json", "--query", "nothing"]);
    assert_eq!((stdout.as_str(), code), ("null\n", 0));
}

// Where the schema has no example for the guide's states, the text warns of
// the file that the example would be, and the JSON leaves `example` out. A
// schema with no guidance gives none.
// sokf-tests: CLI-17_AC-44
#[test]
fn a_missing_example_is_a_warning_in_the_text_and_absent_from_the_json() {
    let f = Fixture::new("guide");
    std::fs::remove_file(f.path("knowledge/schemas/task.done.example.md")).unwrap();
    let text = guide(&f, &["task-002-buy-a-kettle"]);
    assert!(
        text.ends_with("\n\nWarning: the schema has no example for these states, which would be /knowledge/schemas/task.done.example.md\n")
            && !text.contains("example in /"),
        "{text}"
    );
    let stdout = guide(&f, &["task-002-buy-a-kettle", "--json"]);
    let value = valid("guide-report.schema.json", &stdout);
    assert_eq!(value["documents"][0].get("example"), None, "{stdout}");
    let schema = std::fs::read_to_string(f.path("knowledge/schemas/note.schema.md")).unwrap();
    let fence = schema.rfind("````\n").unwrap() + "````\n".len();
    f.write("knowledge/schemas/note.schema.md", &schema[..fence]);
    assert_eq!(
        guide(&f, &["note-kettle"]),
        "/knowledge/notes/note-kettle.md (Note)\n\nWrite the document like the example in /knowledge/schemas/note.example.md\n"
    );
    let stdout = guide(&f, &["note-kettle", "--json"]);
    let value = valid("guide-report.schema.json", &stdout);
    assert_eq!(value["documents"][0].get("guidance"), None, "{stdout}");
}

/// `refused` runs `sokf guide` with each argument list of `cases` on `f`, and
/// checks that it exits with code 2, prints nothing to stdout, and says the
/// text of its case on stderr.
fn refused(f: &Fixture, cases: &[(&[&str], &str)]) {
    for (args, needle) in cases {
        let args: Vec<&str> = ["guide"].iter().chain(*args).copied().collect();
        let (stdout, stderr, code) = f.run(&args);
        assert_eq!((stdout.as_str(), code), ("", 2), "{args:?}: {stderr}");
        assert!(stderr.contains(needle), "{args:?}: {stderr}");
    }
}

// Each argument that names no document, such as an example, or a document
// without a schema that passes the grammar, is refused with code 2, and the
// error names the argument or the document.
// sokf-tests: CLI-17_AC-2
// sokf-tests: CLI-17_AC-3
// sokf-tests: CLI-17_AC-4
// sokf-tests: CLI-17_AC-23
#[test]
fn every_argument_that_names_no_guide_exits_2_and_prints_nothing() {
    let f = Fixture::new("guide");
    f.write(
        "knowledge/orphan.md",
        "---\ntype: Orphan\nid: orphan\ntitle: Orphan\n---\n\n# Orphan\n",
    );
    f.write(
        "knowledge/untyped.md",
        "---\nid: untyped\ntitle: Untyped\n---\n\n# Untyped\n",
    );
    f.write(
        "knowledge/tasks/open/task-009-twin.md",
        "---\ntype: Task\nid: note-kettle\ntitle: Twin\nstate: open\n---\n\n# Twin\n",
    );
    f.write("README.md", "# A file outside every store\n");
    f.write(
        "knowledge/schemas/bare.schema.md",
        "---\ntype: Schema\nid: schema-bare\ntitle: Bare Schema\ndescription: A schema that breaks the grammar.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Bare\nsections:\n  - heading: Body\n    level: 2\n    blocks:\n      - kind: prose\n        max: 1\n````\n",
    );
    f.write(
        "knowledge/bare.md",
        "---\ntype: Bare\nid: bare\ntitle: Bare\n---\n\n## Body\n\nText.\n",
    );
    refused(
        &f,
        &[
            (&["nothing"], "`nothing` is neither an id nor a path"),
            (&["#nothing"], "`#nothing` is neither an id nor a path"),
            (
                &["note-kettle"],
                "`note-kettle` identifies more than one document",
            ),
            (
                &["/knowledge/tasks"],
                "`/knowledge/tasks` names /knowledge/tasks, which is no document",
            ),
            (
                &["/README.md"],
                "`/README.md` names /README.md, which is no document",
            ),
            (&["/knowledge/manifest.sokf.yaml"], "which is no document"),
            (
                &["/knowledge/schemas/note.example.md"],
                "`/knowledge/schemas/note.example.md` names /knowledge/schemas/note.example.md, which is no document",
            ),
            (&["note-oven"], "`note-oven` is neither an id nor a path"),
            (
                &["orphan"],
                "/knowledge/orphan.md: `Orphan` has no schema in /knowledge",
            ),
            (&["untyped"], "/knowledge/untyped.md has no `type`"),
            (
                &["bare"],
                "/knowledge/bare.md: the schema of `Bare` does not pass the grammar",
            ),
            (&["task-001-descale", "nothing"], "`nothing`"),
            (&[], "<ID|PATH>"),
        ],
    );
    // A word that is both an id and a path is refused, with both readings.
    f.write("task-001-descale", "");
    let (stdout, stderr, code) = f.run_here(&["guide", "task-001-descale"]);
    assert_eq!((stdout.as_str(), code), ("", 2), "{stderr}");
    assert!(
        stderr.contains("`task-001-descale` is both an id (/knowledge/tasks/open/task-001-descale.md) and a path (/task-001-descale)"),
        "{stderr}"
    );
}

// Each `--state` that the lifecycle doesn't declare, a dimension given
// twice, and a `--query` without `--json` or that doesn't parse are refused
// with code 2.
// sokf-tests: CLI-17_AC-12
// sokf-tests: CLI-17_AC-13
// sokf-tests: CLI-17_AC-24
// sokf-tests: CLI-17_AC-19
// sokf-tests: CLI-17_AC-20
// sokf-tests: CLI-17_AC-23
#[test]
fn every_option_that_fails_exits_2_and_prints_nothing() {
    let f = Fixture::new("guide");
    refused(
        &f,
        &[
            (
                &["task-001-descale", "--state", "kind=bug"],
                "/knowledge/tasks/open/task-001-descale.md: `--state kind=bug`: the lifecycle declares no `kind`",
            ),
            (
                &["task-001-descale", "--state", "state=closed"],
                "`closed` is not a state of `state`",
            ),
            (
                &[
                    "task-001-descale",
                    "--state",
                    "state=open",
                    "--state",
                    "state=done",
                ],
                "`--state state` is given twice",
            ),
            (
                &["note-kettle", "task-001-descale", "--state", "state=done"],
                "/knowledge/notes/note-kettle.md: `--state state=done`: the lifecycle declares no `state`",
            ),
            (&["task-001-descale", "--query", "documents"], "--json"),
            (
                &["task-001-descale", "--json", "--query", "documents["],
                "query",
            ),
            (&["task-001-descale", "--state", "state"], "KEY=STATE"),
        ],
    );
    // A document's own state that the lifecycle doesn't declare, or a state
    // that the frontmatter doesn't set, is refused unless `--state` gives it.
    f.write(
        "knowledge/tasks/open/task-001-descale.md",
        "---\ntype: Task\nid: task-001-descale\ntitle: Descale the kettle\nstate: opn\n---\n\n# Descale the kettle\n\nText.\n",
    );
    f.write(
        "knowledge/tasks/open/task-003-stateless.md",
        "---\ntype: Task\nid: task-003-stateless\ntitle: Stateless\n---\n\n# Stateless\n\nText.\n",
    );
    refused(
        &f,
        &[
            (
                &["task-001-descale"],
                "/knowledge/tasks/open/task-001-descale.md: `state: opn` is not a state of `state`. The states are open, done, so give `--state state=STATE`",
            ),
            (
                &["task-003-stateless"],
                "/knowledge/tasks/open/task-003-stateless.md: the frontmatter sets no `state`, so give `--state state=STATE`",
            ),
        ],
    );
    let text = guide(&f, &["task-001-descale", "--state", "state=open"]);
    assert!(
        text.ends_with("example in /knowledge/schemas/task.open.example.md\n"),
        "{text}"
    );
}
