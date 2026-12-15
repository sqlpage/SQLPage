select 'shell' as component, coalesce($title, 'Catalog') as title,
    json_group_array(json_object('title', name, 'link', '/component.sql?component=' || name) order by name) as menu_item
from component where name in ('card', 'chart', 'map');
