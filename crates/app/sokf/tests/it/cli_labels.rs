//! These tests run `sokf new` and `sokf validate` on the fixture `guide`
//! with a schema of memos that declares the attribution labels, and check
//! the words of each label in the language of the schema, the repair of a
//! label, and the refusals.

use common::Fixture;

use crate::common;

/// `MEMO` is a schema whose prose requires a label, whose list allows one,
/// with a rule `point` that requires one and a rule `note`, and whose
/// closing prose allows one. `LANGUAGE` stands for the schema's `language`
/// line, and `LABELS` for its `labels`.
const MEMO: &str = "---\ntype: Schema\nid: schema-memo\ntitle: Memo Schema\ndescription: A memo.\n---\n\n````yaml\nline-limit: 0\nLANGUAGElabels: LABELS\nfrontmatter:\n  type:\n    const: Memo\n  id:\n    template: \"memo-${:slug}\"\ntypes:\n  point-id: 'P-[1-9][0-9]*'\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: prose\n        label: required\n        max: { hard: 1, when-at-limit: 'Write a second memo.' }\n      - kind: bullet-list\n        label: optional\n        rules:\n          - template: '${id:point-id} ${}.'\n            key: id\n            rule-id: point\n            label: required\n          - pattern: '^Note '\n            rule-id: note\n      - kind: prose\n        optional: true\n        label: optional\n````\n";

/// `MEMO_EXAMPLE` is the example of `MEMO`, where `AGENT` stands for the
/// words of the label `agent`. Its note carries a label, and its closing
/// prose none.
const MEMO_EXAMPLE: &str = "---\ntype: Memo\nid: memo-example\ntitle: Example\n---\n\n# Example\n\n[AGENT] The kettle goes back to the shop.\n\n- <a id=\"p-1\"></a>P-1 [AGENT] The kettle leaks.\n- [AGENT] Note that the shop opens at nine.\n\nThe memo ends here.\n";

/// `GERMAN` gives the labels German words.
const GERMAN: &str = "de:\n  labels: { human: Mensch, agent: KI }\n";

/// `memo` returns the fixture `guide` with the memo schema, its `language`
/// line `language`, such as `"language: de\n"`, or none, and its example,
/// whose labels take the words `agent` of the label `agent`.
fn memo(language: &str, agent: &str) -> Fixture {
    let f = Fixture::new("guide");
    f.write_schema(
        "knowledge/schemas/memo.schema.md",
        &MEMO
            .replace("LANGUAGE", language)
            .replace("LABELS", "[human, agent]"),
        &[("", MEMO_EXAMPLE.replace("AGENT", agent).as_str())],
    );
    fix(&f);
    f
}

/// `fix` runs `sokf validate --fix` on `f` twice, checks that the second run
/// changes no file, and returns what the first run prints.
fn fix(f: &Fixture) -> String {
    let (first, _, _) = f.run(&["validate", "--fix"]);
    let (second, _, _) = f.run(&["validate", "--fix"]);
    assert!(
        !second.lines().any(|l| {
            ["rewrote ", "created ", "moved ", "updated "]
                .iter()
                .any(|op| l.starts_with(op))
        }),
        "the second run fixed more: {second}"
    );
    first
}

/// `doc` returns a memo whose units carry the labels `first`, for the prose,
/// and `point`, for the item `P-1`.
fn doc(first: &str, point: &str) -> String {
    format!(
        "---\ntype: Memo\nid: memo-kettle\ntitle: Kettle\n---\n\n# Kettle\n\n[{first}] The kettle goes back to the shop.\n\n- <a id=\"p-1\"></a>P-1 [{point}] The kettle leaks.\n- Note that the shop opens at nine.\n"
    )
}

/// `errors` returns the lines of `sokf validate` on `f` that report an error
/// in the memo.
fn errors(f: &Fixture) -> Vec<String> {
    let (out, _, _) = f.run(&["validate"]);
    out.lines()
        .filter(|l| l.starts_with("/knowledge/memo-kettle.md") && l.contains("error:"))
        .map(str::to_string)
        .collect()
}

// A new memo holds no unit with a label to check, although the schema
// requires labels.
// sokf-tests: CLI-6_AC-126
#[test]
fn a_new_memo_holds_no_label_to_check() {
    let f = memo("", "agent");
    let (out, err, code) = f.run(&["new", "Memo", "--slug", "kettle", "--write"]);
    assert_eq!(code, 0, "{out}{err}");
    let labels: Vec<String> = errors(&f)
        .into_iter()
        .filter(|l| {
            ["TLMD_249", "TLMD_250", "TLMD_251"]
                .iter()
                .any(|k| l.contains(k))
        })
        .collect();
    assert_eq!(labels, Vec::<String>::new());
}

// In a schema in German, the check accepts the German words of
// `/.sokf/texts.yaml` and refuses a label written as its key, and `--fix`
// rewrites that label in the German words.
// sokf-tests: SOKF_SCHEMA_101
// sokf-tests: SOKF_SCHEMA_105
// sokf-tests: SOKF_SCHEMA_107
// sokf-tests: CLI-4_AC-108
// sokf-tests: CONF-12_AC-1
// sokf-tests: CONF-12_AC-7
#[test]
fn a_label_takes_the_words_of_the_schemas_language() {
    let f = Fixture::new("guide");
    f.write(".sokf/texts.yaml", GERMAN);
    f.write_schema(
        "knowledge/schemas/memo.schema.md",
        &MEMO
            .replace("LANGUAGE", "language: de\n")
            .replace("LABELS", "[human, agent]"),
        &[("", MEMO_EXAMPLE.replace("AGENT", "KI").as_str())],
    );
    f.write("knowledge/memo-kettle.md", &doc("Mensch", "KI"));
    fix(&f);
    assert_eq!(errors(&f), Vec::<String>::new());
    f.write("knowledge/memo-kettle.md", &doc("human", "agent"));
    let found = errors(&f);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|l| l.contains("TLMD_251")), "{found:?}");
    let out = fix(&f);
    assert!(out.contains("rewrote /knowledge/memo-kettle.md"), "{out}");
    let text = std::fs::read_to_string(f.path("knowledge/memo-kettle.md")).unwrap();
    assert_eq!(text, doc("Mensch", "KI"));
    assert_eq!(errors(&f), Vec::<String>::new());
}

// A language without words for the labels takes their keys in the check.
// sokf-tests: SOKF_SCHEMA_106
#[test]
fn a_language_without_words_takes_the_keys() {
    let f = memo("language: fr\n", "agent");
    f.write("knowledge/memo-kettle.md", &doc("human", "agent"));
    fix(&f);
    assert_eq!(errors(&f), Vec::<String>::new());
}

// A schema whose `labels` holds a key other than `human` and `agent`, or
// lacks one of them, breaks.
// sokf-tests: SOKF_SCHEMA_104
#[test]
fn a_label_other_than_human_and_agent_is_refused() {
    let f = Fixture::new("guide");
    f.write(
        "knowledge/schemas/memo.schema.md",
        &MEMO
            .replace("LANGUAGE", "")
            .replace("LABELS", "[human, robot]"),
    );
    let (out, _, code) = f.run(&["validate"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("/knowledge/schemas/memo.schema.md:10: error: `labels` holds `robot`, which is no label of sokf's; sokf's labels are `human` and `agent` (SOKF_SCHEMA_104)"),
        "{out}"
    );
    // A schema without `agent` would label what an agent writes `[human]`.
    f.write(
        "knowledge/schemas/memo.schema.md",
        &MEMO.replace("LANGUAGE", "").replace("LABELS", "[human]"),
    );
    let (out, _, _) = f.run(&["validate"]);
    assert!(
        out.contains("/knowledge/schemas/memo.schema.md:10: error: `labels` holds no `agent`; a schema declares both of sokf's labels, `human` and `agent` (SOKF_SCHEMA_104)"),
        "{out}"
    );
}

/// `ONE` and `TWO` are files of texts of two packs, each in a folder of its
/// own.
const ONE: &str = ".sokf/texts.d/pakf/@acme/one/texts.yaml";
const TWO: &str = ".sokf/texts.d/pakf/@acme/two/texts.yaml";

// The files of `/.sokf/texts.d/` give a label its words where
// `/.sokf/texts.yaml` doesn't, and no file of the folder takes precedence
// over another: two files that give one entry the same words count once,
// two that differ stop each command that reads them until
// `/.sokf/texts.yaml` gives the entry, and its words then hold.
// sokf-tests: CONF-12_AC-1
// sokf-tests: CONF-12_AC-2
// sokf-tests: CONF-12_AC-3
#[test]
fn the_files_of_texts_d_take_no_precedence() {
    let f = memo("language: de\n", "KI");
    let words = |human: &str| format!("de:\n  labels: {{ human: {human}, agent: KI }}\n");
    f.write(ONE, &words("Mensch"));
    f.write(TWO, &words("Mensch"));
    f.write("knowledge/memo-kettle.md", &doc("Mensch", "KI"));
    fix(&f);
    assert_eq!(errors(&f), Vec::<String>::new());
    f.write(TWO, &words("Person"));
    for args in [
        &["validate"][..],
        &["new", "Memo", "--slug", "other"],
        &["guide", "memo-kettle"],
    ] {
        let (out, err, code) = f.run(args);
        assert!(
            code == 2
                && out.is_empty()
                && err.contains(&format!("error: /{TWO}: "))
                && err.contains(&format!(
                    "the text `labels.human` of `de` is given differently in `/{ONE}` and `/{TWO}`"
                )),
            "{args:?}: {out}{err}"
        );
    }
    f.write(".sokf/texts.yaml", &words("Person"));
    let found = errors(&f);
    assert!(
        found.len() == 1 && found[0].contains("TLMD_251"),
        "{found:?}"
    );
    f.write("knowledge/memo-kettle.md", &doc("Person", "KI"));
    assert_eq!(errors(&f), Vec::<String>::new());
}

// The words of a label that no label could hold, a label that sokf doesn't
// know, and two labels with the same words stop the check with an error
// that names the file.
// sokf-tests: CONF-12_AC-4
// sokf-tests: CONF-12_AC-9
// sokf-tests: CONF-12_AC-10
#[test]
fn a_label_that_no_document_could_write_stops_the_check() {
    let f = memo("", "agent");
    for (texts, says) in [
        (
            "de:\n  labels: { human: '[Mensch' }\n",
            "the words of `labels.human` hold a square bracket",
        ),
        (
            "de:\n  labels: { agent: '^KI' }\n",
            "the words of `labels.agent` begin with `^`",
        ),
        (
            "de:\n  labels: { human: ' ' }\n",
            "the words of `labels.human` are blank",
        ),
        (
            "de:\n  labels: { robot: Roboter }\n",
            "`labels.robot` is no label of sokf's",
        ),
        (
            "de:\n  labels: { human: agent }\n",
            "in `de`, the labels `human` and `agent` both take the words `agent`",
        ),
    ] {
        f.write(".sokf/texts.yaml", texts);
        let (out, err, code) = f.run(&["validate"]);
        assert_eq!(code, 2, "{texts:?}: {out}{err}");
        assert!(
            err.contains("/.sokf/texts.yaml") && err.contains(says),
            "{texts:?}: {err}"
        );
    }
}

// A cached run checks the labels again when the words of a label change in
// `/.sokf/texts.yaml`, and when the store's `primary-language` changes, which
// a schema without a `language` takes as its own, and without which the
// schema is in English.
// sokf-tests: CACHE-1_AC-99
// sokf-tests: CACHE-1_AC-100
// sokf-tests: SOKF_SCHEMA_101
#[test]
fn a_change_of_the_words_reaches_a_cached_run() {
    let f = memo("", "agent");
    f.write("knowledge/memo-kettle.md", &doc("Mensch", "KI"));
    f.write(".sokf/texts.yaml", GERMAN);
    let manifest =
        "sokf: \"0.8\"\nname: guide-fixture\nscope: test\ndescription: A store for sokf guide.\n";
    f.write(
        "knowledge/manifest.sokf.yaml",
        &format!("{manifest}primary-language: de\n"),
    );
    fix(&f);
    assert_eq!(errors(&f), Vec::<String>::new());
    f.write(
        ".sokf/texts.yaml",
        &GERMAN.replace("human: Mensch", "human: Person"),
    );
    let found = errors(&f);
    assert!(
        found.len() == 1 && found[0].contains("`[Mensch]`"),
        "{found:?}"
    );
    f.write(".sokf/texts.yaml", GERMAN);
    assert_eq!(errors(&f), Vec::<String>::new());
    f.write("knowledge/manifest.sokf.yaml", manifest);
    let found = errors(&f);
    assert_eq!(found.len(), 2, "{found:?}");
}

// A schema that a store inherits keeps the language of the store that holds
// it, so a document of the inheriting store writes its labels in the words
// of that language.
// sokf-tests: SOKF_SCHEMA_101
#[test]
fn an_inherited_schema_keeps_the_language_of_its_own_store() {
    let f = memo("", "KI");
    f.write(".sokf/texts.yaml", GERMAN);
    f.write(
        "knowledge/manifest.sokf.yaml",
        "sokf: \"0.8\"\nname: guide-fixture\nscope: test\ndescription: A store for sokf guide.\nprimary-language: de\n",
    );
    f.write(
        ".sokf/config.toml",
        "[knowledge]\nroots = [\"/knowledge\", \"/other\"]\n",
    );
    f.write(
        "other/manifest.sokf.yaml",
        "sokf: \"0.8\"\nname: other\nscope: test\nextends: test/guide-fixture\nprimary-language: en\n",
    );
    let other = |f: &Fixture| {
        let (out, _, _) = f.run(&["validate"]);
        out.lines()
            .filter(|l| l.starts_with("/other/memo-kettle.md") && l.contains("error:"))
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    f.write("other/memo-kettle.md", &doc("Mensch", "KI"));
    fix(&f);
    assert_eq!(other(&f), Vec::<String>::new());
    f.write("other/memo-kettle.md", &doc("human", "agent"));
    let found = other(&f);
    assert!(
        found.len() == 2 && found.iter().all(|l| l.contains("TLMD_251")),
        "{found:?}"
    );
}
