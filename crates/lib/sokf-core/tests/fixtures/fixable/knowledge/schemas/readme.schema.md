---
type: Schema
id: schema-readme
title: Readme Schema
description: The repository readme.
---

````yaml
line-limit: 0
additional-files: /README.md
sections:
  - heading: sokf fixture
    level: 1
    blocks:
      - kind: prose
  - heading: Usage
    level: 2
    blocks:
      - kind: include
        source-pattern: '^/src/.*\.rs#'
````
