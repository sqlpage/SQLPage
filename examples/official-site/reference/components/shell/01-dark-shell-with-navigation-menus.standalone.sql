/*
A dark shell with navigation menus

This example configures a dark shell with menus linking to pages on this site.

Each `menu_item` object defines a link or a dropdown. The "Community" menu links to the blog, issue tracker, discussions, and source code. SQLite's `json()` function marks the literal values as JSON.

See the [page layouts demo](/examples/layouts.sql) for more layout options.
*/
select
    'shell' as "component",
    'SQLPage: SQL websites' as "title",
    'SQLPage' as "navbar_title",
    '/' as "link",
    JSON('{"title": "About", "submenu": [
        {"link": "/safety.sql", "title": "Security", "icon": "lock"},
        {"link": "/performance.sql", "title": "Performance", "icon": "bolt"},
        {"link": "https://github.com/sqlpage/SQLPage/blob/main/LICENSE.txt", "title": "License", "icon": "file-text"},
        {"link": "/blog.sql", "title": "Articles", "icon": "book"}
    ]}') as "menu_item",
    JSON('{"title": "Examples", "submenu": [
        {"link": "/examples/tabs/", "title": "Tabs", "icon": "layout-navbar"},
        {"link": "/examples/layouts.sql", "title": "Layouts", "icon": "layout"},
        {"link": "/examples/multistep-form", "title": "Forms", "icon": "edit"},
        {"link": "/examples/handle_picture_upload.sql", "title": "File uploads", "icon": "upload"},
        {"link": "/examples/authentication/", "title": "Password protection", "icon": "password-user"},
        {"link": "https://github.com/sqlpage/SQLPage/blob/main/examples/", "title": "All examples & demos", "icon": "code"}
    ]}') as "menu_item",
    JSON('{"title": "Community", "submenu": [
        {"link": "/blog.sql", "title": "Blog", "icon": "book"},
        {"link": "https://github.com/sqlpage/SQLPage/issues", "title": "Report a bug", "icon": "bug"},
        {"link": "https://github.com/sqlpage/SQLPage/discussions", "title": "Discussions", "icon": "message"},
        {"link": "https://github.com/sqlpage/SQLPage", "title": "GitHub", "icon": "brand-github"}
    ]}') as "menu_item",
    JSON('{"title": "Documentation", "submenu": [
        {"link": "/your-first-sql-website", "title": "Getting started", "icon": "book"},
        {"link": "/components.sql", "title": "All Components", "icon": "list-details"},
        {"link": "/functions.sql", "title": "SQLPage Functions", "icon": "math-function"},
        {"link": "/extensions-to-sql", "title": "Extensions to SQL", "icon": "cube-plus"},
        {"link": "/custom_components.sql", "title": "Custom Components", "icon": "puzzle"},
        {"link": "https://github.com/sqlpage/SQLPage/blob/main/configuration.md#configuring-sqlpage", "title": "Configuration", "icon": "settings"}
    ]}') as "menu_item",
    JSON('{"title": "Search", "link": "/search.sql"}') as "menu_item",
    'boxed' as "layout",
    'en-US' as "language",
    'Go from SQL queries to web applications in an instant.' as "description",
    'https://sql-page.com/sqlpage_social_preview.webp' as "preview_image",
    'dark' as "theme",
    19 as "font_size",
    '/assets/icon.webp' as "image",
    '/favicon.ico' as "favicon",
    '/assets/highlightjs-launch.js' as "javascript_module",
    '/assets/highlightjs-and-tabler-theme.css' as "css",
    '[Built with SQLPage](https://github.com/sqlpage/SQLPage/tree/main/examples/official-site)' as "footer";
