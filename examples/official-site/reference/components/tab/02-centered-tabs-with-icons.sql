/*
Centered navigation tabs with icons

Choose a tab. Its URL selects both the active tab and the query that supplies the table.
*/
set tab = case when $tab = 'Tasks' then 'Tasks' else 'Projects' end;

select 'tab' as component, true as center;
with tabs(name, icon, description) as (values ('Projects', 'folder', 'Projects in the sample workspace'), ('Tasks', 'checklist', 'Tasks in the sample workspace'))
select name as title, name = $tab as active,
    sqlpage.link('/reference/components/tab/02-centered-tabs-with-icons.sql', json_object('tab', name)) as link, icon, description, case when name = $tab then 'body' end as color
from tabs;

select 'table' as component;
select name as Project from demo_projects where $tab = 'Projects' order by id;
select task as Task from demo_tasks where $tab = 'Tasks' order by id;
