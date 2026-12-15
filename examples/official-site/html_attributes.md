# Custom attributes and HTMX

When you write `select 'form' as component`, SQLPage sends the browser a description of a form in [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML).
The browser reads that HTML and draws the form. Each part of the page, such as a button or a text field, is an HTML **element**.
An **attribute** is a named setting on an element.

You already set some attributes through SQLPage. For example, `'email' as name` on a form field gives the browser a name to use when sending the field's value.
Use `html_attributes` for HTML attributes that the component doesn't offer directly.

## Accessibility

A pencil icon can mean “Edit” to someone who sees it. How will someone using a screen reader know what the button does?
The HTML attribute `aria-label` gives it a name the screen reader can announce.

```sql
select 'button' as component;
select 'pencil' as icon, '/edit.sql' as link,
       json_object('aria-label', 'Edit link') as html_attributes;
```

In SQLite, `json_object` pairs each name with the value that follows it.
Here it produces `{"aria-label":"Edit link"}`. SQLPage adds `aria-label="Edit link"` to the clickable element.
The button still shows just the pencil. This works without installing anything.

You can supply several pairs in the same object. For example, `json_object('aria-label', 'Edit link', 'data-action', 'edit')` also gives your own JavaScript a way to identify this action.
A `data-*` attribute stores information. It won't perform the action by itself.

### Which element gets the attribute?

Put the attribute on the part of the page you want to affect.
In the example above, the first query creates a group of buttons. Each row of the second query creates one button.
Moving `html_attributes` to the first query would label the whole group.

The component reference tells you where each query puts its attributes.
For example, the [form component](/component.sql?component=form) lets you set attributes on the form as a whole or on an individual field.
For [table](/component.sql?component=table) rows, use `_sqlpage_html_attributes`. SQLPage displays a column named `html_attributes` like any other table column.

### Use trusted names and values

**You are responsible for what the attributes tell the browser to do.**
Some attributes can run JavaScript, send form data to another site or load content into your page.
SQLPage keeps values inside their HTML quotes, but a correctly quoted instruction can still be dangerous.

Write the names and actions in your SQL. If visitors can choose an action, map their choice to a list of actions you control.
Never pass a visitor's JSON directly to `html_attributes`. Check that `select *` doesn't pick up a column of that name containing user input.

## Update part of a page with HTMX

Imagine a list of support tickets. You want visitors to choose **Open** or **Closed** and see the results change immediately, without pressing a submit button or reloading the page.

[HTMX](https://htmx.org/) is a small JavaScript library that reads attributes starting with `hx-`.
You tell it **when** to contact SQLPage, **which SQL file** to request and **where** to display the response.
SQLPage runs the file and sends back HTML. HTMX puts that HTML into the current page.

### Set up the example

Use a new SQLPage app with SQLite. [Download HTMX 2](https://htmx.org/docs/#installing) and save the JavaScript file as `htmx.min.js` in the same folder as your app's `index.sql`.
The example uses three files.

```text
index.sql       The page with the dropdown
filter.sql      The content that changes
htmx.min.js     The library the browser runs
```

### Submit a filter on change

Put this in `index.sql`. The first line tells the browser to load HTMX. The last line gives the results area a name.

```sql
select 'shell' as component, '/htmx.min.js' as javascript;

select 'form' as component, '' as validate,
       json_object(
           'hx-trigger', 'change',
           'hx-post', '/filter.sql?_sqlpage_embed',
           'hx-target', '#results'
       ) as html_attributes;

select 'status' as name, 'select' as type,
       '[{"label":"Open","value":"open"},{"label":"Closed","value":"closed"}]' as options;

select 'text' as component, 'results' as id, 'Choose a status' as contents;
```

Put this in `filter.sql`. Start with a message so you can check which value arrived without creating a tickets table.

```sql
select 'text' as component, 'Showing ' || :status || ' tickets' as contents;
```

Open the app and choose **Closed**. You should see **Showing closed tickets** in place of **Choose a status**.
The dropdown stays on the page. Here's how the three attributes work together.

1. `hx-trigger="change"` tells HTMX to act when a field in the form changes. We hid the submit button with `'' as validate`.
2. `hx-post` sends the form fields to `filter.sql` using POST, the usual way to submit a form. SQLPage makes the field named `status` available as `:status`. The `?_sqlpage_embed` part asks SQLPage to leave out the surrounding page, including its navigation.
3. `hx-target="#results"` tells HTMX to replace the contents of the element whose `id` is `results`. The `#` means “find this ID”. It belongs in the target, not in the ID itself.

To show real tickets, replace the message in `filter.sql` with a table component and a query that filters rows using `where status = :status`.
Anyone can request `filter.sql` directly, so check the visitor's permissions there before returning private data.

### Open an editor inline

You can also ask HTMX to replace the very item someone clicks.
Append this to `index.sql`. Here `hx-get` asks SQLPage to fetch a form when the visitor clicks **Edit link**.

```sql
select 'datagrid' as component;
select 'Edit link' as title, 'SQLPage' as description,
       json_object(
           'hx-get', '/edit.sql?_sqlpage_embed',
           'hx-target', 'this',
           'hx-swap', 'outerHTML'
       ) as html_attributes;
```

Create `edit.sql` alongside `index.sql`.

```sql
select 'form' as component, '/save.sql' as action, 'Save' as validate;
select 'label' as name, 'SQLPage' as value;
```

Reload the page and click **Edit link**. The target `this` means the datagrid item itself.
The setting `outerHTML` replaces the entire item, including its container.
This example opens the editor. To make **Save** work, provide a `save.sql` file that checks permissions and saves `:label`.

### Load a card when it becomes visible

Try another way to open the same editor. Append this to `index.sql` and reload the page.

```sql
select 'card' as component;
select 'Loading editor…' as title,
       json_object(
           'hx-get', '/edit.sql?_sqlpage_embed',
           'hx-trigger', 'revealed',
           'hx-target', 'this'
       ) as html_attributes;
```

With `revealed`, HTMX waits until the card comes into view. If it's already visible, the editor loads immediately.
This time we left out `hx-swap`, so the card stays in place and only its contents change.

## Attribute value reference

Pass a JSON object or text containing one. Names can contain ASCII letters, digits, hyphens, underscores, periods and colons.
Passing `NULL as html_attributes` adds no attributes.

| JSON value | Result |
| --- | --- |
| String or number | `{"data-count":0}` adds `data-count="0"`. |
| `true` | `{"readonly":true}` adds `readonly=""`. The presence of the attribute makes the field read-only. |
| `false` or `null` | SQLPage leaves the attribute out. |
| Object or array | SQLPage reports an error. |

For a literal word such as `aria-expanded="false"`, use the string `"false"`.
SQLite converts SQL booleans to numbers in `json_object`. Use `json_object('readonly', json('true'))` to produce a JSON boolean.

### What happens if a name appears twice?

Use each name only once. Which value wins depends on where the duplicate appears.

- **Same spelling in JSON text.** SQLPage keeps the last value when it parses the text. For example, `'{"x":1,"x":2}'` gives `x="2"`.
- **Different capitalization.** JSON treats `aria-label` and `ARIA-LABEL` as different names. The browser treats them as the same HTML attribute and keeps the first one it receives. With `'{"aria-label":"Memo","ARIA-LABEL":"Other"}'`, the field's accessible name is “Memo”. Some databases reorder keys when building JSON objects.
- **An attribute the component already sets.** SQLPage writes the component's attributes first. If you set `'#edit' as link` on a button, adding `{"HREF":"#other"}` won't change where it goes. Change `link` instead.
