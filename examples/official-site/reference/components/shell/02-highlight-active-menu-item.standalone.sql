/*
Highlight the current menu item

Choose About or Home to move the highlight.
*/
set page = case when $page = 'About' then 'About' else 'Home' end;
select 'shell' as component, 'Navigation example' as title,
    json_object('title', 'Home', 'link', '/reference/components/shell/02-highlight-active-menu-item.standalone.sql?page=Home',
        'active', json(iif($page = 'Home', 'true', 'false'))) as menu_item,
    json_object('title', 'About', 'link', '/reference/components/shell/02-highlight-active-menu-item.standalone.sql?page=About',
        'active', json(iif($page = 'About', 'true', 'false'))) as menu_item;
select 'title' as component, $page as contents;
