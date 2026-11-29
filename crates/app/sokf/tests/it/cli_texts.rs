//! These tests run `sokf new`, `sokf guide`, and `sokf validate` on the
//! fixture `guide` with a schema of memos, and check that a bad file of
//! sokf's own texts stops them, and the store's `primary-language`.

use common::Fixture;

use crate::common;

/// `MEMO` is a schema with a limit on a frontmatter list, a block's own
/// limit, and the limits of two unit rules, one of which bans its units.
/// `LANGUAGE` stands for the schema's `language` line.
const MEMO: &str = "---\ntype: Schema\nid: schema-memo\ntitle: Memo Schema\ndescription: A memo.\n---\n\n````yaml\nline-limit: 0\nLANGUAGEfrontmatter:\n  type:\n    const: Memo\n  id:\n    template: \"memo-${:slug}\"\n  description: {}\n  tags:\n    list: true\n    optional: true\n    max: { soft: 2, when-at-limit: 'Keep the tags that a reader searches for.' }\nsections:\n  - heading: { from: title }\n    level: 1\n    blocks:\n      - kind: bullet-list\n        max: { hard: 3, when-at-limit: 'Write a second memo.' }\n        rules:\n          - rule-id: todo\n            pattern: '^TODO'\n            min: 0\n            max: { hard: 0, when-at-limit: 'File an issue.' }\n          - rule-id: point\n            pattern: '^[A-Z]'\n            max: { hard: 1, when-at-limit: 'Join the points.' }\n````\n";

/// `memo` returns the fixture `guide` with the memo schema, its `language`
/// line `language`, such as `"language: en\n"`, or none.
fn memo(language: &str) -> Fixture {
    let f = Fixture::new("guide");
    f.write(
        "knowledge/schemas/memo.schema.md",
        &MEMO.replace("LANGUAGE", language),
    );
    f
}

/// `with_manifest` adds `line` to the manifest of the fixture's store.
fn with_manifest(f: &Fixture, line: &str) {
    f.write(
        "knowledge/manifest.sokf.yaml",
        &format!("sokf: \"0.8\"\nname: guide-fixture\nscope: test\ndescription: A store for sokf guide.\n{line}"),
    );
}

/// `ONE` is a file of texts of a pack, in a folder of its own.
const ONE: &str = ".sokf/texts.d/pakf/@acme/one/texts.yaml";

// A file of texts of another shape, or with an entry other than `labels`,
// stops `new`, `guide`, and `validate` with an error that names the file,
// and `info`, which checks nothing, doesn't read it.
// sokf-tests: CONF-12_AC-4
// sokf-tests: CONF-12_AC-7
// sokf-tests: CONF-12_AC-8
// sokf-tests: CONF-12_AC-11
#[test]
fn a_bad_file_of_texts_stops_each_command_that_reads_it() {
    let f = memo("");
    for (text, says) in [
        ("en: [x]\n", "line 1: `en` is no map"),
        (
            "en:\n  limit:\n    soft: 'About {count}.'\n",
            "line 2: `limit` is no text of sokf's; a language holds `labels`",
        ),
        ("en_GB: {}\n", "`en_GB` is no language tag"),
        (
            "en: {}\nEN: {}\n",
            "line 2: `EN` gives the language of line 1 again",
        ),
    ] {
        f.write(ONE, text);
        for args in [
            &["new", "Memo", "--slug", "kettle"][..],
            &["guide", "note-kettle"],
            &["validate"],
        ] {
            let (out, err, code) = f.run(args);
            assert_eq!(code, 2, "{text:?} {args:?}: {out}{err}");
            assert!(
                err.contains(&format!("error: /{ONE}: ")) && err.contains(says),
                "{text:?}: {err}"
            );
        }
        let (_, _, code) = f.run(&["info", "grammar"]);
        assert_eq!(code, 0, "{text:?}");
    }
}

// A `primary-language` that isn't a language tag is an error on its line.
// sokf-tests: SOKF_FORMAT_251
#[test]
fn a_primary_language_that_is_no_tag_is_an_error() {
    let f = Fixture::new("guide");
    with_manifest(&f, "primary-language: de_CH\n");
    let (out, _, code) = f.run(&["validate"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("/knowledge/manifest.sokf.yaml:5: error: the manifest's `primary-language` is `de_CH`, which is no language tag in the syntax of BCP 47")
            && out.contains("(SOKF_FORMAT_251)"),
        "{out}"
    );
    with_manifest(&f, "primary-language: [de]\n");
    let (out, _, code) = f.run(&["validate"]);
    assert!(
        code == 1 && out.contains("the manifest's `primary-language` is no single value"),
        "{out}"
    );
    with_manifest(&f, "primary-language: de-CH\n");
    let (out, _, code) = f.run(&["validate"]);
    assert_eq!(code, 0, "{out}");
}
