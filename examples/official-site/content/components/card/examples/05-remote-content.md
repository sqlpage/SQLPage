---
rows:
  - component: card
    title: Card with embedded remote content
    columns: 2
  - title: Embedded Chart
    embed: /examples/chart.sql
  - title: Embedded Video
    embed: https://www.youtube.com/embed/mXdgmSdaXkg
    allow: accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share
    embed_mode: iframe
    height: '350'
---

The first card embeds a SQLPage chart as a page fragment. The second embeds a video player in an iframe with its own `height` and `allow` attributes.
