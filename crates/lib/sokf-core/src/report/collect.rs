//! `Report` is the result of a run. This module orders it and serialises it
//! as CLI-4 specifies.

use schemars::JsonSchema;
use serde::Serialize;

use super::{Finding, FixOp};
use crate::{Error, Expr, RepoPath, Scope};

// sokf:begin report
/// `Report` holds the errors, the warnings, and the fixes of a run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// The errors, which `finish` orders by path, then by line, and on one
    /// line by the rules that raised them.
    pub errors: Vec<Finding>,
    /// The warnings, which `finish` orders as it orders the errors.
    pub warnings: Vec<Finding>,
    /// The fixes, which `finish` orders with the moves first, then the created
    /// files, then the rewritten files, each group by path.
    pub fixes: Vec<FixOp>,
}
// sokf:end report

impl Report {
    /// `push` adds a finding to the errors or to the warnings, according to its
    /// severity.
    pub fn push(&mut self, finding: Finding) {
        match finding.severity {
            super::Severity::Error => self.errors.push(finding),
            super::Severity::Warning => self.warnings.push(finding),
        }
    }

    /// `extend` adds every finding in `findings`, as `push` adds one.
    pub fn extend(&mut self, findings: impl IntoIterator<Item = Finding>) {
        for f in findings {
            self.push(f);
        }
    }

    /// `finish` orders the findings as `order` does, removes duplicate
    /// findings and fixes, and orders the fixes as CLI-4_AC-6 lists them.
    // sokf-implements: CLI-4_AC-6
    #[must_use]
    pub fn finish(mut self) -> Self {
        for list in [&mut self.errors, &mut self.warnings] {
            // Two findings that differ only in the line of their rule print
            // the same line, so the report keeps the one that comes first in
            // the order of one line. The first sort puts them side by side for
            // the removal.
            list.sort_by(|a, b| {
                (&a.path, a.line, &a.message, &a.criterion, a.rule_line).cmp(&(
                    &b.path,
                    b.line,
                    &b.message,
                    &b.criterion,
                    b.rule_line,
                ))
            });
            list.dedup_by(|b, a| {
                (&a.path, a.line, &a.message, &a.criterion)
                    == (&b.path, b.line, &b.message, &b.criterion)
            });
            list.sort_by(order);
        }
        // A report holds one warning that the formatter failed, whatever
        // the runs whose outputs it gathers said, and the reason that the
        // formatter doesn't start comes first (CLI-4_AC-49).
        // A warning that the formatter failed on a file names every file
        // that it failed on in the same way.
        let failed = |f: &Finding| f.criterion == crate::compare::WARNING;
        let mut kept = self
            .warnings
            .iter()
            .filter(|f| failed(f))
            .min_by_key(|f| !f.message.contains("doesn't start"))
            .cloned();
        if let Some(one) = kept.as_mut()
            && let Some((head, _)) = file_of(&one.message)
        {
            let mut files: Vec<String> = self
                .warnings
                .iter()
                .filter(|f| failed(f))
                .filter_map(|f| file_of(&f.message).filter(|(h, _)| *h == head))
                .map(|(_, file)| file.to_string())
                .collect();
            files.sort();
            files.dedup();
            one.message = format!("{head} {}", super::and_list(&files));
        }
        self.warnings.retain(|f| !failed(f));
        self.warnings.extend(kept);
        self.warnings.sort_by(order);
        self.fixes.sort_by(|a, b| fix_key(a).cmp(&fix_key(b)));
        self.fixes.dedup();
        self
    }

    /// `filter` returns a report of the findings in `scope`. It keeps every
    /// fix, whatever its path. A finding at an example belongs to the check
    /// of its schema, so a scope that holds the schema holds the example's
    /// findings too.
    // sokf-implements: CLI-4_AC-2
    #[must_use]
    pub fn filter(&self, scope: &Scope) -> Report {
        let keep = |list: &[Finding]| -> Vec<Finding> {
            list.iter()
                // The warning that the formatter failed explains the stale
                // blocks of any scope, so every run reports it.
                .filter(|f| {
                    scope.contains(&f.path)
                        || f.criterion == crate::compare::WARNING
                        || crate::walk::schema_of_example(&f.path)
                            .is_some_and(|s| scope.contains(&s))
                })
                .cloned()
                .collect()
        };
        Report {
            errors: keep(&self.errors),
            warnings: keep(&self.warnings),
            fixes: self.fixes.clone(),
        }
    }

    /// `has_errors` returns whether the run found an error.
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    /// `project` serialises the report as JSON and evaluates `expr` against the
    /// result (CLI-4_AC-14).
    // sokf-implements: CLI-4_AC-14
    // sokf-implements: CLI-4_AC-17
    pub fn project(&self, expr: &Expr) -> crate::Result<serde_json::Value> {
        let value = serde_json::to_value(self).map_err(|e| Error::Internal(e.to_string()))?;
        expr.eval(&value)
    }
}

/// `order` compares two findings as the report orders them: by path, then by
/// line (CLI-4_AC-9). On one line, the findings that no rule of a schema
/// raised come first, and the others follow their rules in the schema, by the
/// line of each rule, each group by message and then by criterion
/// (CLI-4_AC-119), as tramlines' own command orders them. The order depends on
/// the findings alone, not on the order in which a run gathers them, so a run
/// that reads some findings from the cache orders them as a run that makes
/// them all.
// sokf-implements: CLI-4_AC-9
// sokf-implements: CLI-4_AC-119
pub(crate) fn order(a: &Finding, b: &Finding) -> std::cmp::Ordering {
    (&a.path, a.line, a.rule_line, &a.message, &a.criterion).cmp(&(
        &b.path,
        b.line,
        b.rule_line,
        &b.message,
        &b.criterion,
    ))
}

/// `fix_key` returns the sort key of a fix: first its group (moves, then
/// created files, then rewritten files), then its path.
fn fix_key(op: &FixOp) -> (u8, &RepoPath) {
    match op {
        FixOp::Moved { from, .. } => (0, from),
        FixOp::Created { path } => (1, path),
        FixOp::Rewrote { path } => (2, path),
    }
}

/// `file_of` splits the message of a warning that the formatter failed on a
/// file into the words before the file and the file in backticks, where the
/// message ends with one.
fn file_of(message: &str) -> Option<(&str, &str)> {
    let at = message.rfind(" `")?;
    message
        .ends_with('`')
        .then(|| (&message[..at], &message[at + 1..]))
}

/// `ValidateReport` is the report that `sokf validate --json` prints. It holds every error,
/// every warning, and each repair by `--fix` (CLI-4_AC-12).
// `Report` serialises itself as a `ValidateReport`, and the tool publishes the schema of
// `ValidateReport`.
#[derive(Serialize, JsonSchema)]
#[schemars(title = "sokf validate report")]
pub struct ValidateReport {
    /// Every error, ordered by path, then by line, and on one line by the rules that raised them.
    errors: Vec<FindingJson>,
    /// Every warning, ordered by path, then by line, and on one line by the rules that raised them.
    warnings: Vec<FindingJson>,
    /// The repairs that `--fix` made: the moves first, then the created files, then the rewritten
    /// files, with each group ordered by path. The list is empty when the command runs without `--fix`.
    fixes: Vec<FixJson>,
    /// The number of errors, warnings, and fixes in the report.
    summary: SummaryJson,
}

/// The summary holds the number of errors, warnings, and fixes in the report. The line of counts
/// of the text output shows the same counts of errors and warnings (CLI-4_AC-31).
// sokf-implements: CLI-4_AC-31
#[derive(Serialize, JsonSchema)]
#[schemars(rename = "Summary")]
struct SummaryJson {
    /// The number of errors.
    errors: usize,
    /// The number of warnings.
    warnings: usize,
    /// The number of repairs that `--fix` made.
    fixes: usize,
}

/// One finding.
#[derive(Serialize, JsonSchema)]
#[schemars(rename = "Finding")]
struct FindingJson {
    /// The path of the file where the finding occurs, relative to the repository root and
    /// starting with `/`.
    path: String,
    /// The line of the finding in the file. It is absent when no line applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "usize")]
    line: Option<usize>,
    /// What is wrong, followed in parentheses by the key of the criterion that the file
    /// breaks, such as `SOKF_FORMAT_53` or `TLMD_152`. When a schema rule raises the finding,
    /// the id of the schema comes in parentheses before the key. When the finding has the place
    /// of the rule in the schema, that place comes in the parentheses too.
    message: String,
}

/// One repair that `--fix` made.
#[derive(Serialize, JsonSchema)]
#[serde(tag = "op", rename_all = "lowercase")]
#[schemars(rename = "Fix")]
enum FixJson {
    /// A file moved to the directory of its lifecycle state.
    Moved {
        /// The path before the move.
        from: String,
        /// The path after the move.
        to: String,
    },
    /// A file that `--fix` created, such as an index.
    Created {
        /// The file.
        path: String,
    },
    /// A file that `--fix` rewrote.
    Rewrote {
        /// The file.
        path: String,
    },
}

impl From<&Finding> for FindingJson {
    fn from(f: &Finding) -> Self {
        FindingJson {
            path: f.path.as_str().to_string(),
            line: f.line,
            message: super::message(f),
        }
    }
}

impl From<&FixOp> for FixJson {
    fn from(op: &FixOp) -> Self {
        match op {
            FixOp::Moved { from, to } => FixJson::Moved {
                from: from.as_str().to_string(),
                to: to.as_str().to_string(),
            },
            FixOp::Created { path } => FixJson::Created {
                path: path.as_str().to_string(),
            },
            FixOp::Rewrote { path } => FixJson::Rewrote {
                path: path.as_str().to_string(),
            },
        }
    }
}

impl From<&Report> for ValidateReport {
    fn from(r: &Report) -> Self {
        ValidateReport {
            errors: r.errors.iter().map(FindingJson::from).collect(),
            warnings: r.warnings.iter().map(FindingJson::from).collect(),
            fixes: r.fixes.iter().map(FixJson::from).collect(),
            summary: SummaryJson {
                errors: r.errors.len(),
                warnings: r.warnings.len(),
                fixes: r.fixes.len(),
            },
        }
    }
}

// sokf-implements: CLI-4_AC-12
// sokf-implements: CLI-4_AC-13
impl Serialize for Report {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        ValidateReport::from(self).serialize(s)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Severity;

    fn p(s: &str) -> RepoPath {
        RepoPath::parse(s).unwrap()
    }

    fn finding(path: &str, line: Option<usize>, msg: &str) -> Finding {
        Finding::error(p(path), line, "SOKF_FORMAT_53", msg)
    }

    #[test]
    fn json_has_the_shape_of_the_tool_spec() {
        let mut r = Report::default();
        r.push(finding("/knowledge/a.md", Some(41), "x"));
        r.push(Finding::warning(p("/b.md"), None, "SOKF_VALIDATION_4", "w"));
        r.fixes.push(FixOp::Rewrote {
            path: p("/knowledge/a.md"),
        });
        r.fixes.push(FixOp::Moved {
            from: p("/k/open/i.md"),
            to: p("/k/closed/i.md"),
        });
        r.fixes.push(FixOp::Created {
            path: p("/k/closed/index.md"),
        });
        let r = r.finish();
        let json = serde_json::to_value(&r).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "errors": [{"path": "/knowledge/a.md", "line": 41, "message": "x (SOKF_FORMAT_53)"}],
                "warnings": [{"path": "/b.md", "message": "w (SOKF_VALIDATION_4)"}],
                "fixes": [
                    {"op": "moved", "from": "/k/open/i.md", "to": "/k/closed/i.md"},
                    {"op": "created", "path": "/k/closed/index.md"},
                    {"op": "rewrote", "path": "/knowledge/a.md"}
                ],
                "summary": {"errors": 1, "warnings": 1, "fixes": 3}
            })
        );
        assert!(r.has_errors());
        assert!(!Report::default().has_errors());
        let expr = Expr::compile("errors[].path").unwrap();
        assert_eq!(
            r.project(&expr).unwrap(),
            serde_json::json!(["/knowledge/a.md"])
        );
        assert_eq!(
            r.project(&Expr::compile("length(warnings)").unwrap())
                .unwrap(),
            serde_json::json!(1)
        );
    }

    // Two findings that differ only in the line of their rule print one
    // line, and the report keeps the one of no rule, which comes first on
    // its line.
    // sokf-tests: CLI-4_AC-119
    #[test]
    fn of_two_findings_that_print_alike_the_one_of_no_rule_stays() {
        let mut r = Report::default();
        r.push(finding("/k/a.md", Some(3), "x").of_rule(5));
        r.push(finding("/k/a.md", Some(3), "x"));
        r.push(finding("/k/a.md", Some(3), "y").of_rule(2));
        let r = r.finish();
        let kept: Vec<_> = r
            .errors
            .iter()
            .map(|f| (f.message.as_str(), f.rule_line))
            .collect();
        assert_eq!(kept, [("x", None), ("y", Some(2))]);
    }

    #[test]
    fn filter_keeps_findings_in_scope_and_every_fix() {
        let mut r = Report::default();
        r.push(finding("/k/a.md", None, "x"));
        r.push(finding("/other.md", None, "y"));
        r.push(Finding::warning(
            p("/k/b.md"),
            None,
            "SOKF_VALIDATION_4",
            "w",
        ));
        r.fixes.push(FixOp::Rewrote {
            path: p("/other.md"),
        });
        let mut scope = Scope::default();
        scope.dirs.insert(p("/k"));
        let filtered = r.filter(&scope);
        assert_eq!(filtered.errors.len(), 1);
        assert_eq!(filtered.warnings.len(), 1);
        assert_eq!(filtered.fixes.len(), 1);
        assert_eq!(r.filter(&Scope::all()), r);
    }

    fn arb_finding() -> impl Strategy<Value = Finding> {
        (
            prop::sample::select(vec!["/a.md", "/b/c.md", "/b/a.md", "/z.md"]),
            prop::option::of(1usize..5),
            prop::sample::select(vec!["m1", "m2"]),
            any::<bool>(),
            prop::option::of(1usize..4),
        )
            .prop_map(|(path, line, msg, warn, rule_line)| {
                let severity = if warn {
                    Severity::Warning
                } else {
                    Severity::Error
                };
                Finding {
                    rule_line,
                    ..Finding::new(p(path), line, severity, "SOKF_FORMAT_53", msg)
                }
            })
    }

    /// `printed` returns what the report prints of a finding, which leaves
    /// out the line of its rule.
    fn printed(f: &Finding) -> (&RepoPath, Option<usize>, Severity, &str, &str) {
        (&f.path, f.line, f.severity, &f.criterion, &f.message)
    }

    // The findings of one line follow the lines of their rules, with the
    // findings of no rule before them, by message, whatever the order in which
    // the report gathered them, and two findings that print the same line
    // count as one.
    // sokf-tests: CLI-4_AC-6
    // sokf-tests: CLI-4_AC-9
    // sokf-tests: CLI-4_AC-119
    proptest! {
        #![proptest_config(crate::proptest_cases::cases(256))]

        #[test]
        fn finish_orders_by_path_then_line_and_dedups(findings in prop::collection::vec(arb_finding(), 0..12)) {
            let mut r = Report::default();
            r.extend(findings.clone());
            r.fixes.push(FixOp::Rewrote { path: p("/z.md") });
            r.fixes.push(FixOp::Moved { from: p("/b.md"), to: p("/c.md") });
            r.fixes.push(FixOp::Rewrote { path: p("/a.md") });
            r.fixes.push(FixOp::Created { path: p("/z/index.md") });
            r.fixes.push(FixOp::Moved { from: p("/a.md"), to: p("/c.md") });
            r.fixes.push(FixOp::Created { path: p("/c/index.md") });
            let r = r.finish();
            for list in [&r.errors, &r.warnings] {
                for w in list.windows(2) {
                    prop_assert!((&w[0].path, w[0].line) <= (&w[1].path, w[1].line));
                    if (&w[0].path, w[0].line) == (&w[1].path, w[1].line) {
                        prop_assert!(
                            (w[0].rule_line, &w[0].message) <= (w[1].rule_line, &w[1].message),
                            "{:?}",
                            list
                        );
                    }
                    prop_assert_ne!(printed(&w[0]), printed(&w[1]));
                }
            }
            prop_assert!(r.errors.iter().all(|f| f.severity == Severity::Error));
            prop_assert!(r.warnings.iter().all(|f| f.severity == Severity::Warning));
            let mut expected: Vec<_> = findings.iter().map(printed).collect();
            expected.sort();
            expected.dedup();
            prop_assert_eq!(r.errors.len() + r.warnings.len(), expected.len());
            let mut reversed = Report::default();
            reversed.extend(findings.iter().rev().cloned());
            let reversed = reversed.finish();
            prop_assert_eq!(&reversed.errors, &r.errors);
            prop_assert_eq!(&reversed.warnings, &r.warnings);
            prop_assert_eq!(&r.fixes, &vec![
                FixOp::Moved { from: p("/a.md"), to: p("/c.md") },
                FixOp::Moved { from: p("/b.md"), to: p("/c.md") },
                FixOp::Created { path: p("/c/index.md") },
                FixOp::Created { path: p("/z/index.md") },
                FixOp::Rewrote { path: p("/a.md") },
                FixOp::Rewrote { path: p("/z.md") },
            ]);
        }
    }

    // sokf-tests: CLI-4_AC-12
    proptest! {
        #![proptest_config(crate::proptest_cases::cases(256))]

        #[test]
        fn json_shape_and_finding_round_trip(findings in prop::collection::vec(arb_finding(), 0..6)) {
            let mut r = Report::default();
            r.extend(findings.clone());
            let text = serde_json::to_string(&r).unwrap();
            let e = text.find("\"errors\":").unwrap();
            let w = text.find("\"warnings\":").unwrap();
            let f = text.find("\"fixes\":").unwrap();
            let sum = text.find("\"summary\":").unwrap();
            prop_assert!(e < w && w < f && f < sum, "{text}");
            let json: serde_json::Value = serde_json::from_str(&text).unwrap();
            let obj = json.as_object().unwrap();
            prop_assert_eq!(obj.len(), 4);
            prop_assert_eq!(obj["summary"]["errors"].as_u64(), Some(r.errors.len() as u64));
            for entry in obj["errors"].as_array().unwrap().iter().chain(obj["warnings"].as_array().unwrap()) {
                let e = entry.as_object().unwrap();
                prop_assert!(e.contains_key("path") && e.contains_key("message"));
                prop_assert!(e["path"].as_str().unwrap().starts_with('/'));
                prop_assert!(e.keys().all(|k| k == "path" || k == "line" || k == "message"));
            }
            // A finding's JSON keeps the line of its rule, so a finding that
            // the store gives back equals the finding made fresh.
            for f in findings {
                let back: Finding = serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
                prop_assert_eq!(back, f);
            }
        }
    }

    // The warnings that the formatter failed on files make one warning that
    // names every such file, and a warning that it doesn't start comes before
    // them (CLI-4_AC-49).
    // sokf-tests: CLI-4_AC-49
    #[test]
    fn the_warnings_of_a_formatter_name_every_file_once() {
        let warning = |message: &str| {
            super::Finding::warning(
                crate::RepoPath::parse("/.sokf/config.toml").unwrap(),
                None,
                crate::compare::WARNING,
                message,
            )
        };
        let mut report = Report::default();
        report
            .warnings
            .push(warning("the formatter fmt fails on `/src/b.css`"));
        report
            .warnings
            .push(warning("the formatter fmt fails on `/src/a.css`"));
        report
            .warnings
            .push(warning("the formatter fmt fails on `/src/a.css`"));
        let report = report.finish();
        assert_eq!(report.warnings.len(), 1, "{:?}", report.warnings);
        assert_eq!(
            report.warnings[0].message,
            "the formatter fmt fails on `/src/a.css` and `/src/b.css`"
        );
        let mut report = Report::default();
        report
            .warnings
            .push(warning("the formatter fmt fails on `/src/b.css`"));
        report.warnings.push(warning(
            "the formatter fmt doesn't start: `fmt` names no file",
        ));
        let report = report.finish();
        assert_eq!(report.warnings.len(), 1, "{:?}", report.warnings);
        assert!(report.warnings[0].message.contains("doesn't start"));
    }
}
