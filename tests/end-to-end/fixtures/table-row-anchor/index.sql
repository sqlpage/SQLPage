SELECT 'shell' AS component, 'table.css' AS css;

SELECT 'table' AS component, TRUE AS freeze_headers, TRUE AS sort,
       TRUE AS search, TRUE AS small, 'Jump to row' AS markdown;

WITH RECURSIVE rows(n) AS (
    SELECT 1
    UNION ALL
    SELECT n + 1 FROM rows WHERE n < 40
)
SELECT 'row-' || n AS _sqlpage_id,
       '[Row ' || n || '](#row-' || n || ')' AS "Jump to row"
FROM rows
ORDER BY n;
