SELECT
    'cookie' AS component,
    'session_token' AS name,
    TRUE AS remove;

SELECT
    'redirect' AS component,
    ifnull(sqlpage.run_sql('local_path.sql') ->> '$[0].path', '/login.sql') AS link;
