#!/usr/bin/env node
// release-smoke.mts is a smoke test of a compiled sokf binary. It runs the
// binary and checks what a user sees: the version line, the grammar and the
// formats, a store that `sokf init` creates and `sokf validate` checks, a
// schema and a note that `sokf new` starts and their writer writes, and the
// exit codes 0, 1, and 2. Release
// continuous integration (CI) runs the script against each built artifact that its runner can execute. To
// run it on your machine, run `mise run test:smoke`, which builds the release
// binary first.
//
// The script mirrors the tests of crates/app/sokf/tests/it/ on purpose, chiefly
// cli.rs, cli_init.rs, and cli_new.rs: those tests check the code, and this
// script checks the shipped artifact. When you extend one, extend the other.

import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

/** isRecord reports whether a parsed JSON value is an object whose fields can be read. */
function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

// A release build stages the binary in the host's platform package, so the
// default is that artifact, and otherwise the local release build.
const exe = process.platform === "win32" ? "sokf.exe" : "sokf";
const staged = join("packages", `sokf-${process.platform}-${process.arch}`, "bin", exe);
const bin = process.argv[2] ?? (existsSync(staged) ? staged : join("target", "release", exe));

function fail(message: string): never {
  console.error(`release-smoke: ${message}`);
  process.exit(1);
}

if (!existsSync(bin)) {
  fail(`no binary at ${bin}: build it first with cargo build --release -p sokf`);
}

/** run runs the binary, checks its exit status, and returns the spawn result. */
function run(args: string[], expectStatus: number) {
  const r = spawnSync(bin, args, { encoding: "utf8" });
  if (r.error) {
    fail(`failed to run ${bin}: ${r.error.message}`);
  }
  if (r.status !== expectStatus) {
    console.error(r.stdout);
    console.error(r.stderr);
    fail(`\`sokf ${args.join(" ")}\` exited ${String(r.status)}, expected ${expectStatus}`);
  }
  return r;
}

// --- The version line, which the publish step also checks against the tag ---
const version = run(["--version"], 0).stdout.trim();
if (!/^sokf \d+\.\d+\.\d+/.test(version)) {
  fail(`unexpected --version output: ${version}`);
}

// --- info: the schema language and the embedded formats, which need no repository ---
if (!run(["info", "grammar"], 0).stdout.startsWith("grammar: tramlines\n")) {
  fail("info grammar does not print the schema language");
}
// The embedded layer holds the built-in types and no format.
const embedded = run(["info", "formats", "--layer", "embedded"], 0).stdout;
if (!embedded.includes("source: built-in") || !embedded.endsWith("\nregistry: {}\n")) {
  fail("info formats does not print the embedded registry");
}

// --- `sokf init`, then `sokf validate`: a store that `sokf init` creates
// --- passes (exit 0), and fails after the script adds a broken document (exit 1) ---
const repo = mkdtempSync(join(tmpdir(), "sokf-smoke-"));
try {
  const created = run(["--repo-root", repo, "init", "--scope", "smoke"], 0).stdout;
  if (
    created !==
    "created /knowledge/index.md\ncreated /knowledge/manifest.sokf.yaml\ncreated /knowledge/schemas/index.md\n"
  ) {
    fail(`unexpected init report: ${JSON.stringify(created)}`);
  }
  const clean = run(["--repo-root", repo, "validate"], 0);
  if (clean.stdout !== "0 errors, 0 warnings\n") {
    fail(`unexpected clean report: ${JSON.stringify(clean.stdout)}`);
  }

  // `sokf harness install` writes every part but the hooks, which are off
  // until a repository lists them in `with`, and a second install reports
  // every part that it writes as current.
  const installed = run(["--repo-root", repo, "harness", "install", "claude"], 0).stdout;
  if (
    installed !==
    "claude:\n  created /CLAUDE.md (instructions)\n  created /.claude/skills (skills)\n  skipped /.claude/settings.json (hooks)\n  created /.claude/settings.json (permissions)\n"
  ) {
    fail(`unexpected harness install report: ${JSON.stringify(installed)}`);
  }
  const again = run(["--repo-root", repo, "harness", "install", "claude"], 0).stdout;
  const parts = again.split("\n").filter((line) => line.startsWith("  "));
  const written = parts.filter((line) => !line.endsWith("(hooks)"));
  if (written.length === 0 || !written.every((line) => line.trimStart().startsWith("current "))) {
    fail(`after a second harness install, not every part is current: ${JSON.stringify(again)}`);
  }

  // `sokf new` writes the skeleton of a schema, updates the index that lists
  // it, and prints on stderr sokf's short text on writing a schema, which has
  // no example to name. `--json` gives the path of the new document and no
  // example, and writes nothing.
  const made = run(["--repo-root", repo, "new", "Schema", "--id", "schema-note", "--write"], 0);
  if (
    made.stdout !==
    "created /knowledge/schemas/note.schema.md\nupdated /knowledge/schemas/index.md\n"
  ) {
    fail(`unexpected new report: ${JSON.stringify(made.stdout)}`);
  }
  if (!made.stderr.startsWith("A Schema document holds its schema in one YAML fence")) {
    fail(`new prints no text on writing a schema: ${JSON.stringify(made.stderr)}`);
  }
  const drafted = run(["--repo-root", repo, "new", "Schema", "--id", "schema-draft", "--json"], 0);
  let draft: unknown;
  try {
    draft = JSON.parse(drafted.stdout);
  } catch (err) {
    fail(
      `new --json output is not valid JSON (${err instanceof Error ? err.message : String(err)}): ${JSON.stringify(drafted.stdout)}`,
    );
  }
  if (
    !isRecord(draft) ||
    draft.path !== "/knowledge/schemas/draft.schema.md" ||
    "example" in draft
  ) {
    fail(`unexpected new --json object: ${drafted.stdout}`);
  }
  if (existsSync(join(repo, "knowledge", "schemas", "draft.schema.md"))) {
    fail("new --json without --write wrote the document");
  }

  // The skeleton holds no example, so `sokf validate` reports each part that
  // is still to write, and passes once the writer writes them: the
  // description, the fence of a schema of a note with one paragraph, and the
  // example of a note beside the schema.
  const unfilled = run(["--repo-root", repo, "validate"], 1).stdout;
  if (
    !unfilled.includes("/knowledge/schemas/note.schema.md:5: error: frontmatter key `description`")
  ) {
    fail(`the unfilled schema is not reported: ${JSON.stringify(unfilled)}`);
  }
  const schema = join(repo, "knowledge", "schemas", "note.schema.md");
  const skeleton = readFileSync(schema, "utf8");
  if (!skeleton.endsWith("\ndescription:\n---\n")) {
    fail(`unexpected skeleton of a schema: ${JSON.stringify(skeleton)}`);
  }
  writeFileSync(
    schema,
    skeleton.replace(
      "\ndescription:\n",
      "\ndescription: A note with a title and one paragraph.\n",
    ) +
      [
        "",
        "````yaml",
        "line-limit: 40",
        "frontmatter:",
        "  type:",
        "    const: Note",
        "sections:",
        "  - heading: { from: title }",
        "    level: 1",
        "    blocks:",
        "      - kind: prose",
        "````",
        "",
      ].join("\n"),
  );
  writeFileSync(
    join(repo, "knowledge", "schemas", "note.example.md"),
    "---\ntype: Note\nid: shopping\ntitle: Shopping\n---\n\n# Shopping\n\nMilk, bread, and the good coffee.\n",
  );
  run(["--repo-root", repo, "validate", "--fix"], 0);
  if (run(["--repo-root", repo, "validate"], 0).stdout !== "0 errors, 0 warnings\n") {
    fail("the written schema does not validate");
  }

  // A document of the new type starts as a skeleton too, which names the
  // example to follow, and which `sokf validate` reports until its writer
  // writes the paragraph.
  const started = run(["--repo-root", repo, "new", "Note", "--id", "groceries", "--write"], 0);
  if (
    started.stderr !== "Write the document like the example in /knowledge/schemas/note.example.md\n"
  ) {
    fail(`new names no example of the note: ${JSON.stringify(started.stderr)}`);
  }
  if (!run(["--repo-root", repo, "validate"], 1).stdout.includes("/knowledge/groceries.md:")) {
    fail("the unfilled note is not reported");
  }
  const note = join(repo, "knowledge", "groceries.md");
  writeFileSync(note, `${readFileSync(note, "utf8")}\nEggs, and flour for the cake.\n`);
  run(["--repo-root", repo, "validate", "--fix"], 0);
  if (run(["--repo-root", repo, "validate"], 0).stdout !== "0 errors, 0 warnings\n") {
    fail("the written note does not validate");
  }

  writeFileSync(
    join(repo, "knowledge", "orphan.md"),
    "---\ntype: Orphan\nid: orphan\n---\n\n# Orphan\n",
  );
  const broken = run(["--repo-root", repo, "validate", "--json"], 1);
  let doc: unknown;
  try {
    doc = JSON.parse(broken.stdout);
  } catch (err) {
    fail(
      `--json output is not valid JSON (${err instanceof Error ? err.message : String(err)}): ${JSON.stringify(broken.stdout)}`,
    );
  }
  if (
    !isRecord(doc) ||
    !Array.isArray(doc.errors) ||
    doc.errors.length === 0 ||
    !Array.isArray(doc.fixes)
  ) {
    fail(`unexpected --json document: ${broken.stdout}`);
  }
  const errors: unknown[] = doc.errors;
  if (
    !errors.some(
      (e) =>
        isRecord(e) && e.path === "/knowledge/orphan.md" && String(e.message).includes("no schema"),
    )
  ) {
    fail(`the orphan type is not reported: ${broken.stdout}`);
  }
  // The generated index doesn't list the orphan document, so `sokf validate`
  // reports the index as stale.
  if (
    !errors.some(
      (e) => isRecord(e) && e.path === "/knowledge/index.md" && String(e.message).includes("stale"),
    )
  ) {
    fail(`the stale index is not reported: ${broken.stdout}`);
  }
} finally {
  rmSync(repo, { recursive: true, force: true });
}

// --- The man page and the shell completions, which the release archives include ---
const man = run(["man"], 0).stdout;
if (!man.includes(".TH sokf 1") || !man.includes(".SH COMMANDS")) {
  fail("man output is missing its expected sections");
}
if (!run(["completions", "bash"], 0).stdout.includes("_sokf()")) {
  fail("bash completions are missing the _sokf function");
}

// --- Failure paths: sokf exits 2 when the repository is missing and on a usage error ---
const noRepo = run(["--repo-root", join(tmpdir(), "sokf-smoke-definitely-missing"), "validate"], 2);
if (!noRepo.stderr.startsWith("error: ")) {
  fail(`a failed run did not print an error on stderr: ${JSON.stringify(noRepo.stderr)}`);
}
run(["--definitely-not-a-flag"], 2);

console.log(
  `release-smoke OK: ${bin} (${version}) validates a store, prints its grammar, and exits 0, 1, and 2`,
);
