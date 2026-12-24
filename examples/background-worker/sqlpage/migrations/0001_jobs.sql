create table sales_reports (
    id uuid primary key default gen_random_uuid(),
    csv_data text not null,
    created_at timestamptz not null default now(),
    status text not null default 'pending' check (status in ('pending', 'done', 'failed')),
    row_count integer,
    sku_count integer,
    units bigint,
    top_sku text,
    top_units bigint
);

-- Skip completed reports when looking for the oldest work.
create index sales_reports_pending on sales_reports (created_at, id) where status = 'pending';

-- Index a fixed-size digest of the original UTF-8 text, including line endings.
create function sales_csv_hash(data text) returns bytea
language sql immutable strict as $$
    select sha256(convert_to(data, 'UTF8'));
$$;

create unique index sales_reports_csv on sales_reports (sales_csv_hash(csv_data));

create function queue_sales_report(data text) returns uuid
language sql as $$
    insert into sales_reports (csv_data) values (data)
    -- A no-op update returns the existing ID even when two uploads race.
    on conflict (sales_csv_hash(csv_data)) do update set id = sales_reports.id
    returning id;
$$;

-- PostgreSQL delivers the notification on commit. Duplicate uploads do not fire it.
create function wake_sales_worker() returns trigger
language plpgsql as $$
begin
    notify sales_reports;
    return null;
end;
$$;

create trigger sales_report_added after insert on sales_reports
for each row execute function wake_sales_worker();
