/*
A list with action links, icons, and colors
*/
select
    'list' as "component",
    'Top SQLPage features' as "title",
    TRUE as "compact";

select
    'Authentication' as "title",
    '/component.sql?component=authentication' as "link",
    'Authenticate users with a login form or HTTP basic authentication' as "description",
    'red' as "color",
    'lock' as "icon",
    TRUE as "active",
    '/component.sql?component=authentication#component' as "view_link";

select
    'Editing data' as "title",
    '/component.sql?component=form' as "link",
    'SQLPage makes it easy to UPDATE, INSERT and DELETE data in your database tables' as "description",
    'blue' as "color",
    'database' as "icon",
    '/examples/show_variables.sql?action=edit&feature=form' as "edit_link",
    '/examples/show_variables.sql?action=delete&feature=form' as "delete_link";

select
    'API' as "title",
    '/component.sql?component=json' as "link",
    'Generate a REST API from a single SQL query to connect with other applications and services' as "description",
    'green' as "color",
    'plug-connected' as "icon",
    '/examples/show_variables.sql?action=edit&feature=json' as "edit_link",
    '/examples/show_variables.sql?action=delete&feature=json' as "delete_link";
