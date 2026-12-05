/*
Rendering rich text using Markdown
*/
select
    'text' as "component",
    TRUE as "article",
    'markdown-example' as "id",
    '
# Markdown in SQLPage

## Simple formatting

Markdown supports **bold**, *italics*, [external links](https://github.com/sqlpage/SQLPage), [links to other pages](/index.sql), and [intra-page links](#markdown-example).

## Lists
### Unordered lists
* SQLPage is easy
* SQLPage is fun
* SQLPage is free

### Ordered lists
1. SQLPage is fast
2. SQLPage is safe
3. SQLPage is open-source

## Code
```sql
SELECT ''list'' AS component;
SELECT name as title FROM users;
```

## Tables

| SQLPage component | Description  | Documentation link  |
| --- | --- | --- |
| text | A paragraph of text. | [Documentation](/component.sql?component=text) |
| list | A list of items. | [Documentation](/component.sql?component=list) |
| steps | A progress indicator. | [Documentation](/component.sql?component=steps) |
| form | A series of input fields. | [Documentation](/component.sql?component=form) |

## Quotes
> Fantastic.
>
> — [HackerNews User](https://news.ycombinator.com/item?id=36194473#36209061) about SQLPage

## Images
![SQLPage logo](https://sql-page.com/favicon.ico)

## Horizontal rules
---

' as "contents_md";
