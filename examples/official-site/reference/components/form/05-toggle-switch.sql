/*
A toggle switch

A toggle switch in an HTML form is a user interface element that allows users to switch between two states, typically "on" and "off." It visually resembles a physical switch and is often used for settings or options that can be enabled or disabled.
*/
select 'form' as "component";

select
    'switch' as "type",
    'Dark theme' as "label",
    'dark' as "name",
    'Enable dark theme' as "description";

select
    'switch' as "type",
    'A required toggle switch' as "label",
    'my_checkbox' as "name",
    TRUE as "required",
    TRUE as "checked";

select
    'switch' as "type",
    'A disabled toggle switch' as "label",
    'my_field' as "name",
    TRUE as "disabled";
