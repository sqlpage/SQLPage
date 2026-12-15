select 'form' as component, 'filters' as id, 'get' as method, '' as validate,
    '{"hx-get":"/search","id":"other"}' as html_attributes;
select 'query' as name, '{"data-hint":"A & B \" autofocus=\"yes","data-count":0,"hidden":false,"readonly":true,"title":null}' as html_attributes;
select 'category' as name, 'select' as type, '[]' as options,
    '{"hx-trigger":"change"}' as html_attributes;
select 'notes' as name, 'textarea' as type, '{"aria-label":"Memo","ARIA-LABEL":"Other"}' as html_attributes;

select 'button' as component, '{"aria-label":"Actions"}' as html_attributes;
select 'Edit' as title, '#edit' as link, '{"hx-get":"/edit","HREF":"#other"}' as html_attributes;
select 'Save' as title, 'filters' as form, '{"data-action":"save"}' as html_attributes;

select 'datagrid' as component, '{"data-grid":"links"}' as html_attributes;
select 'Link' as title, 'Example' as description, '{"hx-target":"this"}' as html_attributes;

select 'card' as component, '{"data-grid":"cards"}' as html_attributes;
select 'News' as title, '{"hx-trigger":"load"}' as html_attributes;

select 'list' as component, '{"data-list":"tasks"}' as html_attributes;
select 'Review' as title, '#review' as link, '{"hx-get":"/review"}' as html_attributes;
select 'Publish' as title, '{"data-task":"publish"}' as html_attributes;

select 'table' as component, '{"aria-label":"Products"}' as html_attributes;
select 'Tea' as product, 'ordinary cell' as html_attributes, '{"data-key":42}' as _sqlpage_html_attributes;
