SELECT 'shell' AS component,
    'Demo' AS title,
    $navbar_title AS navbar_title,
    CASE WHEN $logo THEN 'home' END AS icon,
    'de' AS language,
    'search.sql' AS search_target,
    'Suchen' AS search_placeholder,
    'Los' AS search_button;
SELECT 'text' AS component, 'Search demo' AS contents;
