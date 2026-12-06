/*
Set a cookie and read it on the next request

Choose a color and submit. The first response sets the cookie and redirects. The next request reads the value your browser sends.
*/
select 'cookie' as component, 'docs_color' as name, :color as value, false as secure
where :color in ('green', 'blue');
select 'redirect' as component, '/reference/components/cookie/01-set-and-read-a-cookie.standalone.sql' as link
where :color in ('green', 'blue');
select 'text' as component, 'Color received from your browser: ' ||
    coalesce(sqlpage.cookie('docs_color'), '(no cookie yet)') as contents;
select 'form' as component, 'Set cookie and reload' as validate;
select 'select' as type, 'color' as name, 'Favorite color' as label, json_array(json_object('label', 'Green', 'value', 'green'),
        json_object('label', 'Blue', 'value', 'blue')) as options;
