select 'redirect' as component,
    'component_not_found.sql' || coalesce('?component=' || sqlpage.url_encode($component), '') as link
where not exists (select 1 from component where name = $component);

select 'http_header' as component,
    'public, max-age=600, stale-while-revalidate=3600, stale-if-error=86400' as "Cache-Control",
    printf('<%s>; rel="canonical"', sqlpage.link('component', json_object('component', $component))) as "Link";

select 'dynamic' as component, sqlpage.run_sql('sqlpage/docs-reference.sql', json_object(
    'kind', 'component', 'name', $component
)) as properties;

select 'title' as component, 2 as level, 'Examples' as contents, 'examples' as id
where exists (select 1 from example where component = $component);

select 'dynamic' as component, json_array(
    json_object(
        'component', 'docs-example', 'number', number, 'title', title,
        'description_md', description, 'source', source, 'demo_link', path,
        'preview', preview
    ),
    coalesce(sqlpage.run_sql(case when preview then path end), '[]'),
    case when preview then json_object('component', 'docs-example', 'end_result', true)
        else json_array() end
) as properties
from example where component = $component order by number;
