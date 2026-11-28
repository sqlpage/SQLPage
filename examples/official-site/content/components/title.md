---
icon: letter-case-upper
since: 0.19.0
category: page-layout
summary: Add a heading and choose its level.
top:
  - name: center
    type: BOOLEAN
    description: Whether to center the title.
  - class
  - name: contents
    type: TEXT
    required: true
    description: A text to display.
  - id
  - name: level
    type: INTEGER
    description: Set the heading level (default level is 1)
---

`level` sets the HTML heading (`h1` through `h6`). Use level 1 for the page title, level 2 for sections, and level 3 for subsections so readers can navigate by heading.
