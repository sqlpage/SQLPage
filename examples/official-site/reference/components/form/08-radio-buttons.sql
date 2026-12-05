/*
Radio buttons

This example illustrates the use of the `radio` type.
The `name` parameter is used to group the radio buttons together.
The `value` parameter is used to set the value that will be submitted when the user selects the radio button.
The `label` parameter is used to display a friendly name for the radio button.
The `description` parameter is used to display a helper text near the radio button.

We could also save all the options in a database table, and then run a simple query like

```sql
SELECT 'form' AS component;
SELECT
    'radio' as type,
    'db' as name,
    option_name as label,
    option_id as value
FROM my_options;
```

Submitting the form opens the reference for the component selected in `$component`.
*/
select
    'form' as "component",
    '/component.sql' as "action",
    'GET' as "method";

select
    'component' as "name",
    'radio' as "type",
    'form' as "value",
    'Read user input in SQL' as "description",
    'Form' as "label";

select
    'component' as "name",
    'radio' as "type",
    'map' as "value",
    TRUE as "checked",
    'Display a map based on database data' as "description",
    'Map' as "label";

select
    'component' as "name",
    'radio' as "type",
    'chart' as "value",
    'Interactive plots of SQL query results' as "description",
    'Chart' as "label";
