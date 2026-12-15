/*
Pricing Plans Display
*/
select
    'columns' as "component";

select
    'Start Plan' as "title",
    '€18' as "value",
    'Perfect for testing and small-scale projects' as "description",
    '128MB Database' as "item",
    'SQLPage hosting' as "item",
    'Community support' as "item",
    'https://datapage.app' as "link",
    'Start Free Trial' as "button_text",
    '/month' as "small_text";

select
    'Pro Plan' as "title",
    '€40' as "value",
    'rocket' as "icon",
    'For growing projects needing enhanced features' as "description",
    JSON('{"icon":"database","color":"blue","description":"1GB Database"}') as "item",
    JSON('{"icon":"headset","color":"green","description":"Priority Support"}') as "item",
    JSON('{"icon":"world","color":"purple","description":"Custom Domain"}') as "item",
    'https://datapage.app' as "link",
    'Start Free Trial' as "button_text",
    'indigo' as "button_color",
    'indigo' as "value_color",
    '/month' as "small_text";

select
    'Enterprise Plan' as "title",
    '€600' as "value",
    'building-skyscraper' as "icon",
    'For large-scale operations with custom needs' as "description",
    JSON('{"icon":"database-plus","description_md":"**Custom Database Scaling**"}') as "item",
    JSON('{"icon":"shield-lock","description_md":"**Enterprise Auth** with Single Sign-On"}') as "item",
    JSON('{"icon":"headset","description_md":"**Monthly** Expert Support time"}') as "item",
    JSON('{"icon":"file-certificate","description_md":"**SLA** with guaranteed uptime"}') as "item",
    'mailto:contact@datapage.app' as "link",
    'Contact Us' as "button_text",
    '/month' as "small_text",
    '_blank' as "target";
