select
    '{"0":"abb"}' as expected,
    sqlpage.regex_match('ab*b|ab*c', 'abbc') as actual;
