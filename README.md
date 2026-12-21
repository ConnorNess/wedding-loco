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

Cargo Watch polls `src/`, `config/` and `Cargo.toml` for changes and restarts
the server automatically. Compose keeps downloaded crates and build output
in named volumes between runs.

## Check the app

Run these commands in another terminal while the app is running.

```sh
docker compose exec app cargo fmt --all -- --check
docker compose exec app cargo clippy --locked --all-targets -- -D warnings
docker compose exec app cargo test --locked
docker compose exec app cargo loco routes
```

Stop the app with `docker compose down`. This preserves the build cache.
