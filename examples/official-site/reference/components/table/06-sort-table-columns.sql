/*
Sort numbers, stock quantities and currency

A table with column sorting. Sorting sorts numbers in numeric order, and strings in alphabetical order.

Numbers can be displayed
 - as raw digits without formatting using the `raw_numbers` property,
 - as currency using the `money` property to define columns that contain monetary values and `currency` to define the currency,
 - as numbers with a fixed maximum number of decimal digits using the `number_format_digits` property.
*/
select
    'table' as "component",
    TRUE as "sort",
    'Price' as "align_right",
    'Amount in stock' as "align_right",
    JSON('["part_no"]') as "align_center",
    JSON('["id"]') as "raw_numbers",
    'USD' as "currency",
    JSON('["Price"]') as "money";

select 31456 as "id", 'SQL-TABLE-856-G' as "part_no", 12 as "Price", 5 as "Amount in stock"
union all select 996, 'SQL-FORMS-86-M', 1, 1234
union all select 131456, 'SQL-CARDS-56-K', 127, 98;
