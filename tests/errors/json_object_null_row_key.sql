select json_object(
    nullif(1, 1),
    sqlpage.url_encode('value')
) as contents;
