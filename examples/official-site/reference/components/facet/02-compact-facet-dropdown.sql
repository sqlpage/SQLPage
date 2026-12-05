/*
Choose a ship class from a dropdown

Select Galaxy to see only Galaxy-class ships. All ships clears the filter.
*/
select 'facet' as component, 'Ship class' as description,
    '/reference/components/facet/02-compact-facet-dropdown.sql' as all_link, 'All ships' as all_title, $class is null as all_active,
    true as compact, 'Ship class' as dropdown_title, coalesce($class, 'All ships') as selected_facet;

select class as title, sqlpage.link('/reference/components/facet/02-compact-facet-dropdown.sql', json_object('class', class)) as link,
    class = $class as active
from (select distinct class from demo_ships) as classes order by class;

select 'table' as component;
select name, class from demo_ships where $class is null or class = $class order by name;
