/*
Single select with remote search

The form starts with Form selected using `value` and `options`. Search for a component and select it to replace that value. The form submits one string named `component`.
*/
select
    'form' as "component",
    '/examples/show_variables.sql' as "action",
    'Reset' as "reset";

select
    'component' as "name",
    'select' as "type",
    'form' as "value",
    JSON('[{"label":"Form","value":"form"}]') as "options",
    '/examples/from_component_options_source.sql?category=component' as "options_source",
    'Search for one component, such as map or form.' as "description";
