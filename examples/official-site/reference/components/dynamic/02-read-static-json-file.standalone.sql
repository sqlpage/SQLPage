/*
Static component data in JSON files

Open the demo to load the navigation from [the shared JSON file](/examples/reference/shared-shell.json). Each page can load that same file.
*/
select 'dynamic' as component, sqlpage.read_file_as_text('examples/reference/shared-shell.json') as properties;
select 'text' as component, 'Follow a menu item to its component reference.' as contents;
