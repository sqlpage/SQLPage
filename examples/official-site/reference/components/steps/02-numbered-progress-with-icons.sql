/*
A progress indicator with custom color, auto-generated step numbers, icons, and description tooltips
*/
select
    'steps' as "component",
    TRUE as "counter",
    'purple' as "color";

select
    'Registration form' as "title",
    'forms' as "icon",
    'https://github.com/sqlpage/SQLPage' as "link",
    'Initial account data creation.' as "description";

select
    'Email confirmation' as "title",
    'mail' as "icon",
    'https://sql-page.com' as "link",
    'Confirm your email by clicking on a link in a validation email.' as "description";

select
    'ID verification' as "title",
    'Checking personal information' as "description",
    'user' as "icon",
    '#' as "link";

select
    'Final account approval' as "title",
    'ophir.dev' as "description",
    'https://ophir.dev/' as "link",
    'eye-check' as "icon",
    TRUE as "active";

select
    'Account creation' as "title",
    'check' as "icon";
