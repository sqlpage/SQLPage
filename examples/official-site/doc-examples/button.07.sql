/*
Submit one form to different pages

Multiple buttons sending the same form to different pages.

We use `'' AS validate` to remove the submit button from inside the form itself,
and instead use the button component to submit the form to pages with different GET variables.

In the target page, we could then use the GET variable `$action` to determine what to do with the form data.
*/
select
    'form' as "component",
    'poem' as "id",
    '' as "validate";

select
    'textarea' as "type",
    'Poem' as "name",
    'Write a poem' as "placeholder";

select 'button' as "component";

select
    '/examples/show_variables.sql?action=save' as "link",
    'poem' as "form",
    'primary' as "color",
    'Save' as "title";

select
    '/examples/show_variables.sql?action=preview' as "link",
    'poem' as "form",
    'yellow' as "outline",
    'Preview' as "title";
