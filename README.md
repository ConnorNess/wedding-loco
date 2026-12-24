# wedding-loco

A minimal Loco (Axum) development app. The only prerequisite is Docker
with Compose and Linux containers. Rust and Cargo run inside Docker.

## Run

From the repository root, run

```sh
docker compose up --build
```

The first build downloads and compiles Rust dependencies. Once the server
starts, open [localhost:5150](http://localhost:5150/) to see the wedding welcome page.
The port is bound to the local machine only.

Cargo Watch polls `src/`, `migration/`, `config/` and `Cargo.toml` for changes and restarts
the server automatically. Compose keeps downloaded crates and build output
in named volumes between runs.

## SQLite

Once the app is healthy, open [SQLite Web](http://127.0.0.1:5151/) to
inspect the development database. The viewer is read-only, local and
unauthenticated. Use it only with development data. Set
`WEDDING_DB_VIEWER_PORT` in `.env` to change its port. To start just the app,
run `docker compose up --build app`. If the viewer is already running, stop
it with `docker compose stop sqlite-web`.

Compose stores `/data/wedding.sqlite3` in the `wedding-data` volume.
`docker compose down` preserves it. **`docker compose down -v` deletes the
database and build caches.** Tests use a separate in-memory database.

### Migrations

Loco applies pending migrations on development startup. A fresh database
contains only the `seaql_migrations` history table. Generate new migrations
under `migration/src/` and leave applied migrations unchanged.

```sh
# Example for a future guests table
docker compose exec app cargo loco generate migration CreateGuests name:string

# Inspect migration status and apply any pending migrations
docker compose exec app cargo loco db status
docker compose exec app cargo loco db migrate

# Roll back the latest migration (can delete data)
docker compose exec app cargo loco db down
```

The next development startup reapplies a rolled-back migration if it is
still registered. Production requires a SQLite `DATABASE_URL` and explicit
migration before startup. Keep the viewer out of production.

## Check the app

Run these commands in another terminal while the app is running.

```sh
docker compose exec app cargo fmt --all -- --check
docker compose exec app cargo clippy --locked --all-targets -- -D warnings
docker compose exec app cargo test --locked
docker compose exec app cargo loco routes
```

Stop the app with `docker compose down`. This preserves the build cache.
