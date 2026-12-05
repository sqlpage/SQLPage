-- delete expired sessions
delete from user_sessions where created_at < datetime('now', '-1 day');

-- Verify the password before creating a session.
SELECT 'authentication' AS component,
    '/examples/authentication/login.sql?failed' AS link, -- redirect to the login page on error
    (SELECT password_hash FROM users WHERE username = :username) AS password_hash,
    :password AS password;

-- Remembered sessions keep their browser cookie for up to one day.
set token = sqlpage.random_string(32);
insert into user_sessions (session_token, username) values ($token, :username);
select 'cookie' as component, 'session_token' as name, $token as value where :remember is null;
select 'cookie' as component, 'session_token' as name, $token as value, 86400 as max_age where :remember is not null;

-- redirect to the authentication example home page
select 'redirect' as component, '/examples/authentication' as link;
