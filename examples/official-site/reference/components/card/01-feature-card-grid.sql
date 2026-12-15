/*
A card grid of SQLPage features

A beautiful card grid with bells and whistles, showing examples of SQLPage features.
*/
select
    'card' as "component",
    'Popular SQLPage features' as "title",
    2 as "columns";

select
    'Download as spreadsheet' as "title",
    '/component.sql?component=csv#component' as "link",
    'Using the CSV component, you can download your data as a spreadsheet.' as "description",
    'file-plus' as "icon",
    'green' as "color",
    'SQLPage can both [read](/component.sql?component=form#component) and [write](/component.sql?component=csv#component) **CSV** files.' as "footer_md";

select
    'Custom components' as "title",
    '/custom_components.sql' as "link",
    'If you know some HTML, you can create your own components for your application.' as "description",
    'code' as "icon",
    'orange' as "color",
    'You can look at the [source of the official components](https://github.com/sqlpage/SQLPage/tree/main/sqlpage/templates) for inspiration.' as "footer_md";
