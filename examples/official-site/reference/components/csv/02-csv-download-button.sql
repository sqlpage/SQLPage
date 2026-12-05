/*
CSV download button

This will generate a button to download the CSV file.
The button element itself will embed the entire contents of the CSV file, so it should not be used for large files.
The file will be entirely loaded in memory on the user's browser, even if the user does not click on the button.
For smaller files, this is easier and faster to use than creating a separate SQL file to generate the CSV.
*/
select
    'csv' as "component",
    'Download my data' as "title",
    'people' as "filename",
    'file-download' as "icon",
    'green' as "color",
    ';' as "separator",
    TRUE as "bom";

select 'Ophir' as "Forename", 'Lojkine' as "Surname", 'lovasoa' as "Pseudonym"
union all select 'Linus', 'Torvalds', 'torvalds';
