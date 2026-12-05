/*
Sign in and remember the session

Sign in with the sample username `user` and password `user`. The protected page shows the account role and a sign-out link.
*/
select
    'login' as "component",
    '/examples/authentication/create_session_token.sql' as "action",
    '/assets/icon.webp' as "image",
    'Please login to your account' as "title",
    'Username' as "username",
    'Password' as "password",
    FALSE as "autofocus",
    'user' as "username_icon",
    'lock' as "password_icon",
    'Remember me for one day' as remember_me_text,
    'Try **user** / **user** or **admin** / **admin**.' as footer_md, 'Sign in' as validate;
