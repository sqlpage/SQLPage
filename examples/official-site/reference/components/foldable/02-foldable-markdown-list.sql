/*
A SQLPage-themed foldable list with Markdown
*/
select
    'foldable' as "component";

select
    'Quick Prototyping' as "title",
    'Build a functional web app prototype in minutes using just SQL queries:

- Rapid development
- Ideal for MVPs
- Great for internal tools

Learn more about [quick prototyping](/your-first-sql-website/).' as "description_md",
    TRUE as "expanded";

select
    'Data Visualization' as "title",
    'Quickly transform your database into useful insights:

1. **Charts**: Line, bar, pie
2. **KPIs**: Appealing visualizations of key metrics
3. **Maps**: Geospatial data

As simple as:

```sql
SELECT ''chart'' as component;
SELECT date as x, revenue as y FROM sales;
```' as "description_md";

select
    'Don''t stare, interact!' as "title",
    'SQLPage is not just a passive *Business Intelligence* tool. With SQLPage, you can act upon user input:

- *User input collection*: Building a form is just as easy as building a chart.
- *Data validation*: Write your own validation rules in SQL.
- *Database updates*: `INSERT` and `UPDATE` are first-class citizens.
- *File uploads*: Upload `CSV` and other files, store and display them the way you want.

> Let users interact with your data, not just look at it!' as "description_md";
