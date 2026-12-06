select 'redirect' as component,
    'component_not_found.sql' || coalesce('?component=' || sqlpage.url_encode($component), '') as link
where not exists (select 1 from component where name = $component);

select 'http_header' as component,
    case when $component in ('list', 'table') or sqlpage.request_method() <> 'GET' then 'private, no-store'
        else 'public, max-age=600, stale-while-revalidate=3600, stale-if-error=86400' end as "Cache-Control",
    printf('<%s>; rel="canonical"', sqlpage.link('component', json_object('component', $component))) as "Link";

select 'dynamic' as component, sqlpage.run_sql('sqlpage/docs-reference.sql', json_object(
    'kind', 'component', 'name', $component
)) as properties;

select 'title' as component, 2 as level, 'Examples' as contents, 'examples' as id
where exists (select 1 from example where component = $component);

select 'text' as component,
    'For examples that use sample tables, download the [SQLite sample data](/examples/reference/sample-data.sql.txt). In a fresh SQLPage app, run `sqlite3 sqlpage/sqlpage.db < sample-data.sql.txt` from the app directory. Save the example as a SQL page and point any links to that file.' as contents_md
where exists (
    select 1 from example where component = $component
    and (source glob '*demo_*' or source glob '*from customers*' or source glob '*from customer_feedback*' or source glob '*from tickets*')
);

select 'dynamic' as component, json_array(
    json_object(
        'component', 'docs-example', 'number', number, 'title', title,
        'description_md', description, 'source', source,
        'preview', preview, 'standalone_url', case when not preview then '/' || path end
    ),
    coalesce(sqlpage.run_sql(case when preview then path end), '[]'),
    case when preview then json_object('component', 'docs-example', 'end_result', true)
        else json_array() end
) as properties
from example where component = $component order by number;
