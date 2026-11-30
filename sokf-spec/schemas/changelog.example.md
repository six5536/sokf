---
type: Changelog
id: beacon-changelog
title: Beacon rules changelog
description: The change history of the specification of Beacon's alert rules, one section for each version, newest first.
links:
  - rel: part-of
    to: beacon-rules-spec
---

# Beacon rules changelog

This changelog records the versions of the [Beacon rules specification][sokf:beacon-rules-spec], which states how an operator writes the rules that decide when Beacon pages someone and when it opens a ticket instead.

- [Notes](#notes)
- [0.3](#03)
- [0.2](#02)
- [0.1](#01)

## Notes

Before 1.0, a minor version can break a rules file written for the version before it, and its section says how. From 1.0, a minor version only adds to the specification, and only a major version can break a rules file. A rules file declares the version that it targets in its first line, `beacon 0.3` (§2).

## 0.3

This version adds durations in hours and a link from an alert to its runbook. A rules file written for 0.2 still conforms, because both additions are optional.

- Durations (§4): the `for` clause of a condition takes hours as well as minutes, as in `for 2h` (BEACON_14).
- Runbooks (§6): an alert can end with a `runbook` line, which gives the URL that the page links to (BEACON_31). An alert without one pages as before.

## 0.2

This version renames the severity of an alert, which breaks every rules file written for 0.1.

- Severity (§5): the `level` line of an alert becomes `severity`, and its values become `page` and `ticket` in place of `1` and `2` (BEACON_20). Beacon refuses to load a rules file that still writes `level`, and its error names the line.
- Lower case (§5): amended after the release of 0.2. BEACON_22 now says that Beacon reads `page` and `ticket` in lower case only, as every release of 0.2 already did.

## 0.1

This is the first version of the specification.

<!-- sokf:links -->

[sokf:beacon-rules-spec]: /spec/beacon-rules-spec.md
