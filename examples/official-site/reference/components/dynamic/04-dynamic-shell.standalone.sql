/*
Dynamic shell

The query turns navigation components in the catalog into a menu. Follow any menu item to its reference.
*/
select 'dynamic' as component, json_object('component', 'shell', 'title', 'Catalog menu',
    'menu_item', json_group_array(json_object('title', name, 'link', '/component.sql?component=' || name) order by name)) as properties
from component where catalog_category = 'navigation';
select 'text' as component, 'Follow a menu item to its component reference.' as contents;
