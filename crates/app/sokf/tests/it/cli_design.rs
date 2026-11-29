//! These tests run the Design schema of the fixtures through `sokf validate`,
//! on the fixture `new`, to check how the engine reads a design.

use common::Fixture;

use crate::common;

/// `DESIGN_SCHEMA` is a Design schema with optional sections, one of which
/// holds a worked example after a concept's prose.
const DESIGN_SCHEMA: &str =
    include_str!("../../../../lib/sokf-core/tests/fixtures/schemas/design.schema.md");

/// The example of `DESIGN_SCHEMA`.
const DESIGN_EXAMPLES: crate::common::Examples = &[(
    "",
    include_str!("../../../../lib/sokf-core/tests/fixtures/schemas/design.example.md"),
)];

/// `with_design` returns the fixture `new` with the Design schema of the
/// fixtures.
fn with_design() -> Fixture {
    let f = Fixture::new("new");
    f.write_schema(
        "knowledge/schemas/design.schema.md",
        DESIGN_SCHEMA,
        DESIGN_EXAMPLES,
    );
    f
}

/// `DESIGN` is a design whose concern's prose ends in a sentence with a colon
/// and a code block, a worked example of the concept.
const DESIGN: &str = "---\ntype: Design\nid: design-example\ntitle: Example\n---\n\n# Example\n\nThis design describes the cache, which keeps the findings of each check.\n\n## Concerns\n\n### Errors\n\nA read of a row that doesn't parse fails, and the cache drops the row.\n\nThe test `foreign_row` writes a row that no check produced, and checks that the write fails with this error:\n\n```text\nno such check\n```\n";

// A concept's prose followed directly by a worked example, a sentence that
// ends with a colon and a code block, reads as the prose and the example.
// sokf-tests: CLI-4_AC-1
#[test]
fn a_worked_example_after_a_concept_s_prose_reads_as_an_example() {
    let f = with_design();
    f.write("knowledge/designs/design-example.md", DESIGN);
    let (stdout, _, _) = f.run(&["validate"]);
    // No finding names the design, so its schema loaded and the engine read
    // the prose and the example without a TLMD_69.
    let mine: Vec<&str> = stdout
        .lines()
        .filter(|l| l.contains("design-example.md"))
        .collect();
    assert!(mine.is_empty(), "{mine:?}");
}
