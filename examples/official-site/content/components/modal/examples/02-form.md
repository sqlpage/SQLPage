---
rows:
  - component: modal
    id: my_embed_form_modal
    title: Embedded form
    large: true
    embed: /examples/form.sql
  - component: button
  - title: Open a modal with a form
    link: '#my_embed_form_modal'
---

The button opens the dialog by its `id`. `embed` loads the form from another SQLPage file without its surrounding page shell.
