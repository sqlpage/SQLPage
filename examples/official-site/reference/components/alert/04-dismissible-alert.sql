/*
A dismissible alert

`close_label` gives the close button an accessible name.
*/
select
    'alert' as "component",
    'Alert' as "title",
    'alert-circle' as "icon",
    'red' as "color",
    TRUE as "important",
    TRUE as "dismissible",
    'Dismiss this alert' as "close_label",
    'SQLPage is entirely free and open source.' as "description",
    'https://github.com/sqlpage/SQLPage' as "link",
    'See source code' as "link_text";
