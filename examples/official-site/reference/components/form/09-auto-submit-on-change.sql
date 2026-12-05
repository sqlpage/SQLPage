/*
Reload the page when a field changes

The form will be automatically submitted when the user changes any of its fields, and the page will be reloaded with the new value.
The validation button is removed.
*/
select
    'form' as "component",
    'GET' as "method",
    '/component.sql' as "action",
    TRUE as "auto_submit";

select
    'component' as "name",
    'select' as "type",
    FALSE as "autocomplete",
    JSON('{"label":"Form","value":"form","selected":true}') as "options",
    JSON('{"label":"Map","value":"map"}') as "options",
    JSON('{"label":"Chart","value":"chart"}') as "options",
    'Choose a component to view its documentation. No need to click a button, the page will be reloaded automatically.' as "description",
    'Component' as "label";
