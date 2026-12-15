/*
Custom validation buttons and field widths

This example illustrates the use of custom validation buttons and half-width fields.
*/
select
    'form' as "component",
    'User' as "title",
    'Create new user' as "validate",
    'green' as "validate_color",
    'Clear' as "reset";

select 'first_name' as "name", 'First name' as "label", 'John' as "placeholder", 4 as "width"
union all select 'middle_name', 'Middle name', 'Fitzgerald', 4
union all select 'last_name', 'Last name', 'Doe', 4
union all select 'email', 'Email', 'john.doe@gmail.com', 12;

select 'password' as "name", 'Password' as "label", 'password' as "type", 6 as "width"
union all select 'password_confirmation', 'Password confirmation', 'password', 6;

select
    'terms' as "name",
    'I accept the terms and conditions' as "label",
    'checkbox' as "type",
    TRUE as "required";
