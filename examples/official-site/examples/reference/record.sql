set states = case when json_valid(sqlpage.cookie('docs_projects')) then sqlpage.cookie('docs_projects') else '{}' end;
set record_id = (select id from demo_projects where id = cast($id as integer));
set key = '$."' || $record_id || '"';
set state = coalesce(json_extract($states, $key), (select initial_status from demo_projects where id = $record_id));
set next_state = case when :operation = 'delete' then 'Removed' when :operation = 'use' then 'In use'
    when :operation = 'restore' then 'Available' end;
select 'cookie' as component, 'docs_projects' as name, json_set($states, $key, $next_state) as value, false as secure
where $record_id is not null and $next_state is not null;
select 'redirect' as component, '/examples/reference/record.sql?id=' || $record_id as link
where $next_state is not null and $record_id is not null;

select 'text' as component, name as title, 'Status: ' || $state as contents from demo_projects where id = $record_id;
select 'form' as component, 'Apply to this project' as validate
where $record_id is not null;
select 'operation' as name, 'Action' as label, 'select' as type,
    json_array(json_object('label', 'Start using', 'value', 'use'),
               json_object('label', 'Remove', 'value', 'delete'),
               json_object('label', 'Restore', 'value', 'restore')) as options,
    case $action when 'delete' then 'delete' when 'restore' then 'restore' else 'use' end as value;
select 'text' as component,
    '[Back to the list](/component.sql?component=list#example-4) | [Back to the table](/component.sql?component=table#example-11)' as contents_md;
