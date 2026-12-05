/*
Embed a form in a modal

The button opens the dialog by its `id`. `embed` loads the form from another SQLPage file without its surrounding page shell.
*/
select
    'modal' as "component",
    'my_embed_form_modal' as "id",
    'Embedded form' as "title",
    TRUE as "large",
    '/examples/form.sql' as "embed";

select 'button' as "component";

select
    'Open a modal with a form' as "title",
    '#my_embed_form_modal' as "link";
