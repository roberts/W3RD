---
name: server-rendered-frontend
description: Builds server-rendered pages with Jinja templates, HTMX, and Alpine.js in a Laravel for Rust application. Use when creating or editing views under resources/views/, returning View or HTML fragments from handlers, adding HTMX attributes, or implementing light client-side interactivity without React/Vue/Svelte/Inertia.
---

# Server-Rendered Frontend (Jinja + HTMX + Alpine)

**This skill overrides the default `inertia-frontend` skill for this project.**

Do **not** use React, Vue, Svelte, Inertia.js, or generate files under `resources/js/pages/`. Prefer pure server-rendered HTML with progressive enhancement.

Consult the installed framework docs (via the `writing-laravel-rust-apps` skill and `docs-path` script) for views, templates, and broadcasting. Official references:

- Laravel Rust Views / Templates
- HTMX: https://htmx.org
- Alpine.js: https://alpinejs.dev

## Layout

- `resources/views/` — Jinja templates (`.html` files).
  - `layouts/` — Base layouts (e.g. `app.html`).
  - `partials/` or feature-specific partials — Fragments returned to HTMX.
  - Feature folders matching handlers (e.g. `posts/index.html`, `posts/partials/list.html`).
- `resources/css/` — Tailwind CSS entry points.
- Minimal JS entry (if needed) for HTMX + Alpine + Echo only. Keep payload small.
- Handlers in `src/http/handlers/` return `View` or HTML fragments.

## Backend-to-Frontend Conventions

- Return full pages with `view("resource.index", data! { ... })`.
- For HTMX partials, return only the fragment template: `view("resource.partials.list", data! { ... })`.
- Use the `js` filter when embedding server data into Alpine: `{{ value|js }}`.
- Prefer HTML responses. Return JSON only for intentional API endpoints.
- After successful form submissions that should redirect, return a redirect. For HTMX forms that stay on the same page, return the updated fragment (and set appropriate `HX-*` headers if needed for retargeting/reswapping).
- Validation errors: return the form partial with errors so HTMX can swap it in place.
- Keep handlers thin; extract complex logic into `src/actions/`.

## HTMX Patterns

- Use `hx-get`, `hx-post`, `hx-put`, `hx-delete` for server interactions.
- Prefer `hx-target` + `hx-swap` for partial updates (innerHTML, outerHTML, beforeend, etc.).
- Use `hx-trigger` for events (e.g. `input changed delay:300ms`, `submit`, `revealed`).
- Include `hx-include` or name attributes so forms send the right data.
- For CSRF, rely on Laravel Rust's session/CSRF handling; HTMX sends cookies automatically for same-origin requests.
- Progressive enhancement: core content and navigation should work without JavaScript.

Example search form:

```html
<form hx-get="/posts/search"
      hx-trigger="input changed delay:300ms from:#q"
      hx-target="#results"
      hx-swap="innerHTML">
  <input id="q" name="q" type="search" placeholder="Search…">
</form>
<div id="results">{% include "posts.partials.list" %}</div>
```

## Alpine.js Sprinkles

Use Alpine only for pure client-side state that does not require a server round-trip:

- Dropdowns, modals, toggles, local UI state
- Simple client-side validation feedback
- Coordinating multiple HTMX elements

Keep Alpine components small. Prefer HTMX for anything that changes server data.

## Real-time / Live Messaging

Use broadcasting + Reverb.

- Define broadcastable events with `#[event(broadcast(...))]`.
- Authorize channels in `src/routes/channels.rs`.
- On the client, use a minimal Laravel Echo + `pusher-js` setup.
- Prefer triggering an HTMX refresh of the relevant partial when an event arrives.
- Presence channels and client events (whispers) are allowed for online status and typing indicators.

## What to Avoid

- Creating or editing `.tsx`, `.jsx`, `.vue`, `.svelte` files.
- Calling `inertia::render(...)`.
- Client-side routing or virtual DOM rendering.
- Large JavaScript frameworks.
- Dumping entire model collections into the page when only a partial is needed.

## Verification

- Confirm no Inertia page components were added.
- Run `cargo test` and `cargo clippy`.
- If CSS/JS assets changed, ensure the Vite build works.
- Manually verify the page renders useful content with JavaScript disabled (progressive enhancement).

## Project-Specific Notes

Public acquisition sites (Astro + HTMX + Alpine) live in separate repositories and call into this application. Keep the contract between them documented. The product UI in this repository should follow the same server-rendered + HTMX philosophy unless a specification explicitly requires otherwise.
