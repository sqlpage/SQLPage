/*
Basic login form

Sign in with the sample username `user` and password `user`. The protected page shows the account role and a sign-out link.
*/
select
    'login' as "component",
    '/examples/authentication/create_session_token.sql' as action,
    'Try user / user' as title,
    'Username' as "username",
    'Password' as "password",
    FALSE as "autofocus";
