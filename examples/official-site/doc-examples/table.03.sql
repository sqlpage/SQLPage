/*
A table that uses markdown to display links
*/
select
    'table' as "component",
    'Name' as "markdown",
    'icon' as "icon",
    TRUE as "search";

select
    'table' as "icon",
    '[Table](/component.sql?component=table)' as "name",
    'Displays SQL results as a searchable table.' as "description",
    'red' as "_sqlpage_color";

select
    'timeline' as "icon",
    '[Chart](/component.sql?component=chart)' as "name",
    'Show graphs based on numeric data.' as "description";
