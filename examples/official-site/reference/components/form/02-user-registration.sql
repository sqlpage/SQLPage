/*
A user registration form

A user registration form, illustrating the use of required fields, and different input types.
*/
select
    'form' as "component",
    'User' as "title",
    'Create new user' as "validate";

select
    'First name' as "name",
    'John' as "placeholder";

select
    'Last name' as "name",
    TRUE as "required",
    'We need your last name for legal purposes.' as "description";

select
    'Resume' as "name",
    'textarea' as "type";

select
    'Birth date' as "name",
    'date' as "type",
    '2010-01-01' as "max",
    '1994-04-16' as "value";

select
    'Password' as "name",
    'password' as "type",
    '^(?=.*[A-Za-z])(?=.*\d)[A-Za-z\d]{8,}$' as "pattern",
    TRUE as "required",
    '**Password Requirements:** Minimum **8 characters**, at least **one letter** & **one number**. *Tip:* Use a passphrase for better security!' as "description_md";

select
    'I accept the terms and conditions' as "label",
    'terms' as "name",
    'checkbox' as "type",
    TRUE as "required";
