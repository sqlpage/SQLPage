INSERT INTO reference_category (id, title, sort_order) VALUES
    ('display-data', 'Display data', 1),
    ('forms-and-feedback', 'Forms and feedback', 2),
    ('navigation', 'Navigation', 3),
    ('page-layout', 'Page layout and content', 4),
    ('http-responses', 'HTTP responses', 5),
    ('server-logic', 'Server logic', 6),
    ('request-data', 'Request data', 1),
    ('links-and-routing', 'Links and routing', 2),
    ('files-and-uploads', 'Files and uploads', 3),
    ('identity-and-security', 'Identity and security', 4),
    ('external-services', 'External services', 5),
    ('server-and-runtime', 'Server and runtime', 6);

ALTER TABLE sqlpage_functions ADD COLUMN catalog_category TEXT REFERENCES reference_category(id);
ALTER TABLE sqlpage_functions ADD COLUMN catalog_summary TEXT;
ALTER TABLE sqlpage_function_parameters ADD COLUMN optional BOOLEAN NOT NULL DEFAULT FALSE;

UPDATE sqlpage_function_parameters SET optional = TRUE WHERE ("function", name) IN (
    ('exec', 'arguments...'),
    ('hmac', 'algorithm'),
    ('link', 'parameters'), ('link', 'fragment'),
    ('oidc_logout_url', 'redirect_uri'),
    ('persist_uploaded_file', 'destination_folder'), ('persist_uploaded_file', 'allowed_extensions'), ('persist_uploaded_file', 'mode'),
    ('persist_uploaded_files', 'destination_folder'), ('persist_uploaded_files', 'allowed_extensions'), ('persist_uploaded_files', 'mode'),
    ('run_sql', 'parameters'),
    ('set_variable', 'value'),
    ('variables', 'method')
);

-- Component overviews and short catalog descriptions.
INSERT INTO component (name, icon, introduced_in_version, catalog_category, catalog_summary, description) VALUES
    ('alert', 'alert-triangle', NULL, 'forms-and-feedback', 'Draw attention to a message with a color and an icon.',
        'A visually distinctive message or notification.'),
    ('authentication', 'lock', '0.7.2', 'server-logic', 'Restrict access by checking a password against a stored hash.',
        '
Create pages with password-restricted access.


When you want to add user authentication to your SQLPage application,
you have two main options:

1. The `authentication` component:
   - lets you manage usernames and passwords yourself
   - does not require any external service
   - gives you fine-grained control over
     - which pages and actions are protected
     - the look of the [login form](?component=login)
     - the duration of the session
     - the permissions of each user
2. [**Single sign-on**](/sso)
   - lets users log in with their existing accounts (like Google, Microsoft, or your organization''s own identity provider)
   - requires setting up an external service (Google, Microsoft, etc.)
   - frees you from implementing a lot of features like password reset, account creation, user management, etc.

This page describes the first option.

When used, this component has to be at the top of your page,
because once the page has begun being sent to the browser,
it is too late to restrict access to it.

The authentication component checks if the user has sent the correct password,
and if not, redirects them to the URL specified in the link parameter.

If you don''t want to re-check the password on every page (which is an expensive operation),
you can check the password only once and store a session token in your database
(see the session example below).

You can use the [cookie component](?component=cookie) to set the session token cookie in the client browser,
and then check whether the token matches what you stored in subsequent pages.'),
    ('big_number', 'chart-area', '0.28.0', 'display-data', 'Highlight a metric with a trend or progress indicator.',
        'A component to display key metrics or statistics with optional description, change indicator, and progress bar. Useful in dashboards.'),
    ('breadcrumb', 'dots', '0.18.0', 'navigation', 'Link the current page to its parent pages.',
        'A secondary navigation aid that helps users understand their location on a website or mobile application.'),
    ('button', 'hand-click', '0.14.0', 'forms-and-feedback', 'Follow a link, download a file, or submit a form.',
        'Displays one or more buttons that follow links, download files, or submit a form.'),
    ('card', 'credit-card', NULL, 'display-data', 'Arrange records in cards with images, links, or embedded content.',
        'A grid where each element is a small card that displays a piece of data.'),
    ('carousel', 'carousel-horizontal', '0.18.3', 'display-data', 'Show a slideshow of images with optional captions and controls.',
        'A carousel is used to display images. When used with multiple images, it will cycle through them automatically or with controls, creating a slideshow.'),
    ('chart', 'timeline', NULL, 'display-data', 'Plot query results as line, area, bar, or pie charts.',
        'A component that plots data. Line, area, bar, and pie charts are all supported. Each item in the component is a data point in the graph.'),
    ('code', 'code', '0.19.0', 'page-layout', 'Display source code with syntax highlighting.',
        'Displays one or many blocks of code from a programming language or formated text as XML or JSON.'),
    ('columns', 'columns', '0.29.0', 'page-layout', 'Compare plans, features, or options in side-by-side cards.',
        'Use one row per plan, feature, or metric to compare them side by side. For a dashboard of values with trends and progress bars, see [`big_number`](?component=big_number).'),
    ('cookie', 'cookie', NULL, 'http-responses', 'Set a cookie in the visitor''s browser.',
        '
Sets a cookie in the client browser, used for session management and storing user-related information.

This component creates a single cookie. Since cookies need to be set before the response body is sent to the client,
this component should be **placed at the top of the page**, before any other components that generate output.

After being set, a cookie can be accessed anywhere in your SQL code using the `sqlpage.cookie(''cookie_name'')` pseudo-function.

Note that if your site is accessed over HTTP (and not HTTPS), you have to set `false as secure` to force browsers to accept your cookies.'),
    ('csv', 'download', NULL, 'http-responses', 'Export query rows as a downloadable CSV file.',
        'Lets the user download data as a CSV file.
Each column from the items in the component will map to a column in the resulting CSV.

When `csv` is used as a **header component** (without a [shell](?component=shell)), it will trigger a download of the CSV file directly on page load.
If the csv file to download is large, we recommend using this approach.

When used inside a page (after calling the shell component), this will add a button to the page that lets the user download the CSV file.
The button will need to load the entire contents of the CSV file in memory, inside the browser, even if the user does not click on it.
If the csv file to download is large, we recommend using this component without a shell component in order to efficiently stream the data to the browser.
'),
    ('datagrid', 'grid-dots', NULL, 'display-data', 'Lay out labeled values in a compact grid.',
        'Display small pieces of information in a clear and readable way. Each item has a name and is associated with a value.'),
    ('debug', 'bug', NULL, 'server-logic', 'Inspect the values passed to a component as JSON.',
        'Visualize any set of values as JSON.
Can be used to display all the parameters passed to the component.
Useful for debugging: just replace the name of the component you want to debug with ''debug'', and see all the top-level and row-level parameters that are passed to it, and their types.'),
    ('divider', 'separator', '0.18.0', 'page-layout', 'Separate sections with a horizontal rule.',
        'Dividers help organize content and make the interface layout clear and uncluttered.'),
    ('download', 'download', '0.37.0', 'http-responses', 'Send a file directly to the visitor.',
        '
The *download* component lets a page immediately return a file to the visitor.

Instead of showing a web page, it sends the file''s bytes as the whole response,
so it should be used **at the very top of your SQL page** (before the shell or any other page contents).
It is an error to use this component after another component that would display content.

## Sending a file

- You provide the file content using a [data URL](https://developer.mozilla.org/en-US/docs/Web/HTTP/Basics_of_HTTP/Data_URIs).
A data URL is just a text string that contains both the file type and the actual data.
- Optionally, you provide a "filename" so the browser shows a proper Save As name.
If you do not provide a filename, many browsers will try to display the file inline (for example images or JSON), depending on the content type.
- You link to the page that uses the download component from another page, using the [button](/component.sql?component=button) component for example.

## Data URL format

- It looks like this: `data:[content-type][;base64],DATA`
- Examples:
  - Plain text (URL-encoded): `data:text/plain,Hello%20world`
  - JSON (URL-encoded): `data:application/json,%7B%22message%22%3A%22Hi%22%7D`
  - Binary data (Base64): `data:application/octet-stream;base64,SGVsbG8h`

Tips:
- Use URL encoding when you have textual data. You can use [`sqlpage.url_encode(source_text)`](/functions?function=url_encode) to encode the data.
- Use Base64 when you have binary data (images, PDFs, or content that may include special characters).
- Use [`sqlpage.read_file_as_data_url(file_path)`](/functions?function=read_file_as_data_url) to read a file from the server and return it as a data URL.

> Keep in mind that large files are better served from disk or object storage. Data URLs are best for small to medium files.
There is a big performance penalty for loading large files as data URLs, so it is not recommended.
'),
    ('dynamic', 'repeat', NULL, 'server-logic', 'Render SQLPage components described by JSON data.',
        'Renders other components, given their properties as JSON.
If you are looking for a way to run FOR loops, to share similar code between pages of your site,
or to render multiple components for every line returned by your SQL query, then this is the component to use'),
    ('empty_state', 'info-circle', '0.35.0', 'forms-and-feedback', 'Explain an empty view and offer the reader a next step.',
        'Displays a large placeholder message to communicate a single information to the user and invite them to take action.

Typically includes a title, an optional icon/image, descriptive text (rich text formatting and images supported via Markdown), and a call-to-action button.

Ideal for first-use screens, empty data sets, "no results" pages, or error messages.'),
    ('facet', 'filter', '0.46.0', 'navigation', 'Let readers choose filters for a dataset.',
        '
Navigation links for filtering a dataset by a category, status, owner, or other attribute.

This component only renders the filter navigation. **Your SQL query is responsible for filtering the data** based on the URL parameter selected by the user.

Use it alongside a [table](?component=table), [list](?component=list), or [card](?component=card). The links use GET parameters, so the selected filter can be bookmarked and shared.

Set `compact` to display the facets in a dropdown, which is useful for a moderate number of choices or on narrow screens. Use `selected_facet` to show the active facet in the closed dropdown. `all_link` and `all_title` add a link that clears the filter.

The following portable pattern filters a table by category. `sqlpage.link` preserves the current page path while safely generating the URL.

```sql
select ''table'' as component;
select title, category
from my_table
where $category is null or category = $category;

select ''facet'' as component,
    ''Category'' as description,
    sqlpage.link(sqlpage.path(), json_object(''category'', null)) as all_link,
    $category is null as all_active;
select category as title,
    sqlpage.link(sqlpage.path(), json_object(''category'', category)) as link,
    category = $category as active
from my_table
group by category
order by category;
```
'),
    ('foldable', 'chevrons-down', '0.29.0', 'page-layout', 'Let readers expand individual sections to see their contents.',
        'A foldable list of elements which can be expanded individually.'),
    ('form', 'cursor-text', NULL, 'forms-and-feedback', 'Collect input with text fields, file uploads, and other controls.',
        '
## Building forms in SQL

The form component will display a series of input fields of various types, that can be filled in by the user.
When the user submits the form, the data is posted to an SQL file specified in the `action` property.

### Handling submitted values

The receiving SQL page will be able to handle the data,
and insert it into the database, use it to perform a search, format it, update existing data, etc.

A value in a field named "x" will be available as `:x` in the SQL query of the target page.

### Form projects

 - [A multi-step form](https://github.com/sqlpage/SQLPage/tree/main/examples/forms-with-multiple-steps), guiding the user through a process without overwhelming them with a large form.
 - [File upload form](https://github.com/sqlpage/SQLPage/tree/main/examples/image%20gallery%20with%20user%20uploads), letting users upload images to a gallery.
 - [Rich text editor](https://github.com/sqlpage/SQLPage/tree/main/examples/rich-text-editor), letting users write text with bold, italics, links, images, etc.
 - [Master-detail form](https://github.com/sqlpage/SQLPage/tree/main/examples/master-detail-forms), to edit a list of structured items.
 - [Form with a variable number of fields](https://github.com/sqlpage/SQLPage/tree/main/examples/forms%20with%20a%20variable%20number%20of%20fields), when the fields are not known in advance.
 - [Demo of all input types](/examples/form), showing all the input types supported by SQLPage.
'),
    ('hero', 'home', NULL, 'page-layout', 'Introduce a page with a headline, media, and a call to action.',
        'Display a large title and description for your page, with an optional large illustrative image. Useful in your home page, for instance.'),
    ('html', 'html', '0.25.0', 'page-layout', 'Insert your own HTML markup into the page.',
        'Include raw HTML in the output. For advanced users only. Use this component to create complex layouts or to include external content.
    Be very careful when using this component with user-generated content, as it can lead to security vulnerabilities.
    Use this component only if you are familiar with the security implications of including raw HTML, and understand the risks of cross-site scripting (XSS) attacks.'),
    ('http_header', 'world-www', NULL, 'http-responses', 'Set response headers for caching, content types, and more.',
        '
An advanced component to set arbitrary HTTP headers: can be used to set a custom caching policy to your pages, or implement custom redirections, for example.
If you are a beginner, you probably don''t need this component.

When used, this component has to be the first component in the page, because once the page is sent to the browser, it is too late to change the headers.

HTTP headers are additional pieces of information sent with responses to web requests that provide instructions
or metadata about the data being sent — for example,
setting cache control directives to control caching behavior
or specifying the content type of a response.

Any valid HTTP header name can be used as a top-level parameter for this component.
The examples shown here are just that, examples; and you can create any custom header
if needed simply by declaring it.

If your header''s name contains a dash or any other special character,
you will have to use your database''s quoting mechanism to declare it.
In standard SQL, you can use double quotes to quote identifiers (like "X-My-Header"),
in Microsoft SQL Server, you can use square brackets (like [X-My-Header]).
        '),
    ('json', 'code', '0.9.0', 'http-responses', 'Return query results as JSON for an API.',
        'Converts SQL query results into the JSON machine-readable data format. Ideal to quickly build APIs for interfacing with external systems.

**JSON** is a widely used data format for programmatic data exchange.
For example, you can use it to integrate with web services written in different languages,
with mobile or desktop apps, or with [custom client-side components](/custom_components.sql) inside your SQLPage app.

Use it when your application needs to expose data to external systems.
If you only need to render standard web pages,
and do not need other software to access your data,
you can ignore this component.

This component **must appear at the top of your SQL file**, before any other data has been sent to the browser.
An HTTP response can have only a single datatype, and it must be declared in the headers.
So if you have already called the `shell` component, or another traditional HTML component,
you cannot use this component in the same file.

SQLPage can also return JSON or JSON Lines when the incoming request says it prefers them with an HTTP `Accept` header, so the same `/users.sql` page can show a table in a browser but return raw data to `curl -H "Accept: application/json" http://localhost:8080/users.sql`.

Use this component when you want to control the payload or force JSON output even for requests that would normally get HTML.
'),
    ('list', 'list', NULL, 'display-data', 'Present rows as a vertical list with optional links and icons.',
        'A vertical list of items. Each item can be clickable and link to another page.'),
    ('log', 'logs', '0.37.1', 'server-logic', 'Write a message to the SQLPage server log.',
        'A component that writes messages to the server logs.
When a page runs, it prints your message to the terminal/console (standard error).
Use it to track what happens and troubleshoot issues.

## Reading log messages

- Running from a terminal (Linux, macOS, or Windows PowerShell/Command Prompt): they show up in the window.
- Docker: run `docker logs <container_name>`.
- Linux service (systemd): run `journalctl -u sqlpage`.
- This component''s output is written to [standard error (stderr)](https://en.wikipedia.org/wiki/Standard_streams#Standard_error_(stderr)). SQLPage request access logs are separate and are written to standard output (stdout).
'),
    ('login', 'password-user', '0.39.0', 'forms-and-feedback', 'Display a sign-in form for a username and password.',
        '
The login component is an authentication form with numerous customization options.
It offers the main functionalities for this type of form.
The user can enter their username and password.
There are many optional attributes such as the use of icons on input fields, the insertion of a link to a page to reset the password, an option for the application to maintain the user''s identity via a cookie.
It is also possible to set the title of the form, display the company logo, or customize the appearance of the form submission button.

This component should be used in conjunction with other components such as [authentication](component.sql?component=authentication) and [cookie](component.sql?component=cookie).
It does not implement any logic and simply collects the username and password to pass them to the code responsible for authentication.

A few things to know :
- The form uses the POST method to transmit information to the destination page,
- The user''s username and password are entered into fields with the names `username` and `password`,
- To obtain the values of username and password, you must use the variables `:username` and `:password`,
- When you set the `remember_me_text` property, the variable `:remember` becomes available after form submission to check if the user checked the "remember me" checkbox.
'),
    ('map', 'map', '0.8.0', 'display-data', 'Plot locations and geographic shapes on an interactive map.',
        '

## Visualize SQL data on a map.

The map component displays a custom interactive map with markers on it.

In its simplest form, the component displays points on a map from a table of latitudes and longitudes.
But it can also be used by cartographers in combination with PostgreSQL''s PostGIS or SQLite''s spatialite,
to create custom visualizations of geospatial data.
Use the `geojson` property to generate rich maps from a GIS database.

### Example Use Cases

1. **Store Locator**: Build an interactive map to find the nearest store information using SQL-stored geospatial data.
2. **Delivery Route Optimization**: Visualize the results of delivery route optimization algorithms.
3. **Sales Heatmap**: Identify high-performing regions by mapping sales data stored in SQL.
4. **Real-Time Tracking**: Create dynamic dashboards that track vehicles, assets, or users live using PostGIS or MS SQL Server geospatial time series data. Use the [shell](?component=shell) component to auto-refresh the map.
5. **Demographic Insights**: Map customer demographics or trends geographically to uncover opportunities for growth or better decision-making.
'),
    ('modal', 'app-window', '0.36.0', 'forms-and-feedback', 'Open a dialog over the page for details, forms, or media.',
        '
Defines the a temporary popup box displayed on top of a webpage’s content.
Useful for displaying additional information, help, or collect data from users.

Modals are closed by default, and can be opened by clicking on a button or link targeting their ID.'),
    ('pagination', 'sailboat-2', '0.40.0', 'navigation', 'Link to other pages of a query result.',
        '
Navigation links to go to the first, previous, next, or last page of a dataset.
Useful when data is divided into pages, each containing a fixed number of rows.

This component only handles the display of pagination.
**Your sql queries are responsible for filtering data** based on the page number passed as a URL parameter.

This component is typically used in conjunction with a [table](?component=table),
[list](?component=list), or [card](?component=card) component.

The pagination component displays navigation buttons (first, previous, next, last) customizable with text or icons.

For large numbers of pages, an offset can limit the visible page links.

This SQLite example uses the first page when no offset is supplied. Order by a unique key so successive pages have a stable order.
```sql
set offset = max(0, coalesce(cast($offset as integer), 0));
select ''table'' as component;
select * from my_table order by id limit 100 offset cast($offset as integer);

select ''pagination'' as component;
with recursive pages as (
    select 0 as offset
    union all
    select offset + 100 from pages
    where offset + 100 < (select count(*) from my_table)
)
select
    (offset/100+1) as contents,
    sqlpage.link(sqlpage.path(), json_object(''offset'', offset)) as link,
    offset = cast($offset as integer) as active
from pages;
```

For more advanced usage, the [pagination guide](blog.sql?post=How+to+use+the+pagination+component) provides a complete tutorial.
'),
    ('redirect', 'arrow-right', '0.7.2', 'http-responses', 'Send the visitor to another URL.',
        'Redirects the user to another page.

This component helps you:
1. Send users to a different page
1. Stop execution of the current page

### Conditional logic

There is no `IF` statement in SQL. Even when you use a [`CASE` expression](https://modern-sql.com/caniuse/case_(simple)), all branches are always evaluated (and only one is returned).

To conditionally execute a component or a [SQLPage function](/functions.sql), you can use the `redirect` component.
A common use case is error handling. You may want to proceed with the rest of a page only when certain pre-conditions are met.

```sql
SELECT
    ''redirect'' AS component,
    ''error_page.sql'' AS link
WHERE NOT your_condition;

-- The rest of the page is only executed if the condition is true
```
### Technical limitation

You must use this component **at the beginning of your SQL file**, before any other components that might send content to the browser.
Since the component needs to tell the browser to go to a different page by sending an *HTTP header*,
it will fail if the HTTP headers have already been sent by the time it is executed.

> **Important difference from [http_header](?component=http_header)**
>
> This component completely stops the page from running after it''s called.
> This makes it a good choice for protecting sensitive information from unauthorized users.

'),
    ('rss', 'rss', '0.20.0', 'http-responses', 'Publish an RSS feed from query results.',
        'Produces a data flow in the RSS format.
Can be used to generate a podcast feed.
To use this component, you must first return an HTTP header with the "application/rss+xml" content type (see http_header component). Next, you must use the shell-empty component to avoid that SQLPage generates HTML code.'),
    ('shell', 'layout-navbar', NULL, 'page-layout', 'Set the page layout, navigation, branding, and footer.',
        '
Customize the overall layout, header and footer of the page.

This is a special component that provides the page structure wrapping all other components on your page.

It generates the complete HTML document including the `<head>` section with metadata, title, and stylesheets,
as well as the navigation bar, main content area, and footer.

If you don''t explicitly call the shell component at the top of your SQL file, SQLPage will automatically
add a default shell component before your first try to display data on the page.

Use the shell component to customize page-wide settings like the page title, navigation menu, theme, fonts,
and to include custom visual styles (with CSS) or interactive behavior (with JavaScript) that should be loaded on the page.
'),
    ('status_bar', 'layout-bottombar', '0.49.0', 'navigation', 'Show status messages and links in a horizontal bar.',
        'Display short status messages and links in a single horizontal bar. Each row adds one segment. When there are several segments, the last one aligns to the far edge. If the segments do not all fit, scroll the bar horizontally to see the rest.'),
    ('status_code', 'error-404', NULL, 'http-responses', 'Set the HTTP status code returned by a page.',
        'Sets the HTTP response code for the current page.

This is an advanced technical component.
You typically need it when building internet-facing APIs and websites,
but you may not need it for simple internal applications.

- Indicating operation results when using [SQLPage as an API](?component=json)
  - `200`: *OK*, for successful operations
  - `201`: *Created*, for successful record insertion
  - `404`: *Not Found*, for missing resources
  - `500`: *Internal Server Error*, for failed operations
- Handling data validation errors
  - `400`: *Bad Request*, for invalid data
- Enforcing access controls
  - `403`: *Forbidden*, for unauthorized access
  - `401`: *Unauthorized*, for unauthenticated access
- Tracking system health
  - `500`: *Internal Server Error*, for failed operations

For search engine optimization:
- Use `404` for deleted content to remove outdated URLs from search engines
- For redirection from one page to another, use
  - `301` (moved permanently), or
  - `302` (moved temporarily)
- Use `503` during maintenance'),
    ('steps', 'dots-circle-horizontal', NULL, 'navigation', 'Mark progress through the stages of a task.',
        'Guide users through multi-stage processes, displaying a clear list of previous and future steps.'),
    ('tab', 'row-insert-bottom', '0.9.5', 'navigation', 'Switch between related pages using labeled tabs.',
        'Build a tabbed interface, with each tab being a link to a page. Each tab can be in two states: active or inactive.'),
    ('table', 'table', NULL, 'display-data', 'Turn query results into a sortable, searchable table.',
        'A table with optional filtering and sorting.
Unlike most others, this component does not have a fixed set of item properties, any property that is used will be rendered directly as a column in the table.
Tables can contain rich text, including images, links, and icons. Table rows can be styled with a background color, and the table can be made striped, hoverable, and bordered.

Advanced users can apply custom styles to table columns using a CSS class with the same name as the column, and to table rows using the `_sqlpage_css_class` property.
'),
    ('text', 'align-left', NULL, 'page-layout', 'Write paragraphs using plain text or Markdown.',
        'A paragraph of text. The entire component will render as a single paragraph, with each item being rendered as a span of text inside it, the styling of which can be customized using parameters.'),
    ('timeline', 'git-commit', '0.13.0', 'display-data', 'Arrange events along a vertical timeline.',
        'A list of events with a vertical line connecting them.'),
    ('title', 'letter-case-upper', '0.19.0', 'page-layout', 'Add a heading and choose its level.',
        '`level` sets the HTML heading (`h1` through `h6`). Use level 1 for the page title, level 2 for sections, and level 3 for subsections so readers can navigate by heading.'),
    ('toast', 'notification', '0.46.0', 'forms-and-feedback', 'Show a brief notification above the page.',
        '
Displays a brief notification above the page. Each top-level `toast` row creates one notification, and consecutive toasts at the same position are queued in a shared stack.

Ordinary notifications use `role="status"` and `aria-live="polite"`. Colored variants retain a readable contrasting foreground. Automatic dismissal and the manual close control are configured independently.'),
    ('tracking', 'timeline-event-text', '0.18.0', 'display-data', 'Show a sequence of activity or status changes as colored segments.',
        'Component for visualising activity logs or other monitoring-related data.');

WITH copy(name, category, summary) AS (VALUES
    ('client_ip', 'request-data', 'Get the IP address of the client making the request.'),
    ('cookie', 'request-data', 'Read a named cookie from the incoming request.'),
    ('header', 'request-data', 'Read the value of one HTTP request header.'),
    ('headers', 'request-data', 'Read all HTTP request headers as a JSON object.'),
    ('path', 'request-data', 'Get the URL path of the current request.'),
    ('protocol', 'request-data', 'Identify whether the request used HTTP or HTTPS.'),
    ('request_body', 'request-data', 'Read the raw request body as text.'),
    ('request_body_base64', 'request-data', 'Read a binary request body as a Base64 string.'),
    ('request_method', 'request-data', 'Get the HTTP method, such as GET or POST.'),
    ('variables', 'request-data', 'Read request or page variables as a JSON object.'),

    ('link', 'links-and-routing', 'Build a page URL with optional query parameters and a fragment.'),
    ('regex_match', 'links-and-routing', 'Match text against a regular expression and extract capture groups.'),
    ('set_variable', 'links-and-routing', 'Build a link to this page with a query parameter changed or removed.'),
    ('url_encode', 'links-and-routing', 'Encode text for use in a URL.'),

    ('persist_uploaded_file', 'files-and-uploads', 'Save an uploaded file and return its path.'),
    ('persist_uploaded_files', 'files-and-uploads', 'Save multiple uploads from one field and return their file details.'),
    ('read_file_as_data_url', 'files-and-uploads', 'Read a file as a data URL for embedding in a page.'),
    ('read_file_as_text', 'files-and-uploads', 'Read the text of a UTF-8 file from the web root.'),
    ('uploaded_file_mime_type', 'files-and-uploads', 'Read the media type supplied by the browser for an uploaded file.'),
    ('uploaded_file_name', 'files-and-uploads', 'Read the original filename supplied by the browser.'),
    ('uploaded_file_path', 'files-and-uploads', 'Get the temporary path of an uploaded file.'),

    ('basic_auth_password', 'identity-and-security', 'Read the password sent with HTTP Basic authentication.'),
    ('basic_auth_username', 'identity-and-security', 'Read the username sent with HTTP Basic authentication.'),
    ('hash_password', 'identity-and-security', 'Hash a password with Argon2id for storage.'),
    ('hmac', 'identity-and-security', 'Sign data with a shared secret using HMAC.'),
    ('oidc_logout_url', 'identity-and-security', 'Build a sign-out URL for an OpenID Connect session.'),
    ('random_string', 'identity-and-security', 'Generate a cryptographically secure random string.'),
    ('user_info', 'identity-and-security', 'Read a named claim for the signed-in user.'),
    ('user_info_token', 'identity-and-security', 'Read all claims from the user''s OpenID Connect ID token.'),

    ('fetch', 'external-services', 'Send an HTTP request and read the response body.'),
    ('fetch_with_meta', 'external-services', 'Send an HTTP request and read its status, headers, and body.'),
    ('send_mail', 'external-services', 'Send email with optional attachments through an SMTP server.'),

    ('configuration_directory', 'server-and-runtime', 'Locate the directory for SQLPage configuration and templates.'),
    ('current_working_directory', 'server-and-runtime', 'Get the working directory of the SQLPage server process.'),
    ('environment_variable', 'server-and-runtime', 'Read a named environment variable from the server.'),
    ('exec', 'server-and-runtime', 'Run a program on the server and capture its output.'),
    ('run_sql', 'server-and-runtime', 'Run another SQLPage file and return its rows as JSON.'),
    ('version', 'server-and-runtime', 'Read the version of SQLPage serving the page.'),
    ('web_root', 'server-and-runtime', 'Locate the directory that holds the site''s public files.')
)
UPDATE sqlpage_functions SET (catalog_category, catalog_summary) = (copy.category, copy.summary)
FROM copy WHERE sqlpage_functions.name = copy.name;

-- The catalog, topic navigation, and reference pages use the same entries and links.
CREATE VIEW reference_entry AS
WITH entries AS (
    SELECT 'component' AS kind, name, icon, catalog_category, catalog_summary,
        description AS description_md, introduced_in_version, NULL AS return_type,
        '/component.sql?component=' || name AS link,
        (SELECT count(*) FROM example WHERE example.component = component.name) AS example_count,
        NULL AS arguments
    FROM component
    UNION ALL
    SELECT 'function', name, icon, catalog_category, catalog_summary,
        description_md, introduced_in_version, return_type, '/functions.sql?function=' || name, NULL,
        coalesce((SELECT group_concat(CASE WHEN optional THEN '[' || name || ']' ELSE name END, ', ' ORDER BY "index")
            FROM sqlpage_function_parameters WHERE "function" = f.name), '')
    FROM sqlpage_functions AS f
)
SELECT kind, name, icon, link, description_md, introduced_in_version, return_type, example_count, arguments,
    coalesce(category.id, 'other') AS category_id,
    coalesce(category.title, 'Other') AS category_title,
    coalesce(category.sort_order, 99) AS category_order,
    coalesce(catalog_summary, substr(trim(description_md, char(10) || ' #'), 1,
        instr(trim(description_md, char(10) || ' #') || char(10), char(10)) - 1)) AS summary
FROM entries
LEFT JOIN reference_category AS category ON category.id = entries.catalog_category;

-- The section is part of the anchor: a component can accept the same name at both levels.
CREATE VIEW reference_parameter AS
WITH fields AS (
    SELECT 'component' AS kind, component AS entry,
        CASE WHEN top_level THEN 'top-level-parameters' ELSE 'row-level-parameters' END AS section,
        name, type, optional, description_md, optional AS position
    FROM parameter
    UNION ALL
    SELECT 'function', "function", 'parameters', name, type, optional, description_md, "index"
    FROM sqlpage_function_parameters
), sections(section, title, introduction, section_order) AS (VALUES
    ('top-level-parameters', 'Top-level parameters', 'Set these in the SELECT that names the component.', 1),
    ('row-level-parameters', 'Row-level parameters', 'Return these columns in the rows that follow the component.', 2),
    ('parameters', 'Parameters', NULL, 1)
)
SELECT fields.*, title, introduction, section_order, section || '-' || name AS anchor
FROM fields JOIN sections USING (section);
