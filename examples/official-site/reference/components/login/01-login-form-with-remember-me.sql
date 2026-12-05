/*
Using the main options of the login component

When the user clicks the "Sign in" button, the form is submitted to the `/examples/show_variables.sql` page.
There, you will have access to the variables:
 - `:username`: the username entered by the user
 - `:password`: the password entered by the user
 - `:remember`: the string "on" if the checkbox was checked, or NULL if it was not checked
*/
select
    'login' as "component",
    '/examples/show_variables.sql' as "action",
    '/assets/icon.webp' as "image",
    'Please login to your account' as "title",
    'Username' as "username",
    'Password' as "password",
    FALSE as "autofocus",
    'user' as "username_icon",
    'lock' as "password_icon",
    'Forgot your password?' as "forgot_password_text",
    '/examples/show_variables.sql?action=reset_password' as "forgot_password_link",
    'Remember me' as "remember_me_text",
    'Don''t have an account? [Register here](/examples/show_variables.sql?action=register)' as "footer_md",
    'Sign in' as "validate";
