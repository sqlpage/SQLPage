SELECT 'redirect' AS component, '/' AS link;
SET new_id = INSERT INTO shelves (name) VALUES ('Books') RETURNING id;
