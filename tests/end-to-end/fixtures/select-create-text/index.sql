SELECT 'text' AS component, 'Created: ' || :translated AS contents
WHERE sqlpage.request_method() = 'POST';
SELECT 'form' AS component, 'Save' AS validate;
SELECT 'translated' AS name, 'Translated' AS label, 'select' AS type, 1 AS searchable, 1 AS create_new,
    'Neu anlegen:' AS create_new_text,
    '[{"label": "Red", "value": "red"}, {"label": "Blue", "value": "blue"}, {"label": "Straße", "value": "street"}]' AS options;
SELECT 'default' AS name, 'Default' AS label, 'select' AS type, 1 AS searchable, 1 AS create_new,
    '[{"label": "Red", "value": "red"}, {"label": "Blue", "value": "blue"}]' AS options;
SELECT 'choices' AS name, 'Choices' AS label, 'select' AS type, 1 AS searchable,
    'Keine Treffer' AS no_results_text,
    '[{"label": "Red", "value": "red"}, {"label": "Blue", "value": "blue"}]' AS options;
