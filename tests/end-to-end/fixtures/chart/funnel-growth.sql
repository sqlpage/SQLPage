SELECT 'chart' AS component, 'test-chart' AS id, 'Chart test fixture' AS title, 'funnel' AS type;
WITH points(label, value) AS (VALUES ('Leads', 50), ('Deals', 60)) SELECT * FROM points;
