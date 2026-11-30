---
type: Grammar
id: beacon-grammar
title: "Beacon rules: usage guide"
description: How to write the alert rules of Beacon one construct at a time, from the alerts and their conditions to the runbooks, with the common mistakes and every keyword at the end.
resource: /spec/beacon.grammar.yaml
version: "0.3"
---

# Beacon rules: usage guide

This guide is for anyone who writes the alert rules of Beacon, the monitor that pages the on-call engineer when a service goes wrong.

Beacon reads its rules from `rules.beacon`, a text file in the repository of each service, and `beacon.grammar.yaml` defines the language of that file. This guide explains the language one construct at a time, each with a rule that it accepts, and ends with the mistakes that writers make most often and a table of every keyword. The [Beacon rules specification][sokf:beacon-rules-spec] defines what Beacon does with a rule once it has read it, which the grammar leaves out. Where this guide and the grammar differ, the grammar is right.

- [1. Rules files](#1)
- [2. Alerts](#2)
- [3. Conditions](#3)
- [4. Durations](#4)
- [5. Severity](#5)
- [6. Runbooks](#6)
- [7. Pitfalls](#7)
- [8. Reference](#8)

## <a id="1"></a>1. Rules files

A rules file starts with the version of the language that it targets, and then holds one alert after another, with a blank line between two alerts:

```beacon
beacon 0.3

alert queue-backlog
  when jobs.queued > 500 for 10m
  severity page
```

A line that begins with `#` is a comment, and Beacon ignores it.

## <a id="2"></a>2. Alerts

An alert begins with `alert` and a name, a slug that no other alert of the file has, because a page names its alert. Each line after it starts with two spaces and a keyword:

- `when` gives the condition that fires the alert (§3).
- `severity` says whether the alert pages someone or opens a ticket (§5).
- `runbook` links the page to the steps that fix the problem (§6).

An alert has one `when` line and one `severity` line, in that order, and at most one `runbook` line after them.

## <a id="3"></a>3. Conditions

A condition compares a metric with a number: `when`, the name of the metric, an operator, and the number. The operators are `>`, `>=`, `<`, `<=`, and `==`, and Beacon checks every condition once a minute:

```beacon
when worker.claims_per_minute < 1
```

The metrics are those that the service exports, so their names come from the service's dashboard, not from the grammar.

## <a id="4"></a>4. Durations

A condition can end with `for` and a duration, such as `for 10m`, and the alert then fires only once the condition has held for that long. A duration is a whole number and a unit, `m` or `h`. Beacon times a condition in three steps:

1. Beacon finds the condition true, and starts a timer.
2. At each check while the condition holds, Beacon compares the timer with the duration.
3. When the timer reaches the duration, Beacon fires the alert. When the condition stops holding first, Beacon stops the timer and sets it back to zero.

## <a id="5"></a>5. Severity

`severity page` wakes the on-call engineer, and `severity ticket` opens a ticket for the next working day.

> Write `ticket` unless someone has to act within the hour, because an engineer who is woken for nothing soon stops trusting the pages.

## <a id="6"></a>6. Runbooks

`runbook` and a URL link the page to the steps that fix the problem, so that the engineer who is paged starts from them:

```beacon
runbook https://runbooks.example.com/queue-backlog
```

## <a id="7"></a>7. Pitfalls

- Two alerts with the same name stop the whole file from loading, and the error names both lines.
- A condition without `for` fires at the first check that finds it true, so a single high reading pages someone.
- `level`, the keyword that 0.1 used for the severity, is no longer part of the language, and a file that still writes it fails to load.

## <a id="8"></a>8. Reference

The following table lists every keyword of the language:

| Keyword    | Where                  | Meaning                                              |
| ---------- | ---------------------- | ---------------------------------------------------- |
| `beacon`   | The first line         | The version of the language that the file targets.   |
| `alert`    | The start of an alert  | The name of the alert.                               |
| `when`     | An alert               | The condition that fires the alert.                  |
| `for`      | The end of a condition | How long the condition holds before the alert fires. |
| `severity` | An alert               | `page` or `ticket`.                                  |
| `runbook`  | An alert               | The URL that the page links to.                      |

<!-- sokf:links -->

[sokf:beacon-rules-spec]: /spec/beacon-rules-spec.md
