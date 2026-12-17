SELECT 'chart' AS component, 'test-chart' AS id, 'Chart test fixture' AS title, 'funnel' AS type;
WITH points(series, label, value) AS (VALUES
    ('Web', 'Ads', 200), ('Store', 'Ads', 50),
    ('Web', 'Visits', 100),
    ('Web', 'Orders', 20), ('Store', 'Orders', 40)) SELECT * FROM points;
