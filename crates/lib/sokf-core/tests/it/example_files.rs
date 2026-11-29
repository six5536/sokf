//! The files of `schemas/` in SOKF 0.8: each Schema document is named
//! `<name>.schema.md`, its examples lie beside it, named after it and the
//! states that they show, and no other file belongs there. An example is no
//! document of the store, so its id, its links, and its number count for
//! nothing, and the check of its schema reads its name and its states.

use sokf_core::{Cache, CacheMode, Model, load_config, load_model, locate, new};

use crate::common::{
    TempTree, age, error_lines,
    incremental::{edit, graph_json, run},
    new_options,
};

/// `OPEN_BUG` is an example of the clean fixture's Issue schema at
/// `state: open` and `kind: bug`. It describes another project, so its
/// number is higher than any of the store's, and its links name documents
/// that the store doesn't have.
const OPEN_BUG: &str = "---\ntype: Issue\nid: issue-009-lost-entry\ntitle: The index loses an entry\nstate: open\nkind: bug\nlinks:\n  - rel: implements\n    to: decision-elsewhere\n---\n\n# The index loses an entry\n\nThe index writer drops the entry of [a moved file][sokf:design-elsewhere].\n\n## Reproduction\n\n1. Move a document with `--fix`.\n";

/// `CLOSED_FEATURE` is an example at `state: closed` and `kind: feature`
/// whose id is the id of the store's own issue.
const CLOSED_FEATURE: &str = "---\ntype: Issue\nid: issue-001-retry\ntitle: Retry gives up\nstate: closed\nkind: feature\n---\n\n# Retry gives up\n\nThe retry stops after three tries.\n\n## Conclusion\n\nThe retry now gives up after three tries.\n";

const SCHEMAS: &str = "knowledge/schemas";

/// `with_examples` returns the clean fixture with the two examples of the
/// Issue schema beside it.
fn with_examples() -> TempTree {
    TempTree::clean_with(&[
        ("knowledge/schemas/issue.open-bug.example.md", OPEN_BUG),
        (
            "knowledge/schemas/issue.closed-feature.example.md",
            CLOSED_FEATURE,
        ),
    ])
}

/// `model` loads the model of `tree` with the tree's own configuration.
fn model(tree: &TempTree) -> Model {
    let root = tree.root();
    load_model(
        &root,
        &load_config(&root).unwrap(),
        &Cache::open(&root, CacheMode::Off),
    )
    .unwrap()
}

/// `examples_of` returns the paths of the examples that the schema of
/// `type_name` in store `k` holds, through the store's chain of `extends`.
fn examples_of(model: &Model, k: usize, type_name: &str) -> Vec<String> {
    let claimants = model.claimants(k, type_name);
    assert_eq!(claimants.len(), 1, "{type_name}: {claimants:?}");
    model
        .schema(claimants[0])
        .examples
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// `errors_at` returns the errors of a run without the cache on the file at
/// `path`.
fn errors_at(tree: &TempTree, path: &str) -> Vec<String> {
    error_lines(&tree.validate(false, CacheMode::Off))
        .into_iter()
        .filter(|e| e.starts_with(&format!("{path}:")))
        .collect()
}

// sokf-tests: FORMAT-6_AC-1
// sokf-tests: FORMAT-6_AC-2
// sokf-tests: FORMAT-6_AC-6
// sokf-tests: FORMAT-6_AC-7
// sokf-tests: SOKF_FORMAT_261
// sokf-tests: CLI-6_AC-133
#[test]
fn an_example_is_no_document_of_the_store() {
    let tree = with_examples();
    // The examples' links name nothing, one repeats the id of the store's
    // own issue, and neither has an anchor or a definition block, yet the
    // store is clean, and `--fix` writes nothing.
    let before = tree.files();
    let report = tree.validate(true, CacheMode::Off);
    assert!(report.errors.is_empty(), "{:?}", error_lines(&report));
    assert_eq!(tree.files(), before);
    // The index of `schemas/` lists the schemas alone.
    assert!(
        !tree
            .read(&format!("{SCHEMAS}/index.md"))
            .contains("example"),
        "{}",
        tree.read(&format!("{SCHEMAS}/index.md"))
    );
    // The schema holds an example of each combination, two of them the ones
    // above, and the model holds no document at their paths.
    let model = model(&tree);
    assert_eq!(
        examples_of(&model, 0, "Issue"),
        [
            "/knowledge/schemas/issue.closed-bug.example.md",
            "/knowledge/schemas/issue.closed-feature.example.md",
            "/knowledge/schemas/issue.open-bug.example.md",
            "/knowledge/schemas/issue.open-feature.example.md",
        ]
    );
    assert!(
        model
            .documents()
            .all(|(_, d)| !d.path.as_str().ends_with(".example.md"))
    );
    // Neither `locate` nor the graph knows the example's id, and the id that
    // an example repeats still names the store's own issue.
    for mode in [CacheMode::Off, CacheMode::On] {
        assert!(locate(&tree.root(), &["issue-009-lost-entry".into()], false, mode).is_err());
        let found = locate(&tree.root(), &["issue-001-retry".into()], false, mode).unwrap();
        assert_eq!(
            found[0].path,
            tree.dir().join("knowledge/issues/open/issue-001-retry.md")
        );
        let graph = graph_json(&tree, mode);
        assert!(!graph.contains("example.md"), "{graph}");
        assert!(!graph.contains("issue-009"), "{graph}");
    }
    // The example's number is free for a new issue.
    let mut o = new_options(tree.dir(), "Issue");
    o.slug = Some("next".into());
    o.id_only = true;
    assert_eq!(new(&tree.root(), &o).unwrap().id, "issue-002-next");
}

// sokf-tests: FORMAT-6_AC-4
// sokf-tests: SOKF_FORMAT_258
// sokf-tests: SOKF_FORMAT_259
#[test]
fn an_example_whose_name_differs_from_its_states_gets_the_name_they_give() {
    let tree = TempTree::clean_with(&[
        ("knowledge/schemas/issue.open-feature.example.md", OPEN_BUG),
        (
            "knowledge/schemas/issue.open.example.md",
            &OPEN_BUG.replace("kind: bug\n", ""),
        ),
    ]);
    // A second example of the Decision schema, beside the fixture's own.
    let decision = tree.read("knowledge/schemas/decision.example.md");
    tree.write("knowledge/schemas/decision.single.example.md", &decision);
    // The engine checks each example at the states in its frontmatter, so
    // an example whose states another example has already shown is a second
    // example of them.
    assert_eq!(
        errors_at(&tree, "/knowledge/schemas/issue.open-feature.example.md"),
        [
            "/knowledge/schemas/issue.open-feature.example.md:None: the example's name spells its states, so it is `issue.open-bug.example.md`",
            "/knowledge/schemas/issue.open-feature.example.md:Some(5): `/knowledge/schemas/issue.open-bug.example.md` is already the example of `kind=bug state=open`",
        ]
    );
    assert_eq!(
        errors_at(&tree, "/knowledge/schemas/issue.open.example.md"),
        [
            "/knowledge/schemas/issue.open.example.md:None: the example's name spells its states, but its frontmatter gives no `kind`",
            "/knowledge/schemas/issue.open.example.md:Some(2): lifecycle key `kind` is missing (schema schema-issue)",
        ]
    );
    tree.write(
        "knowledge/schemas/issue.open.example.md",
        &OPEN_BUG.replace("kind: bug\n", "kind: [bug, feature]\n"),
    );
    let listed = errors_at(&tree, "/knowledge/schemas/issue.open.example.md");
    assert_eq!(
        listed[0],
        "/knowledge/schemas/issue.open.example.md:None: the example's name spells its states, but its `kind` holds no single state"
    );
    assert!(
        listed.len() == 2
            && listed[1].starts_with("/knowledge/schemas/issue.open.example.md:Some(6): `kind` must be one of `bug`, `feature`"),
        "{listed:?}"
    );
    // A schema without a lifecycle has one example, named after it alone.
    assert_eq!(
        errors_at(&tree, "/knowledge/schemas/decision.single.example.md"),
        [
            "/knowledge/schemas/decision.single.example.md:None: the example's name spells its states, so it is `decision.example.md`",
            "/knowledge/schemas/decision.single.example.md:Some(1): `/knowledge/schemas/decision.example.md` is already the example of the schema",
        ]
    );
    assert_eq!(
        errors_at(&tree, "/knowledge/schemas/decision.example.md"),
        Vec::<String>::new()
    );
    let report = tree.validate(false, CacheMode::Off);
    let criteria: Vec<&str> = report
        .errors
        .iter()
        .filter(|f| f.path.as_str().ends_with(".example.md"))
        .map(|f| f.criterion.as_str())
        .collect();
    // A run on the schema alone reports the names of its examples, and a run
    // on another schema reports only its own.
    let scoped = |path: &str| -> Vec<String> {
        error_lines(&tree.validate_paths(&[path], false))
            .into_iter()
            .filter(|e| e.contains(".example.md"))
            .collect()
    };
    assert_eq!(scoped("knowledge/schemas/issue.schema.md").len(), 4);
    assert_eq!(
        scoped("knowledge/schemas/decision.schema.md"),
        [
            "/knowledge/schemas/decision.single.example.md:None: the example's name spells its states, so it is `decision.example.md`",
            "/knowledge/schemas/decision.single.example.md:Some(1): `/knowledge/schemas/decision.example.md` is already the example of the schema",
        ]
    );
    assert_eq!(
        criteria,
        [
            "SOKF_FORMAT_259",
            "TL_146",
            "SOKF_FORMAT_258",
            "TL_146",
            "SOKF_FORMAT_258",
            "TL_108"
        ]
    );
}

// An example in a folder of `schemas/` is neither an example nor a
// document: the build reports it, its number stays free, and `--fix` moves
// nothing.
// sokf-tests: FORMAT-6_AC-3
// sokf-tests: SOKF_FORMAT_3
#[test]
fn an_example_in_a_folder_of_schemas_is_no_document() {
    let tree = TempTree::clean_with(&[
        (
            "knowledge/schemas/drafts/issue.open-bug.example.md",
            OPEN_BUG,
        ),
        ("knowledge/schemas/drafts/index.md", "# drafts\n"),
    ]);
    let errors = error_lines(&tree.validate(true, CacheMode::Off));
    assert_eq!(
        errors,
        [
            "/knowledge/schemas/drafts/issue.open-bug.example.md:None: `schemas/` holds only the index and, each directly in it, Schema documents, named `<name>.schema.md`, and their examples, named `<name>.<states>.example.md`"
        ]
    );
    // The fix lists the folder in the index of `schemas/`, and moves nothing.
    let paths: Vec<String> = tree.files().into_iter().map(|(p, _)| p).collect();
    assert!(
        paths.contains(&"knowledge/schemas/drafts/issue.open-bug.example.md".to_string()),
        "{paths:?}"
    );
    assert!(
        paths
            .iter()
            .all(|p| !p.starts_with("knowledge/issues/") || !p.contains("example")),
        "{paths:?}"
    );
    // A second run fixes nothing.
    let fixed = tree.files();
    tree.validate(true, CacheMode::Off);
    assert_eq!(tree.files(), fixed);
    let mut o = new_options(tree.dir(), "Issue");
    o.slug = Some("next".into());
    o.id_only = true;
    assert_eq!(new(&tree.root(), &o).unwrap().id, "issue-002-next");
}

// sokf-tests: FORMAT-6_AC-5
#[test]
fn an_example_of_no_schema_is_reported() {
    let tree = TempTree::clean_with(&[("knowledge/schemas/isue.open-bug.example.md", OPEN_BUG)]);
    assert_eq!(
        errors_at(&tree, "/knowledge/schemas/isue.open-bug.example.md"),
        [
            "/knowledge/schemas/isue.open-bug.example.md:None: the example belongs to no schema: no `isue.schema.md` lies beside it, and an example is named after the schema whose examples it shows"
        ]
    );
}

// sokf-tests: FORMAT-6_AC-3
// sokf-tests: SOKF_FORMAT_3
// sokf-tests: SOKF_FORMAT_257
// sokf-tests: FORMAT-6_AC-9
#[test]
fn a_schema_under_another_name_is_no_schema() {
    // A store that still names its schema as SOKF 0.7 did.
    let tree = TempTree::fixture("clean");
    let schema = tree.read(&format!("{SCHEMAS}/issue.schema.md"));
    std::fs::remove_file(tree.dir().join(SCHEMAS).join("issue.schema.md")).unwrap();
    tree.write(&format!("{SCHEMAS}/issue.md"), &schema);
    let errors = error_lines(&tree.validate(false, CacheMode::Off));
    assert!(
        errors.contains(&"/knowledge/schemas/issue.md:None: `schemas/` holds only the index and, each directly in it, Schema documents, named `<name>.schema.md`, and their examples, named `<name>.<states>.example.md`".to_string()),
        "{errors:#?}"
    );
    assert!(
        errors.contains(
            &"/knowledge/issues/open/issue-001-retry.md:Some(2): type `Issue` has no schema"
                .to_string()
        ),
        "{errors:#?}"
    );
    // A schema whose name is no slug is still a schema, with an error.
    std::fs::remove_file(tree.dir().join(SCHEMAS).join("issue.md")).unwrap();
    tree.write(&format!("{SCHEMAS}/Issue_Schema.schema.md"), &schema);
    // The fixture's examples follow the schema to its new name.
    for states in ["open-bug", "open-feature", "closed-bug", "closed-feature"] {
        let dir = tree.dir().join(SCHEMAS);
        std::fs::rename(
            dir.join(format!("issue.{states}.example.md")),
            dir.join(format!("Issue_Schema.{states}.example.md")),
        )
        .unwrap();
    }
    assert_eq!(
        errors_at(&tree, "/knowledge/schemas/Issue_Schema.schema.md"),
        [
            "/knowledge/schemas/Issue_Schema.schema.md:None: the name of a Schema document is a slug followed by `.schema.md`, but `Issue_Schema` isn't a slug"
        ]
    );
    assert_eq!(
        errors_at(&tree, "/knowledge/issues/open/issue-001-retry.md"),
        Vec::<String>::new()
    );
}

// sokf-tests: FORMAT-5_AC-14
// sokf-tests: CLI-6_AC-135
#[test]
fn an_inherited_schema_brings_the_examples_beside_it() {
    let tree = with_examples();
    tree.add_other_store();
    tree.write(
        "other/manifest.sokf.yaml",
        "sokf: \"0.8\"\nname: other\nscope: test\nextends: test/fixture\n",
    );
    tree.write("other/index.md", "# other\n");
    tree.write("other/schemas/index.md", "# schemas\n");
    tree.validate(true, CacheMode::Off);
    // A second run fixes nothing.
    let fixed = tree.files();
    tree.validate(true, CacheMode::Off);
    assert_eq!(tree.files(), fixed);
    let model = model(&tree);
    assert_eq!(
        examples_of(&model, 1, "Issue"),
        examples_of(&model, 0, "Issue")
    );
    // A new document of the inheriting store follows the example beside the
    // schema in the store that holds it.
    let mut o = new_options(tree.dir(), "other:Issue");
    o.slug = Some("far".into());
    let made = new(&tree.root(), &o).unwrap();
    assert_eq!(
        made.example.as_ref().map(sokf_core::RepoPath::as_str),
        Some("/knowledge/schemas/issue.open-bug.example.md")
    );
    // The inheriting store can't add an example of its own to the schema.
    tree.write("other/schemas/issue.open-bug.example.md", OPEN_BUG);
    assert_eq!(
        errors_at(&tree, "/other/schemas/issue.open-bug.example.md"),
        [
            "/other/schemas/issue.open-bug.example.md:None: the example belongs to no schema: no `issue.schema.md` lies beside it, and an example is named after the schema whose examples it shows"
        ]
    );
}

// sokf-tests: FORMAT-6_AC-8
// sokf-tests: SOKF_SCHEMA_111
#[test]
fn the_guidance_after_the_fence_is_read_apart_from_the_schema() {
    let tree = TempTree::fixture("clean");
    let path = format!("{SCHEMAS}/decision.schema.md");
    let schema = tree.read(&path);
    let fence_end = schema.lines().count();
    let guidance = "\n# ${title}\n\nA decision records one choice, so that a reader can cite it and supersede it on its own.\n\n## Context\n\n- The forces in play, as facts.\n- The history of the forces, briefly.\n\n## Decision\n\nThe choice, and the reason for it.\n\n## Consequences\n\n- What follows from the choice.\n";
    tree.write(&path, &format!("{schema}{guidance}"));
    let report = tree.validate(false, CacheMode::Off);
    assert!(report.errors.is_empty(), "{:?}", error_lines(&report));
    let model = model(&tree);
    let decision =
        &model.knowledges[0].schemas[model.knowledges[0].schema_by_id("schema-decision").unwrap()];
    let read = decision.guidance.as_ref().unwrap();
    assert_eq!(read.text, guidance);
    assert_eq!(read.line, fence_end + 1);
    assert_eq!(decision.fence_end, Some(fence_end));
    // The guidance is still part of the document, so its links are checked.
    tree.write(
        &path,
        &format!("{schema}{guidance}\nSee [the record][sokf:nowhere].\n"),
    );
    let errors = errors_at(&tree, &format!("/{path}"));
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert!(errors[0].contains("sokf:nowhere"), "{errors:#?}");
    // A schema without guidance has none.
    let issue =
        &model.knowledges[0].schemas[model.knowledges[0].schema_by_id("schema-issue").unwrap()];
    assert!(issue.guidance.is_none());
}

// sokf-tests: CACHE-1_AC-101
#[test]
fn an_example_that_changes_appears_or_goes_checks_its_schema_again() {
    let tree = with_examples();
    let schema = "/knowledge/schemas/issue.schema.md";
    let open_bug = format!("{SCHEMAS}/issue.open-bug.example.md");
    age(tree.dir(), 10);
    let (_, full, findings, _) = run(&tree);
    assert!(full);
    assert!(findings.is_empty(), "{findings:?}");
    let (dirty, _, _, _) = run(&tree);
    assert!(dirty.is_empty(), "{dirty:?}");
    // An edit of the example's frontmatter checks the schema again: the
    // example now shows the states of another, and leaves its own without
    // an example.
    let wrong = [
        "/knowledge/schemas/issue.open-bug.example.md:None: the example's name spells its states, so it is `issue.open-feature.example.md`",
        "/knowledge/schemas/issue.open-feature.example.md:Some(5): `/knowledge/schemas/issue.open-bug.example.md` is already the example of `kind=feature state=open`",
        "/knowledge/schemas/issue.schema.md:Some(11): no example has the states `kind=bug state=open`",
    ];
    edit(
        &tree,
        &open_bug,
        &OPEN_BUG.replace("kind: bug", "kind: feature").replace(
            "\n## Reproduction\n\n1. Move a document with `--fix`.\n",
            "",
        ),
    );
    let (dirty, _, findings, _) = run(&tree);
    assert!(dirty.contains(schema), "{dirty:?}");
    assert_eq!(findings, wrong);
    // A run with no change takes the findings from the store.
    let (dirty, _, findings, _) = run(&tree);
    assert!(dirty.is_empty(), "{dirty:?}");
    assert_eq!(findings, wrong);
    // An example that goes, and one that appears, check it again too.
    std::fs::remove_file(tree.dir().join(&open_bug)).unwrap();
    let (dirty, _, findings, _) = run(&tree);
    assert!(dirty.contains(schema), "{dirty:?}");
    assert_eq!(
        findings,
        [
            "/knowledge/schemas/issue.schema.md:Some(11): no example has the states `kind=bug state=open`"
        ]
    );
    edit(
        &tree,
        &format!("{SCHEMAS}/issue.closed-bug.example.md"),
        OPEN_BUG,
    );
    let (dirty, _, findings, _) = run(&tree);
    assert!(dirty.contains(schema), "{dirty:?}");
    assert_eq!(
        findings,
        [
            "/knowledge/schemas/issue.closed-bug.example.md:None: the example's name spells its states, so it is `issue.open-bug.example.md`",
            "/knowledge/schemas/issue.schema.md:Some(11): no example has the states `kind=bug state=closed`",
        ]
    );
    // The schema of another type stays as it was.
    assert!(!dirty.contains("/knowledge/schemas/decision.schema.md"));
}

// A Schema document is still a document, so `--fix` writes the definition
// block of the links in its guidance, with the cache on or off, and keeps
// an anchor of the guidance as written.
// sokf-tests: SOKF_SCHEMA_111
#[test]
fn the_fix_writes_the_definition_block_of_the_guidance() {
    for mode in [CacheMode::Off, CacheMode::On] {
        let tree = TempTree::fixture("clean");
        age(tree.dir(), 10);
        let report = tree.validate(false, mode);
        assert!(report.errors.is_empty(), "{:?}", error_lines(&report));
        let path = format!("{SCHEMAS}/decision.schema.md");
        let schema = tree.read(&path);
        let guidance = "\n# ${title}\n\nA decision records one choice, as [the issue schema][sokf:schema-issue] records one piece of work. <a id=\"one-choice\"></a>\n\n## Context\n\nThe forces in play, as facts.\n\n## Decision\n\nThe choice, and the reason for it.\n\n## Consequences\n\n- What follows from the choice.\n";
        edit(&tree, &path, &format!("{schema}{guidance}"));
        let report = tree.validate(true, mode);
        assert!(
            report.errors.is_empty(),
            "{mode:?}: {:?}",
            error_lines(&report)
        );
        assert_eq!(
            tree.read(&path),
            format!(
                "{schema}{guidance}\n<!-- sokf:links -->\n\n[sokf:schema-issue]: /knowledge/schemas/issue.schema.md\n"
            ),
            "{mode:?}"
        );
        // A second run fixes nothing.
        let fixed = tree.files();
        let report = tree.validate(true, mode);
        assert!(report.errors.is_empty(), "{:?}", error_lines(&report));
        assert_eq!(tree.files(), fixed, "{mode:?}");
    }
}
