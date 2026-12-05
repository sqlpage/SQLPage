/*
Download a PDF file from the server

Open the demo to download the SQLPage conference slides. Replace the sample path with a file served by your application.
*/
select 'download' as component, 'SQLPage-talk.pdf' as filename,
    sqlpage.read_file_as_data_url('pgconf/2024-sqlpage-badass.pdf') as data_url;
