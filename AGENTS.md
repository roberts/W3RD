# Laravel for Rust Application

This is a full-stack Laravel for Rust application with a server-rendered Jinja + HTMX + Alpine frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware.
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/views/` — Jinja layout, pages, partials, and HTML error pages. The rules are in `docs/frontend.md`.
- `resources/css/app.css` — Tailwind CSS v4 entry and `@theme` tokens. Vite builds this file alone until a screen needs a script.
- `Containerfile`, `container/entrypoint.sh` — Production image. `container/entrypoint.sh` is the process start and is copied into the image. Podman is the local builder.
- `.github/scripts/rollout.sh` — Cloud Run rollout called by the deploy workflow. The operator guide is `docs/deployment.md`.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build`
- Production image and Cloud Run rollout: `docs/deployment.md`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Removal is a soft delete. `destroy` keeps the stored row and stops offering it. Do not erase application records.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Frontend Architecture

The product UI is the HTML the server returns. `docs/frontend.md` is the rule. Load `server-rendered-frontend` before editing a view, the stylesheet, or client behavior.

- A full page extends `layouts.app`. A partial update returns only the fragment HTMX swaps in.
- Server data changes through HTMX. Alpine.js is for a menu, a dialog, or a toggle.
- A broadcast refreshes the fragment that changed.
- Style with the Tailwind CSS v4 tokens in `resources/css/app.css`. Write every class name in full.
- Add a script entry only when a screen needs HTMX, Alpine.js, or Echo. React, Vue, Svelte, and Inertia.js are not part of this application.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `server-rendered-frontend` — How to build a screen: Jinja pages and fragments, HTMX, Alpine.js, and Tailwind CSS v4. The rules are in `docs/frontend.md`.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
