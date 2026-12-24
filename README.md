# wedding-loco

## Quick start

- [ ] Start Docker with Linux containers.
- [ ] From the repo root, run `docker compose up -d --build`.
- [ ] Open [Wedding site](http://127.0.0.1:5150/) / [SQLite Web (read-only)](http://127.0.0.1:5151/).

## Useful commands

| Task | Command |
| --- | --- |
| Start app only | `docker compose up -d --build app` |
| Check services | `docker compose ps` |
| Follow logs | `docker compose logs -f app` |
| Stop everything | `docker compose down` |
| List routes | `docker compose exec app cargo loco routes` |
| Migration help | `docker compose exec app cargo loco generate migration --help` |
| Migration status | `docker compose exec app cargo loco db status` |
| Apply migrations | `docker compose exec app cargo loco db migrate` |

**Avoid `docker compose down -v` unless you want to delete the database and build caches.**

## Checks

```sh
docker compose exec app cargo fmt --all -- --check
docker compose exec app cargo clippy --locked --all-targets -- -D warnings
docker compose exec app cargo test --locked
```
