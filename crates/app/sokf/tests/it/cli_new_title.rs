//! These tests run `sokf new` on a type whose schema sets a rule for the
//! title, and check when the command asks for `--title` and what it does with
//! the title that it is given.

use common::{Fixture, run};

use crate::{cli_new::refused, common};

/// `titled` writes the schema of the type `Titled`, whose id template is
/// `titled-${:slug}` and whose frontmatter `title` has the rule `rule`, with
/// its example, whose title is `title`.
pub(crate) fn titled(f: &Fixture, rule: &str, title: &str) {
    f.write_schema(
        "knowledge/schemas/titled.schema.md",
        &format!(
            "---\ntype: Schema\nid: schema-titled\ntitle: Titled Schema\ndescription: A type with a rule for its title.\n---\n\n````yaml\nline-limit: 0\nfrontmatter:\n  type:\n    const: Titled\n  id:\n    template: \"titled-${{:slug}}\"\n  title:\n{rule}sections:\n  - heading: {{ from: title }}\n    level: 1\n    blocks: []\n````\n"
        ),
        &[(
            "",
            &format!("---\ntype: Titled\nid: titled-example\ntitle: \"{title}\"\n---\n\n# {title}\n"),
        )],
    );
}

// sokf-tests: CLI-6_AC-6
// sokf-tests: CLI-6_AC-42
// sokf-tests: CLI-6_AC-137
// sokf-tests: CLI-6_AC-67
#[test]
fn a_type_whose_schema_sets_a_rule_for_the_title_needs_title() {
    let f = Fixture::new("new");
    // A template with literal text or a typed placeholder, a pattern, and a
    // list of choices each refuse every derived title, even one that would
    // pass, and the error gives the title of the example: for the list, the
    // example's choice, not the first.
    for (rule, example) in [
        ("    template: \"Add ${}\"\n", "Add a portal"),
        ("    pattern: \"^Add \"\n", "Add a ledger"),
        ("    enum: [Add one, Add two]\n", "Add two"),
        ("    template: \"${:word}\"\n", "Portal"),
    ] {
        titled(&f, rule, example);
        let stderr = refused(&f, &["Titled", "--slug", "add-portal"]);
        assert!(
            stderr.contains(&format!("`--title \"{example}\"`")),
            "{rule}: {stderr}"
        );
        let (stdout, stderr, code) = f.run(&["new", "Titled", "--slug", "add-portal", "--id-only"]);
        assert_eq!(
            (stdout.as_str(), code),
            ("titled-add-portal\n", 0),
            "{stderr}"
        );
    }
    // A title that `--title` gives passes or fails the rule.
    titled(&f, "    template: \"Add ${}\"\n", "Add a portal");
    let (stdout, stderr, code) =
        f.run(&["new", "Titled", "--slug", "p", "--title", "Add a portal"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(stdout.contains("title: Add a portal\n"), "{stdout}");
    let stderr = refused(&f, &["Titled", "--slug", "p", "--title", "Remove a portal"]);
    assert!(stderr.contains("doesn't match the schema"), "{stderr}");
    // A template of an untyped placeholder alone sets no rule.
    titled(&f, "    template: \"${}\"\n", "Add a portal");
    let (stdout, stderr, code) = f.run(&["new", "Titled", "--slug", "spending-portal"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(stdout.contains("title: Spending portal\n"), "{stdout}");
    // A `const` is the title.
    titled(&f, "    const: \"Titled: The one\"\n", "Titled: The one");
    let (stdout, stderr, code) = f.run(&["new", "Titled", "--slug", "x"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(stdout.contains("title: \"Titled: The one\"\n"), "{stdout}");
    assert!(stdout.contains("# Titled: The one\n"), "{stdout}");
}

// sokf-tests: CLI-6_AC-68
#[test]
fn the_help_of_title_says_that_a_rule_needs_it() {
    let (stdout, _, code) = run(&["new", "--help"]);
    assert_eq!(code, 0);
    let line = stdout
        .lines()
        .find(|l| l.trim_start().starts_with("--title"))
        .unwrap_or_else(|| panic!("{stdout}"));
    assert!(
        line.contains("A type whose schema sets a rule for `title`, such as a template, needs it."),
        "{line}"
    );
}
