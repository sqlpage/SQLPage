/*
A single-select field

The query builds the option labels and values from the fruit table. Submit to inspect the selected ID.
*/
select
    'form' as "component",
    '/examples/show_variables.sql' as "action";

select
    'Fruit' as "name",
    'select' as "type",
    'Select a fruit...' as "empty_option",
    json_group_array(json_object('label', name, 'value', id) order by name) as options
from demo_fruits;
