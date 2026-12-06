# Ferrum

English | [Português](README.pt-BR.md)

Ferrum is a full-stack monolith written in Rust with [Laravel for Rust](https://laravel.com/rust/docs) and React. I use it to learn Rust by building one application and keeping it alive while I study, so expect it to keep changing.

The name is Latin for iron, which is where rust comes from.

## Status

Early. Today the project is the Laravel for Rust starter app running in Docker, connected to PostgreSQL, with the migrations applied. The first module, a customer registry, is being built on top of it.

Laravel for Rust is in beta (0.1.x) and its API can still break between releases. This is a study project and I would not put it in production yet.

## Stack

| Layer | Technology | State |
| --- | --- | --- |
| Backend | Rust 1.99, Laravel for Rust 0.1 | running |
| Frontend | React 19, TypeScript, Inertia 3, Tailwind CSS 4, Vite+ | running |
| Relational database | PostgreSQL 16 | running |
| Queue | Laravel for Rust worker on the `database` driver | running |
| Cache | Redis | planned |
| Document database | MongoDB | planned |

## Architecture

The backend is layered. A handler calls a service, the service depends on a repository trait, and an implementation of that trait talks to the database. Handlers never touch the database, and a service never knows which database sits behind the trait.

Laravel for Rust recommends a flatter style. I picked the layers because I want to practice interfaces, repositories and services in Rust.

The target layout for the backend:

```
ferrum/src/
  http/handlers/    request in, response out
  services/         business rules
  repositories/     traits and their implementations
  models/           database models
  jobs/             queued jobs
  routes/           route definitions
```

On the frontend, the pages in `resources/js/pages/` are thin and are the only files that talk to Inertia. Components under `resources/js/features/<domain>/` receive everything through props, so they can be tested without mocking Inertia.

## Testing

The plan is to use as few mocks as possible:

- Unit tests in Rust with plain `#[test]`, for pure functions.
- Feature tests with `#[laravel::test]` that go through the real handler, service and repository against SQLite.
- Mutation tests with `cargo-mutants`.
- Unit and component tests on the frontend with Vitest and Testing Library.
- End-to-end tests with Playwright against the whole stack.

Only the two feature tests that ship with the starter exist today.

## Running it

You need Docker with Compose. Rust and Node run inside the container, so nothing else is installed on the host.

From the repository root:

```sh
cp .env.example .env                 # then set MONGO_PASSWORD
cp ferrum/.env.example ferrum/.env
docker compose build
docker compose run --rm app npm install
docker compose run --rm app laravel key:generate
docker compose run --rm app laravel migrate
docker compose up -d
```

Then open http://localhost:8000. The first run compiles every Rust dependency, which takes a minute or two.

The image creates a user with UID and GID 1000 so that files written to the bind mount stay editable on the host. If yours are different, pass them when building:

```sh
docker compose build --build-arg UID=$(id -u) --build-arg GID=$(id -g)
```

## Useful commands

```sh
docker compose logs -f app                     # server, queue worker and Vite
docker compose exec app laravel route:list     # any application command
docker compose exec app cargo test             # backend tests
docker compose exec app npm run types:check    # frontend type check
```

## Repository layout

```
Dockerfile     Rust 1.99, Node 24 and the Laravel CLI
compose.yml    the application, PostgreSQL, Redis and MongoDB
ferrum/        the application
```

## License

This repository has no open source license. It is public so the code can be read.

The application started from the Laravel for Rust starter, which Laravel publishes under the MIT license. That notice stays in `ferrum/LICENSE.md` and covers only the starter code.
