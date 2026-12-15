/*
A list with project actions

View a project or follow an action and confirm it. Changes belong to this browser.
*/
set states = case when json_valid(sqlpage.cookie('docs_projects')) then sqlpage.cookie('docs_projects') else '{}' end;
select 'list' as component, 'Sample projects' as title, true as compact;
select name as title, coalesce(json_extract($states, '$."' || id || '"'), initial_status) as description,
    '/examples/reference/record.sql?id=' || id as view_link,
    '/examples/reference/record.sql?action=edit&id=' || id as edit_link,
    '/examples/reference/record.sql?action=delete&id=' || id as delete_link, 'folder' as icon
from demo_projects order by id;
