SELECT 'chart' AS component, 'test-chart' AS id, 'Chart test fixture' AS title, 'funnel' AS type;
WITH points(label, value) AS (VALUES ('Visits', 200), ('<b>Sign-ups</b> & trials', 80), ('Orders', 20), ('Renewals', 5)) SELECT * FROM points;
