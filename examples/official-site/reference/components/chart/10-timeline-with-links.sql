/*
A timeline chart with links

A timeline displaying events with a start and an end date. A data row can include a `link` to open when its bar or tooltip title is clicked.
*/
select
    'chart' as "component",
    'Project Timeline' as "title",
    'rangeBar' as "type",
    TRUE as "time",
    'teal' as "color",
    'cyan' as "color",
    TRUE as "labels",
    '2021-12-28' as "xmin",
    '2022-01-04' as "xmax";

select
    'Phase 1' as "series",
    'Operations' as "label",
    '2021-12-29' as "value",
    '2022-01-02' as "value",
    '/reference/components/chart/10-timeline-with-links.sql?phase=1' as "link";

select
    'Phase 2' as "series",
    'Operations' as "label",
    '2022-01-03' as "value",
    '2022-01-04' as "value";

select
    'Yearly maintenance' as "series",
    'Maintenance' as "label",
    '2022-01-01' as "value",
    '2022-01-03' as "value";

select 'text' as component, 'Phase 1: Operations' as title,
    'Prepare the release and verify the backup before Phase 2 starts.' as contents where $phase = '1';
