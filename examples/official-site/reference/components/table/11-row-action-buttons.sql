/*
Using action buttons in a table

### Preset Actions: `edit_url` & `delete_url`
Since edit and delete are common actions, the `table` component has dedicated `edit_url` and `delete_url` properties to add buttons for these actions.
The value of these properties should be a URL, containing the `{id}` placeholder that will be replaced by the value of the `_sqlpage_id` property for that row.

### Column with fixed action buttons

You may want to add custom action buttons to your table rows, for instance to view details, download a file, or perform a custom operation.
For this, the `table` component has a `custom_actions` top-level property that lets you define a column of buttons, each button defined by a name, an icon, a link, and an optional tooltip.

### Column with variable action buttons

The `table` component also supports the row level `_sqlpage_actions` column in your data table.
This is helpful if you want a more complex logic, for instance to disable a button on some rows, or to change the link or icon based on the row data.

> WARNING!
> If the number of array items in `_sqlpage_actions` is not consistent across all rows, the table may not render correctly.
> You can leave blank spaces by including an object with only the `name` property.

The table has a column of buttons, each button defined by the `custom_actions` column at the table level, and by the `_sqlpage_actions` property at the row level.

### `custom_actions` & `_sqlpage_actions` JSON properties.

Each button is defined by the following properties:
* `name`: sets the column header and the tooltip if no tooltip is provided,
* `tooltip`: text to display when hovering over the button,
* `link`: the URL to navigate to when the button is clicked, possibly containing the `{id}` placeholder that will be replaced by the value of the `_sqlpage_id` property for that row,
* `icon`: the tabler icon name or image link to display on the button

### Example using all of the above
*/
set states = case when json_valid(sqlpage.cookie('docs_projects')) then sqlpage.cookie('docs_projects') else '{}' end;
select 'table' as component,
    '/examples/reference/record.sql?action=edit&id={id}' as edit_url,
    '/examples/reference/record.sql?action=delete&id={id}' as delete_url,
    json_object('name', 'Details', 'icon', 'info-circle', 'link', '/examples/reference/record.sql?id={id}') as custom_actions;
with projects as (
    select id, name, coalesce(json_extract($states, '$."' || id || '"'), initial_status) as status from demo_projects
)
select id as _sqlpage_id, name, status,
    json_object('name', 'Reference', 'tooltip', 'View presentation', 'icon', 'file-type-pdf',
        'link', '/pgconf/2024-sqlpage-badass.pdf') as _sqlpage_actions,
    case status when 'Removed' then json_object('name', 'Action')
        else json_object('name', 'Action',
            'tooltip', case status when 'Available' then 'Start using' else 'Retire' end,
            'icon', case status when 'Available' then 'player-play' else 'archive' end,
            'link', '/examples/reference/record.sql?id=' || id ||
                case status when 'Available' then '&action=use' else '&action=delete' end)
    end as _sqlpage_actions
from projects order by id;
