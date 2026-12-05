/*
Embed charts in table cells

`embed: Chart` names the column to render. Each row supplies its own chart URL in `Chart`; an empty value leaves that cell empty. The browser requests each populated cell separately.
*/
select
    'table' as "component",
    'Chart' as "embed";

select 7 as "Starting number", '/examples/chart.sql?n=7&color=blue' as "Chart"
union all select 13, '/examples/chart.sql?n=13&color=green';
