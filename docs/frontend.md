# Frontend Rules

The page a browser receives is the product UI. Laravel Rust renders that HTML on the server. Scripts may enhance a page. They do not own the data, the navigation, or the words.

Constitution 2.0.0 requires this. The public landing page is `resources/views/welcome.html`. HTML errors render `resources/views/errors/4xx.html` and `resources/views/errors/5xx.html`.

## What renders a screen

- A full page extends `layouts.app` and is returned with `view("name", data)`.
- A region that HTMX replaces is its own template. The handler returns that fragment alone, without the layout.
- Shared markup lives in `resources/views/partials/` and is included with a dot name, such as `partials.header`.
- Feature templates sit with the resource they belong to, such as `resources/views/tenants/index.html`.

## Where behavior lives

| The change | Where it lives |
| --- | --- |
| Server data: create, update, soft-delete, search, filter | An HTMX request. The handler returns HTML. A soft delete keeps the stored record and stops offering it. |
| Local interface: a menu, a dialog, a toggle | Alpine.js on the element. |
| A live update from someone else | A broadcast, then HTMX reloads the fragment that changed. |
| Anything a person must be able to do with scripts off | The HTML itself: links, forms, and readable content. |

React, Vue, Svelte, and Inertia.js are not part of this application. Do not call `inertia::render`, and do not add a client-side router.

## Tailwind

Style with Tailwind CSS v4. Design tokens live in `@theme` in `resources/css/app.css`. The stylesheet scans `resources/views` only: `source(none)` plus `@source "../views"`.

Write every class name in full in the template. The scanner cannot see a name built by joining strings. When a color, type size, font, shadow, or background image is part of the design, add it to `@theme` and use the utility that token creates. Read `resources/css/app.css` for the current tokens before adding another one.

## JavaScript

Leave JavaScript out until a screen needs it. Vite currently builds `resources/css/app.css` alone. The first interactive screen may add one small entry for HTMX, Alpine.js, and, when a page is live, Laravel Echo. That entry stays small.

Same-origin HTMX requests send the session cookie, so CSRF travels with the form. Pass a server value into Alpine with the `js` filter: `{{ value|js }}`.

## Outside this repository

Most public acquisition sites are separate Astro, HTMX, and Alpine.js repositories. They call this application as untrusted clients. The cross-origin HTML fragment for those sites is specified in `specs/002-applications`. `w3rd.io`, `foid.farm`, and `tax.farm` are served from this repository. The farm landing page, the login page, the account, the admin, and the launch form are ordinary pages in this application, specified in `specs/003-admin`.

## Check the work

- `cargo test` asserts the words the HTML contains.
- `npm run check` and `npm run build` when CSS or a script entry changes.
- Open the page and use it. The same words must be on the page with JavaScript disabled.

Load `.agents/skills/server-rendered-frontend/SKILL.md` before editing views, CSS, or client behavior.
