SELECT 'text' AS component;
SELECT 'January' AS contents;
SELECT 'February' AS contents;
SELECT 'March' AS contents;
SELECT 'April' AS contents;
SELECT 'May' AS contents;
SELECT 'June' AS contents;
SELECT 'July' AS contents;
SELECT 'AugustSeptemberOctoberNovemberDecemberJanuaryFebruaryMarchAprilMayJuneJuly' AS contents;

SET new_id = INSERT INTO shelves (name, description, owner_id)
    VALUES (:name, :description, :session_user);
