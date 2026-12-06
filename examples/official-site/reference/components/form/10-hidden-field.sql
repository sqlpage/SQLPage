/*
Submit a hidden record ID

The form sends the project ID along with the visible confirmation. The handler uses that ID to read the project name.
*/
select 'form' as component, '/reference/components/form/10-hidden-field.sql' as action, 'Confirm selection' as validate;
select 'hidden' as type, 'project_id' as name, id as value from demo_projects order by id limit 1;
select 'text' as type, 'confirmation' as name, 'Type confirm to select the project' as label, true as required;
select 'alert' as component, 'Selected project: ' || name as title from demo_projects
where id = cast(:project_id as integer) and :confirmation = 'confirm';
select 'alert' as component, 'Type confirm and submit again.' as title
where :confirmation is not null and :confirmation <> 'confirm';
