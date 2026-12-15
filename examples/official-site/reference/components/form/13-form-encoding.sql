/*
Form Encoding

You can specify the way form data should be encoded by setting the `enctype`
top-level property on the form.

You may also specify `formenctype` on `submit` and `image` type inputs.
This will take precedence over the `enctype` specified on the form and is
useful in the case there are multiple `submit` buttons on the form.
For example, an external site may have specific requirements on encoding type.

As a rule of thumb, ``multipart/form-data`` is best when fields may contain
copious non-ascii characters or for binary data such as an image or a file.
However, ``application/x-www-form-urlencoded`` creates less overhead when
many short ascii text values are submitted.
*/
select
    'form' as "component",
    'post' as "method",
    'multipart/form-data' as "enctype",
    'Submit with different encoding types' as "title",
    'Submit with form encoding type' as "validate",
    '/examples/handle_enctype.sql' as "action";

select
    'data' as "name",
    'text' as "type",
    'Data' as "label",
    TRUE as "required";

select
    'percent_encoded' as "name",
    'submit' as "type",
    'Submit as' as "label",
    4 as "width",
    '/examples/handle_enctype.sql' as "formaction",
    'application/x-www-form-urlencoded' as "formenctype",
    'application/x-www-form-urlencoded' as "value";

select
    'multipart_form_data' as "name",
    'submit' as "type",
    'Submit as' as "label",
    4 as "width",
    '/examples/handle_enctype.sql' as "formaction",
    'multipart/form-data' as "formenctype",
    'multipart/form-data' as "value";
