SELECT 'chart' AS component, 'test-chart' AS id, 'Chart test fixture' AS title, 'funnel' AS type;
WITH points(label, value) AS (VALUES ('Visits', 0), ('Sign-ups', 50), ('Orders', 25)) SELECT * FROM points;
