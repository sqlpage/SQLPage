---
rows:
  - component: table
    embed: Chart
  - Starting number: 7
    Chart: /examples/chart.sql?n=7&color=blue
  - Starting number: 13
    Chart: /examples/chart.sql?n=13&color=green
---

`embed: Chart` names the column to render. Each row supplies its own chart URL in `Chart`; an empty value leaves that cell empty. The browser requests each populated cell separately.
