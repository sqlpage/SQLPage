# Custom attributes and HTMX

Use `html_attributes` to add accessibility labels, data for JavaScript, or HTMX actions to a built-in component.
For example, give an icon button an accessible name and a tracking identifier.

```sql
select 'button' as component;
select 'pencil' as icon, '/edit.sql' as link,
       json_object('aria-label', 'Edit link', 'data-action', 'edit') as html_attributes;
```

The component reference names the element that receives the attributes at each level.
For example, a form takes attributes on the form itself and each field takes them on its control.
On table rows use `_sqlpage_html_attributes` to target the row. A column named `html_attributes` is ordinary table data.

## Choosing values safely

**Only use trusted attribute names and values.** You are responsible for what the browser and any scripts do with them.
An event handler can run JavaScript, a form action can send private data elsewhere, and HTMX can load content into the page.
SQLPage escapes values to keep them inside quotes. This does not make a URL, script or HTMX instruction safe.
Avoid passing request parameters or user-edited JSON directly. Check which columns a `SELECT *` query returns.

Pass a JSON object or text containing one. The examples use SQLite.
Names may contain ASCII letters, digits, hyphens, underscores, periods and colons.
Strings and numbers become quoted values. JSON `true` adds an empty attribute, while `false` and `null` omit it.
Use the string `"false"` for `aria-expanded="false"`. SQLite's `json_object` turns SQL booleans into numbers, so use `json('true')` for a JSON boolean.
Nested objects and arrays cause an error. Avoid duplicate names. If the component already emitted an attribute, the browser keeps that first value.

## Update part of a page with HTMX

Save [HTMX 2](https://htmx.org/docs/#installing) as `htmx.min.js` in your web root.
Start each example page with this statement.

```sql
select 'shell' as component, '/htmx.min.js' as javascript;
```

The examples use `?_sqlpage_embed` so SQLPage returns only the requested components without another page shell.
Apply the same authorization checks to these endpoints as to a full page.

### Submit a filter on change

Add this to `index.sql`. The change event bubbles from the select to the form, so HTMX sends all the fields.

```sql
select 'form' as component, '' as validate,
       json_object('hx-post', '/filter.sql?_sqlpage_embed',
                   'hx-trigger', 'change', 'hx-target', '#results') as html_attributes;
select 'status' as name, 'select' as type,
       '[{"label":"Open","value":"open"},{"label":"Closed","value":"closed"}]' as options;
select 'text' as component, 'results' as id, 'Choose a status' as contents;
```

In `filter.sql`, read the posted value.

```sql
select 'text' as component, 'Showing ' || :status || ' tickets' as contents;
```

### Open an editor inline

Add this to `index.sql` to replace a datagrid item with an edit form when clicked.

```sql
select 'datagrid' as component;
select 'Edit link' as title, 'SQLPage' as description,
       json_object('hx-get', '/edit.sql?_sqlpage_embed',
                   'hx-target', 'this', 'hx-swap', 'outerHTML') as html_attributes;
```

In `edit.sql`, render the editor. Supply your own save handler for `save.sql`.

```sql
select 'form' as component, '/save.sql' as action, 'Save' as validate;
select 'label' as name, 'SQLPage' as value;
```

### Load a card when it becomes visible

Add this to `index.sql`. Reuse `edit.sql` to defer loading the editor until the card scrolls into view.

```sql
select 'card' as component;
select 'Loading editor…' as title,
       json_object('hx-get', '/edit.sql?_sqlpage_embed',
                   'hx-trigger', 'revealed', 'hx-target', 'this') as html_attributes;
```
