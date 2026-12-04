/*
A full-featured notification message with multiple links
*/
select
    'alert' as "component",
    'Your dashboard is ready!' as "title",
    'analyze' as "icon",
    'teal' as "color",
    TRUE as "dismissible",
    'Your public web dashboard was successfully created.' as "description";

select
    'dashboard.sql' as "link",
    'View your dashboard' as "title";

select
    'index.sql' as "link",
    'Back to home' as "title",
    'secondary' as "color";
