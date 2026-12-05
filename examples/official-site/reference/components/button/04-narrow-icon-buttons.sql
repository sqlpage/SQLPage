/*
Icon buttons using the narrow property
*/
select 'button' as "component";

select '#' as "link", TRUE as "narrow", 'edit' as "icon", 'primary' as "color", 'Edit' as "tooltip"
union all select '#', TRUE, 'trash', 'danger', 'Delete'
union all select '#', TRUE, 'corner-down-right', 'info', 'Preview'
union all select '#', TRUE, 'download', 'success', 'Download'
union all select '#', TRUE, 'upload', 'warning', 'Upload'
union all select '#', TRUE, 'info-circle', 'cyan', 'Info'
union all select '#', TRUE, 'help-circle', 'purple', 'Help'
union all select '#', TRUE, 'settings', 'indigo', 'Settings';
