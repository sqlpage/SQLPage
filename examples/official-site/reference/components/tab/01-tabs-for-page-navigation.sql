/*
Switch between projects and tasks

Choose a tab. Its URL selects both the active tab and the query that supplies the table.
*/
set tab = case when $tab = 'Tasks' then 'Tasks' else 'Projects' end;

select 'tab' as component;
with tabs(name) as (values ('Projects'), ('Tasks'))
select name as title, name = $tab as active,
    sqlpage.link('/reference/components/tab/01-tabs-for-page-navigation.sql', json_object('tab', name)) as link
from tabs;

select 'table' as component;
select name as Project from demo_projects where $tab = 'Projects' order by id;
select task as Task from demo_tasks where $tab = 'Tasks' order by id;
