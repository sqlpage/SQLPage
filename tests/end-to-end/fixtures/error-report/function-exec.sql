-- Use a nonexistent relative executable to exercise the spawn error.
select
    sqlpage.exec('./sqlpage-diagnostic-command-that-does-not-exist') as contents;
