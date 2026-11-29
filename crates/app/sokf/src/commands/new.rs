//! The `sokf new` command.

use std::{io::Write, path::Path};

use sokf_core::{CacheMode, NewOptions};

use crate::{cli::NewArgs, output, render};

/// `new` derives the skeleton of a document from a schema and prints it, and
/// names the example to follow on stderr. With `--write`, it prints the
/// `created` line in place of the document, and an `updated` line for each
/// index that it wrote, and the example on stderr. With `--id-only`, it
/// prints only the id. With `--json`, it prints one JSON object, which holds
/// the example's path, and with `--write` too, the object takes the place of
/// the `created` line. Where the schema lacks the example, it warns on stderr
/// in every mode but `--id-only`.
// sokf-implements: CLI-6_AC-10
// sokf-implements: CLI-6_AC-11
// sokf-implements: CLI-6_AC-12
// sokf-implements: CLI-6_AC-13
// sokf-implements: CLI-6_AC-72
pub fn new(repo_root: Option<&Path>, cache: CacheMode, args: NewArgs) -> sokf_core::Result<u8> {
    let (cwd, root) = output::root(repo_root)?;
    let opts = NewOptions {
        type_name: output::required(args.type_name, "TYPE")?,
        slug: args.slug,
        id: args.id,
        title: args.title,
        seq: args.seq,
        states: args.state,
        dir: args.dir,
        for_asset: args.for_asset,
        cwd,
        write: args.write,
        id_only: args.id_only,
        cache,
    };
    let result = sokf_core::new(&root, &opts)?;
    let mut buf = Vec::new();
    if args.json {
        buf = output::json_line(&result)?;
    } else if args.id_only {
        writeln!(buf, "{}", result.id).map_err(output::stdout_err)?;
    } else if args.write {
        writeln!(buf, "created {}", result.path).map_err(output::stdout_err)?;
        for index in &result.indexes {
            writeln!(buf, "updated {index}").map_err(output::stdout_err)?;
        }
    } else {
        buf.extend_from_slice(result.document.as_bytes());
    }
    output::write_stdout(&buf)?;
    // The example goes on stderr, so that stdout holds the document alone,
    // and the writer reads the example before writing the document.
    // sokf-implements: CLI-6_AC-134
    // sokf-implements: CLI-6_AC-138
    let line = if args.json || args.id_only {
        None
    } else if let Some(text) = result.schema_guidance {
        Some(text.to_string())
    } else {
        result.example.as_ref().map(render::example_line)
    };
    if let Some(line) = line {
        // The command has done its work by now, so a stderr that can't be
        // written to costs only the line.
        let _ = writeln!(std::io::stderr(), "{line}");
    }
    // sokf-implements: CLI-6_AC-136
    if let Some(missing) = &result.missing_example {
        eprintln!(
            "warning: new: the schema has no example for the new document's states, which would be {missing}"
        );
    }
    if let Some(e) = &result.index_error {
        eprintln!("warning: new: {e}, so an index may be stale: run `sokf validate --fix`");
    }
    // sokf-implements: CLI-6_AC-55
    Ok(output::EXIT_OK)
}
