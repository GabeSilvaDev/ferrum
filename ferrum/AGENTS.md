# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/repositories/` — Repository traits and their implementations, one file per aggregate (the trait plus its Postgres or MongoDB implementation).
- `src/services/` — Application services: business rules that orchestrate repositories, cache, and queue.
- `src/jobs/` — Queued jobs.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components. Keep them thin: they only assemble the screen.
- `resources/js/features/<domain>/` — Components, types, and screen logic of one domain.
- `resources/js/components/ui/` — Generic UI pieces with no business rules.
- `resources/js/layouts/` — Shared page shells.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).
- `resources/js/**/*.test.tsx` — Frontend unit and component tests (Vitest + Testing Library), next to the file they test.
- `e2e/` — End-to-end tests (Playwright) that drive the whole stack through a real browser.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run frontend tests: `npx vp test` (Vitest, bundled with Vite Plus)
- Run E2E tests: Playwright, from the `e2e` service in `../compose.yml`
- Run mutation tests: `cargo mutants` (limit the target with `-f <file>`, run in parallel with `-j 2`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- This is a study project that practices a layered architecture on purpose: handler → service → repository trait → implementation. Handlers call services and never touch repositories or `laravel::db`. Services depend on repository traits injected through the container, never on a concrete implementation or a database driver. Keep this layering even where idiomatic Laravel for Rust would be more direct.
- Write expressive, idiomatic Rust inside each layer. Favor clear domain names and short cohesive functions. Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Write everything in English: file names, types, functions, tables, columns, routes, cache keys, commit messages, and UI text.
- Keep tests straightforward and focused on app behavior, with as few mocks as possible. Feature tests (`app.get`, `app.post`, etc.) run against SQLite and go through the real handler, service, and repository; the cache uses the `memory` store and the queue uses the `sync` connection. Fake only what has no in-process substitute: the MongoDB-backed `CustomerHistoryRepository`, swapped for an in-memory implementation with `app.swap`.
- Configure the test environment only in `src/testing.rs` (`with_envs`), the counterpart of Laravel PHP's `phpunit.xml`. Do not create a `.env.testing` file.
- Components under `resources/js/features/` take everything through props and never call Inertia directly; only pages in `resources/js/pages/` do. This keeps component tests free of Inertia mocks.
- Write unit tests with plain `#[test]` in a `#[cfg(test)]` module at the end of the file, for pure functions that need no framework and no database. Test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
