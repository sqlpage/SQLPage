/*
Redirect a user to the login page

Open the page before and after signing in with demo credentials `user` / `user`.
*/
select 'redirect' as component, '/examples/authentication/login.sql' as link
where not exists (select 1 from user_sessions where session_token = sqlpage.cookie('session_token')
    and created_at >= datetime('now', '-1 day'));
select 'text' as component, 'You have a current session.' as contents;
select 'Sign out' as contents, '/examples/authentication/logout.sql' as link;
