---
name: server-rendered-frontend
description: Builds server-rendered pages with Jinja templates, HTMX, Alpine.js, and Tailwind CSS v4 in a Laravel for Rust application. Use when creating or editing views under resources/views/, returning View or HTML fragments from handlers, styling with Tailwind, adding HTMX attributes, or implementing light client-side interactivity.
---

# Server-Rendered Frontend

Follow [FRONTEND_RULES.md](../../../FRONTEND_RULES.md). This skill is how to build a screen in this repository.

The HTML response is the interface. A full page extends the layout. A partial update returns only the fragment HTMX swaps in. Alpine.js is for local interface state. Tailwind CSS v4 supplies the styling from tokens in `resources/css/app.css`.

Consult the installed framework docs (via the `writing-laravel-rust-apps` skill and `docs-path` script) before using a view, template, or broadcasting API. Also read:

- Laravel Rust `views.md`, `templates.md`, `errors.md`, and `head.md`
- HTMX: https://htmx.org
- Alpine.js: https://alpinejs.dev
- Tailwind CSS v4 theme and source detection: https://tailwindcss.com/docs

## Files

| Path | Role |
| --- | --- |
| `resources/views/layouts/app.html` | Document shell. Loads the Tailwind entry with `{{ vite("resources/css/app.css") }}`. |
| `resources/views/welcome.html` | Public landing page. Handler: `view("welcome", ())` in `src/http/handlers/welcome.rs`. |
| `resources/views/partials/` | Markup included by pages. `partials/header.html` is `partials.header`. |
| `resources/views/errors/4xx.html` and `errors/5xx.html` | HTML error pages. Each extends the layout and includes `errors.page`. The framework passes `status` and `message`. |
| `resources/views/<resource>/` | Pages for that resource, matching the handler module. |
| `resources/css/app.css` | The only Vite input until a screen needs a script. `@import "tailwindcss" source(none)` and `@source "../views"`. |

A new page extends the layout:

```html
{% extends "layouts.app" %}

{% block title %}Organizations · W3RD.io{% endblock %}

{% block content %}
    {% include "partials.header" %}
{% endblock %}
```

Every path passed to `vite(...)` must be listed in `input` in `vite.config.ts`.

## Handlers

Return a full page with `view("resource.index", data! { ... })`. Return an HTMX fragment with `view("resource.partials.list", data! { ... })` and nothing else in that template. After a form that should leave the page, return a redirect. Return JSON only from the `api` route group.

Keep handlers thin. Multi-step domain work goes in `src/actions/`.

## Forms

A normal form posts to the server. On validation failure the framework redirects back. The template reads the first message with `error('field')` and restores what the person typed with `old('field', '')`. The field rules and those helpers are owned by the `validation-and-input` skill.

An HTMX form names its target and swap, and the success handler returns that fragment:

```html
<form hx-get="/posts/search"
      hx-trigger="input changed delay:300ms from:#q"
      hx-target="#results"
      hx-swap="innerHTML">
    <input id="q" name="q" type="search">
</form>
<div id="results">{% include "posts.partials.list" %}</div>
```

Same-origin HTMX sends the session cookie. Keep a real `method` and `action` on any form that must work with JavaScript off, and add `hx-*` on top of that.

## Alpine.js

Use Alpine for state that never needs a server round trip: a menu, a dialog, a toggle, or coordinating two HTMX elements. Embed a server value with `{{ value|js }}`. When the state is server data, use HTMX.

## Tailwind

Read `resources/css/app.css` before adding a color, font, size, animation, or background. Add a repeated design decision as an `@theme` token and use the utility it creates. Write the full class in the template. A name assembled in Jinja, such as `text-{{ color }}`, is invisible to the scanner.

`@keyframes` for an `--animate-*` token belong inside `@theme`.

## Live updates

When a specification adds live UI, broadcast the event and authorize the channel in `src/routes/channels.rs`. The client uses a minimal Laravel Echo setup and asks HTMX to reload the fragment that changed. Add that script entry when the screen needs it, and register it in `vite.config.ts` `input`.

## Verification

- The new files are Jinja templates and, if a screen needs it, one small script entry.
- `cargo test` asserts the words in the HTML, including an error view when the change affects errors.
- `cargo clippy --all-targets`.
- `npm run check` and `npm run build` when CSS or a script entry changes.
- Open the page and use the changed flow. With JavaScript disabled, the words and the primary action are still there.

## Outside this repository

Public acquisition sites are separate Astro, HTMX, and Alpine.js repositories. They call this application as untrusted clients. A cross-origin fragment surface needs its own specification.
