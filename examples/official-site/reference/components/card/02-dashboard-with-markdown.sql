/*
A dashboard with Markdown descriptions

You can use cards to display a dashboard with quick access to important information. Use [markdown](https://www.markdownguide.org/basic-syntax) to format the text.
*/
select
    'card' as "component",
    4 as "columns";

select
    '**152** sales today' as "description_md",
    TRUE as "active",
    'currency-euro' as "icon";

select
    '**13** new users' as "description_md",
    'user-plus' as "icon",
    'green' as "color";

select
    '**2** complaints' as "description_md",
    'alert-circle' as "icon",
    'danger' as "color",
    '/examples/show_variables.sql?action=view_complaints' as "link",
    'red-lt' as "background_color";

select
    '**1** pending support request' as "description_md",
    'mail-question' as "icon",
    'warning' as "color";
