/*
Submit one form to different pages

Multiple buttons sending the same form to different pages.

We use `'' AS validate` to remove the submit button from inside the form itself,
and instead use the button component to submit the form to pages with different GET variables.

Preview displays the submitted poem. Save stores it in this browser, where the saved-poem link can read it on the next visit.
*/
select
    'form' as "component",
    'poem' as "id",
    '' as "validate";

select
    'textarea' as "type",
    'poem' as "name",
    true as required,
    200 as maxlength,
    'Write a poem' as "placeholder";

select 'button' as "component";

select
    '/examples/reference/poem.sql?action=save' as "link",
    'poem' as "form",
    'primary' as "color",
    'Save' as "title";

select
    '/examples/reference/poem.sql?action=preview' as "link",
    'poem' as "form",
    'yellow' as "outline",
    'Preview' as "title";
