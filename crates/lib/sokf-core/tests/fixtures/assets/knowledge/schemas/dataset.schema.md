---
type: Schema
id: schema-dataset
title: Dataset Schema
description: A CSV file and its description.
---

````yaml
line-limit: 0
frontmatter:
  type:
    const: Dataset
  resource: {}
asset-files: ["/knowledge/data/**/*.csv"]
preamble:
  blocks:
    - kind: prose
      max: { hard: 1, when-at-limit: "Put the meaning of each column in the data itself." }
    - kind: include
      repeat: true
````
