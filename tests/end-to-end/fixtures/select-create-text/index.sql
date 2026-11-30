SELECT 'form' AS component;
SELECT 'translated' AS name, 'select' AS type, 1 AS searchable, 1 AS create_new,
    'Neu anlegen:' AS create_new_text, 'Keine Treffer' AS no_results_text,
    '[{"label": "Red", "value": "red"}, {"label": "Blue", "value": "blue"}]' AS options;
SELECT 'default' AS name, 'select' AS type, 1 AS searchable, 1 AS create_new,
    '[{"label": "Red", "value": "red"}, {"label": "Blue", "value": "blue"}]' AS options;
