/*
Display HTML source

Displays a block of HTML code.
*/
select
    'code' as "component";

select
    'A HTML5 example' as "title",
    'html' as "language",
    'Here’s the very minimum that an HTML document should contain, assuming it has CSS and JavaScript linked to it.' as "description",
    '<!DOCTYPE html>
<html lang="en">
	<head>
		<meta charset="utf-8">
		<title>title</title>
		<link rel="stylesheet" href="style.css">
		<script src="script.js"></script>
	</head>
	<body>
		<!-- page content -->
	</body>
</html>' as "contents";
