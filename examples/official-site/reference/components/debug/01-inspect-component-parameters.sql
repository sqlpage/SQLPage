/*
Inspect the parameters passed to a component

At any time, if you are confused about what data you are passing to a component, just replace the component name with 'debug' to see all the parameters that are passed to it.
*/
select
    'debug' as "component",
    TRUE as "my_top_level_property";

select
    'y' as "x",
    42 as "z";

select
    'b' as "a",
    NULL as "c";
