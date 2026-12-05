/*
Multiple charts on the same line

You can create information-dense dashboards by using the [card component](/component.sql?component=card#component)
to put multiple charts on the same line.

For this, create one sql file per visualization you want to show,
and set the `embed` attribute of the [card](/component.sql?component=card#component) component
to the path of the file you want to include, followed by `?_sqlpage_embed`.
*/
select
    'card' as "component",
    'A dashboard with multiple graphs on the same line' as "title",
    2 as "columns";

select '/examples/chart.sql?color=green&n=42&_sqlpage_embed' as "embed"
union all select '/examples/chart.sql?_sqlpage_embed';
