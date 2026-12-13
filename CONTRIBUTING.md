# Contributing to SQLPage

## Setup and build

Install stable Rust and Node.js (see [CI](./.github/actions/install-frontend-dependencies/action.yml)
for the Node version), then run this command from a checkout:

```bash
npm run build:rust
```

This installs locked npm dependencies, builds browser assets, and creates
`target/debug/sqlpage`. Afterwards, use `cargo build` for Rust changes and
`npm run build` for frontend changes. Add `-- --release` to `npm run build:rust`
for a release build.

Default builds require a system ODBC driver manager. On Linux and macOS,
`--features odbc-static` bundles unixODBC, but database-specific drivers must still
be installed separately. Windows uses its system ODBC driver manager. On Linux,
building SQL Server support requires Perl and Make to compile the bundled
OpenSSL. Published crates include browser assets and do not require Node.js.

### Optional: Nix dev shell

If you have [Nix](https://nixos.org/download/) with flakes enabled, `nix develop` provides the tools above at the versions CI uses. With [direnv](https://direnv.net/), `direnv allow` enters the shell automatically when you enter the directory. When Nix is not installed, direnv leaves your environment unchanged.

| Command | What it runs |
| --- | --- |
| `nix fmt` | rustfmt, Biome, and nixfmt |
| `nix flake check` | formatting, plus the flake's own version assertions |
| `nix run .#lint-rust` | `cargo fmt --check` and `cargo clippy` |
| `nix run .#test-rust` | the Rust test suites |
| `nix run .#test-sql -- <name>` | run a single [SQL test file](./tests/sql_test_files/README.md) |
| `nix run .#test-browser` | the Playwright suites |
| `nix run .#test-examples` | one example's Hurl suite |
| `nix build .#odbc-drivers` | an `odbcinst.ini`; point `ODBCSYSINI` at it for the ODBC tests |

## Validation

For Rust changes:

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

For frontend changes:

```bash
npm run format
npm test
npm run build
```

Keep formatting scoped to changed files. `npm test` checks formatting, lint,
types, and frontend unit tests. Dynamic frontend changes also need Playwright:

```bash
npm run site:build
cd tests/end-to-end
npx playwright install --with-deps --only-shell chromium
npm test
```

Playwright starts its servers on free ports. Set `SQLPAGE_BINARY` to use an already
built executable. Component suites use `fixtures/<suite>/{index.sql,test.ts}` and
import the shared `fixture.ts` harness; root-level `*.spec.ts` files cover the
official site.

Run `npm run site:test` after changing component documentation. It builds the
site, verifies its published examples and search index, and tests the parser.

Run `npx playwright test --grep @accessibility` from `tests/end-to-end` to audit
the official site's component documentation and its live examples in SQLPage's
stock light and dark themes with axe-core. The normal Playwright suite also runs it.
CI also audits each browser fixture's initial page once. Run that project locally
with `AXE_FIXTURES=1 npx playwright test --project=fixture-accessibility`.

To show that an issue exists before you fix it, put the reproduction in a fixture and run it against releases with one command, such as `nix run .#reproduce -- repro_721 postgres v0.35.0 v0.36.1 tree`. The second argument is `sqlite` or `postgres`, and `tree` is your working tree. It prints Playwright's output for each version, then a table you can paste into the issue or pull request. Releases run from their Docker images, from v0.29.0 onwards, and Postgres from `docker compose`. Without Nix, run `npm run reproduce --` in `tests/end-to-end` instead.

To run a whole suite against a release instead, set `SQLPAGE_RELEASE` to its tag, such as `SQLPAGE_RELEASE=v0.47.0 npx playwright test fixtures/tracking`. Both servers then run that release's Docker image against the same fixtures, on ports 18080 and 18081, so the test fails on the release and passes on your working tree. Add `--ui` to watch the page in each step.

The fixtures run on in-memory SQLite. To reproduce an issue with another database, start it with `docker compose up --wait <database>` and set `FIXTURES_DATABASE_URL` to its connection string from the [CI matrix](./.github/workflows/ci.yml), such as `FIXTURES_DATABASE_URL='postgres://root:Password123!@127.0.0.1/sqlpage'`. Only the fixtures server uses it, so the official site keeps its own database, and it works with `SQLPAGE_RELEASE` too.

For examples with `test.hurl`, run
`scripts/test-examples-hurl.sh '<example-path>'` from the repository root.
For the official site, run `npm run site:build` first.

Integration tests use the shared request helpers in [tests/common](./tests/common/mod.rs)
to exercise production routes and middleware. Tests that open a database use
`#[actix_web::rt::test(system = "crate::test_database::System")]` so their pools
finish disconnecting before the runtime exits.

Rust tests default to in-memory SQLite; `DATABASE_URL` selects another database.
For example:

```bash
docker compose up --wait mssql
DATABASE_URL='mssql://root:Password123!@localhost/sqlpage' cargo test
```

Use the [CI matrix](./.github/workflows/ci.yml) for supported backends, connection
strings, and driver setup. On Linux and macOS, `cargo test --features odbc-static`
matches CI's driver-manager linking. Oracle and DuckDB need host ODBC drivers even
when the database runs in a container. For local Oracle runs, add
`-- --test-threads=2` to avoid overwhelming the listener. Check affected matrix results for SQL
execution changes; SQLite alone cannot establish portability.

## Submitting a change

Follow nearby code and tests, add regression coverage, and describe the resulting
behavior and validation in the pull request. Keep changes and formatting focused.
Architectural constraints and documentation maintenance rules are in
[AGENTS.md](./AGENTS.md).

Edit existing documentation in the [official site](./examples/official-site/) in place.
Deployment uses the SQLite database prepared by the site build.

Run `npm run site` to preview changes using the same site build as deployment.

Update [configuration.md](./configuration.md) for configuration changes and
[CHANGELOG.md](./CHANGELOG.md) for user-visible changes in an unreleased version.
