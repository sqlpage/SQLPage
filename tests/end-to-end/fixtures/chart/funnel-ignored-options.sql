SELECT 'chart' AS component, 'test-chart' AS id, 'Chart test fixture' AS title, 'funnel' AS type,
    TRUE AS stacked, TRUE AS time, TRUE AS logarithmic, FALSE AS horizontal, FALSE AS labels, 50 AS ymin, 90 AS ymax;
WITH points(label, value) AS (VALUES (2, 200), (10, 80), (1, 20)) SELECT * FROM points;
SELECT 60 AS yline, 'limit' AS label;
