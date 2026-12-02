# Ferrum application

This folder holds the application itself: the Rust backend and the React frontend. The project overview, the stack and the setup steps are in the [repository README](../README.md) ([Português](../README.pt-BR.md)).

## What is where

```
src/                   Rust backend
  app.rs               application setup: migrations, auth, routing, middleware
  testing.rs           test environment
  routes/              route definitions
  http/handlers/       request handlers
  http/middleware/     middleware
  models/              database models and factories
  config/              configuration structs
  console/             console commands
database/              migrations, schema and seeders
resources/js/          React frontend, with the Inertia pages in pages/
resources/views/       HTML shell that Inertia renders into
tests/                 backend feature tests
```

## Environment

Copy `.env.example` to `.env`. The database host in it is `db`, the PostgreSQL service from `compose.yml` at the repository root.

## Commands

Everything runs inside the `app` container. From the repository root:

```sh
docker compose exec app laravel list                  # every application command
docker compose exec app laravel migrate               # run pending migrations
docker compose exec app cargo test                    # backend tests
docker compose exec app cargo clippy --all-targets    # Rust lint
docker compose exec app cargo fmt                     # Rust format
docker compose exec app npm run types:check           # frontend type check
docker compose exec app npm run check                 # frontend lint and format
```

The CI workflow in `.github/workflows/ci.yml` runs the same checks on every push.

## Conventions

The rules for this codebase are in [AGENTS.md](AGENTS.md): the backend layers, the naming, and how tests are written.
