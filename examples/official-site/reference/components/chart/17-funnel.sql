/*
A funnel chart

Use a `funnel` to show how many people, deals or orders remain after each step
of a process. Return one row per stage, in order: SQLPage draws the bars in the
order of the rows and never sorts them.

Each label shows the value of the stage, its percentage of the previous stage
and its percentage of the first stage. A stage larger than the previous one
shows more than 100%. Percentages are left out when there is nothing to divide
by: all of them when the first stage is zero or missing, and the percentage of
the previous stage when that stage is.

A funnel compares the totals that the query returns. To measure real conversion,
count the same cohort at every stage, for example the deals created in January
that reached each stage, rather than the deals that sit in each stage today.

Use `series` to compare several funnels. Each series is drawn in its own color
and its percentages are computed only from its own rows. Order the query by
stage first, then by series, so that a stage missing from one of the series
keeps its place.
*/
select
    'chart' as "component",
    'funnel' as "type",
    'Sales pipeline: deals created in January' as "title",
    300 as "height",
    'indigo' as "color";

with deals(stage_order, stage, reached) as (values
    (1, 'Qualified', 200), (2, 'Demo', 80), (3, 'Proposal', 20), (4, 'Won', 5))
select stage as "label", reached as "value" from deals order by stage_order;
