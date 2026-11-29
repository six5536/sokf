//! This module writes the text output of `sokf guide` (CLI-17_AC-42): for
//! each document, a line that names it, the guidance of its schema, and a
//! line that names the example to follow, or a warning where the schema lacks
//! it. `sokf new` prints the same line about the example for the document
//! that it creates.

use std::io::{self, Write};

use sokf_core::{DocumentGuide, GuideReport, RepoPath};

/// `text` writes the guide of each document of `report`, in order, with a
/// blank line between the parts of a guide and between guides.
// sokf-implements: CLI-17_AC-42
pub fn text<W: Write>(w: &mut W, report: &GuideReport) -> io::Result<()> {
    let chunks: Vec<String> = report.documents.iter().map(document).collect();
    if !chunks.is_empty() {
        writeln!(w, "{}", chunks.join("\n\n"))?;
    }
    Ok(())
}

/// `document` returns the guide of one document: the line that names it and
/// its states, the schema's guidance where it has any, and the line that
/// names the example, or the warning that the schema lacks it.
// sokf-implements: CLI-17_AC-44
fn document(doc: &DocumentGuide) -> String {
    let mut named = vec![doc.type_name.clone()];
    named.extend(
        doc.states
            .iter()
            .map(|(k, v)| format!("{k}={}", v.as_str().unwrap_or_default())),
    );
    let mut parts = vec![format!("{} ({})", doc.path, named.join(", "))];
    parts.extend(doc.guidance.clone());
    if let Some(example) = &doc.example {
        parts.push(example_line(example));
    } else if let Some(missing) = &doc.missing_example {
        parts.push(format!(
            "Warning: the schema has no example for these states, which would be {missing}"
        ));
    }
    parts.join("\n\n")
}

/// `example_line` returns the line that names `example`, the example that
/// the writer of a document follows.
pub fn example_line(example: &RepoPath) -> String {
    format!("Write the document like the example in {example}")
}
