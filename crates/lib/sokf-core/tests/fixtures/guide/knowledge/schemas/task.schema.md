---
type: Schema
id: schema-task
title: Task Schema
description: A task, laid out by state.
---

````yaml
line-limit: 0
root: /knowledge/tasks
prohibited-patterns:
  - pattern: '\bTODO\b'
    message: The text holds no TODO, because the task itself records what remains.
lifecycle:
  - key: state
    states: [open, done]
    path: true
frontmatter:
  type:
    const: Task
  id:
    template: "task-${:seq}-${:slug}"
  tags:
    list: true
    optional: true
    max: { soft: 3, when-at-limit: 'Keep the tags that a reader searches for.' }
  owner:
    optional: true
    only: { state: [open] }
links:
  - rel: depends-on
    to-type: Task
    min: 0
    max: { hard: 2, when-at-limit: 'Merge the tasks that this one waits for.' }
sections:
  - heading: { from: title }
    level: 1
    blocks:
      - kind: prose
        max: { soft: 1, when-at-limit: 'Put the details in the steps.' }
  - heading: Steps
    level: 2
    rule-id: steps
    only: { state: [open] }
    blocks:
      - kind: numbered-list
        each:
          pattern: '^[A-Z]'
          prohibited-patterns: [{pattern: '\bthen\b', message: 'A step holds no "then", because each step is one action.'}]
  - heading: Notes
    level: 3
    parent: steps
    optional: true
    only: { state: [open] }
    blocks:
      - kind: prose
  - heading: Outcome
    level: 2
    only: { state: [done] }
    blocks:
      - kind: prose
  - heading: Follow-up
    level: 2
    optional: true
    only: { state: [done] }
    blocks:
      - kind: bullet-list
        max: { hard: 3, when-at-limit: 'File a task for the rest.' }
````

A task records one piece of work for one person. It stays open while its work remains, and it says who does the work while it is open.

# ${title}

The opening says why the work matters and what it changes, in a sentence or two.

## Steps (open)

The steps come in the order in which the work is done, with one action in each.

### Notes (open)

The notes hold what a later step needs to know, such as where a tool is kept.

## Outcome (done)

The outcome says what the work delivered, in terms that the reader of the [first task][sokf:task-001-descale] would recognise.

## Follow-up (done)

The follow-up names the work that the task leaves, each piece as a task of its own.

<!-- sokf:links -->

[sokf:task-001-descale]: /knowledge/tasks/open/task-001-descale.md
