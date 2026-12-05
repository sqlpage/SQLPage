/*
Including another SQL file

The parent passes a title to a shared SQL file. The child uses the title and reads component names for its menu. [Visit a second page that includes the same file](/examples/reference/second-page.sql).

The shared SQL file returns a shell and its menu. Its input title is accessible as `$title`.

```sql
select 'shell' as component, coalesce($title, 'Catalog') as title,
    json_group_array(json_object('title', name, 'link', '/component.sql?component=' || name) order by name) as menu_item
from component where name in ('card', 'chart', 'map');
```
*/
select 'dynamic' as component, sqlpage.run_sql('examples/reference/shared-shell.sql', json_object('title', 'SQL component catalog')) as properties;
select 'text' as component, 'Follow a menu item to its component reference.' as contents;
