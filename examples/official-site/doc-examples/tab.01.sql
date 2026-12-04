/*
Basic tabs for page navigation

The live example shows three tabs with the first marked as active. To switch content based on the selected tab, use the `tab` parameter in the page query string.
For example, if the page is `/my-page.sql`, then the first tab will have a link of `/my-page.sql?tab=My+First+tab`.

You could then for instance display contents coming from the database based on the value of the `tab` parameter.
For instance: `SELECT 'text' AS component, contents_md FROM my_page_contents WHERE tab = $tab`.
Or you could write different queries for different tabs and use the `$tab` parameter with a static value in a where clause to switch between tabs:

```sql
set tab = coalesce($tab, 'Projects');
select 'tab' as component;
select 'Projects' as title, $tab = 'Projects' as active;
select 'Tasks'    as title, $tab = 'Tasks'    as active;

select 'table' as component;

select * from my_projects where $tab = 'Projects';
select * from my_tasks    where $tab = 'Tasks';
```

The query defaults to Projects on the first visit. The links then select either `?tab=Projects` or `?tab=Tasks`.
*/
select 'tab' as "component";

select
    'This tab does not exist' as "title",
    TRUE as "active",
    '/component.sql?component=tab&tab=tab_1' as "link";

select 'I am not a true tab' as "title", '/component.sql?component=tab&tab=tab_2' as "link"
union all select 'Do not click here', '/component.sql?component=tab&tab=tab_3';
