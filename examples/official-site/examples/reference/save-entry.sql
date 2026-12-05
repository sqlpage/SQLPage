select 'redirect' as component, '/examples/reference/entries.sql' as link
where sqlpage.request_method() <> 'POST' or length(trim(coalesce(:name, ''))) not between 1 and 60;
set token = coalesce((select token from demo_entries where token = sqlpage.cookie('docs_entry')), sqlpage.random_string(32));
delete from demo_entries where updated_at < datetime('now', '-1 day');
insert into demo_entries(token, name) values ($token, trim(:name))
on conflict(token) do update set name = excluded.name, updated_at = current_timestamp;
select 'cookie' as component, 'docs_entry' as name, $token as value, 86400 as max_age,
    false as secure;
select 'redirect' as component, '/examples/reference/entries.sql' as link;
