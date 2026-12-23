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

Most public acquisition sites are separate Astro, HTMX, and Alpine.js repositories. They call this application as untrusted clients. The anonymous cross-origin HTML fragment for those sites is specified in `specs/002-applications`. A signed-in fragment on an external site is a later specification. OAuth cannot finish inside an HTMX swap, and those sites cannot read this application's session cookie. `w3rd.io`, `foid.farm`, and `fee.farm` are served from this repository. Application code does not hardcode the farm hostnames. The farm landing page, the login page, the account, the admin, and the launch form are ordinary pages in this application, specified in `specs/003-admin`. `/` stays the homepage for a guest and for a signed-in person. The redirect to `/admin` or `/account` runs only when X sign-in finishes. A session on `w3rd.io` is for a director, member, or intern of W3RD frens, for an invitation to that team, or for the superadmin. While the working team is W3RD frens, `/admin` on that host leads with KPIs. A director of W3RD frens, and the superadmin, see unfinished work from every open team. Opening one of those items makes that director a director of that team. A member who is not a director sees W3RD frens only. Those items sort by tenant priority, highest first, then oldest. A join on `w3rd.io` for a team with no farm host ends the session on that team's landing page when the person is not on W3RD frens. A person who only belongs to a farm signs in on that farm. The stored username is the X handle. When that handle is already taken, the signing-in user takes it and the other user stores a temporary username until they sign in again. The stored team role is director. The directors of a team are its Bored of Directors.

## Check the work

- `cargo test` asserts the words the HTML contains.
- `npm run check` and `npm run build` when CSS or a script entry changes.
- Open the page and use it. The same words must be on the page with JavaScript disabled.

Load `.agents/skills/server-rendered-frontend/SKILL.md` before editing views, CSS, or client behavior.
