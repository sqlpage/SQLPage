/*
A query workspace status bar

A query workspace shows the database connection, row count, and a link to the function reference. Omit `fixed` to pin this bar to the bottom of the screen.
*/
select 'table' as component;
select name, plan from customers order by name;
select 'status_bar' as component, false as fixed, 'Query status' as label;
select 'Connected' as title, 'database' as icon, 'green' as color;
select count(*) || ' rows' as title from customers;
select 'SQL functions' as title, 'book' as icon, '/functions.sql' as link;
