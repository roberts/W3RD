# Frontend Rules

Product UI in this repository is server-rendered.

- Render pages with Laravel Rust Jinja templates under `resources/views/`.
- Use HTMX for dynamic, server-driven behavior. Return the updated HTML fragment from the handler.
- Use Alpine.js only for light client-side state: dropdowns, modals, toggles, and local UI.
- Use Broadcasting, Reverb, and a minimal Laravel Echo client for real-time updates. Prefer an HTMX refresh of the affected partial when an event arrives.
- Do not add React, Vue, Svelte, or Inertia.js for new product UI. Do not add files under `resources/js/pages/` or call `inertia::render(...)`.
- Core content and navigation must still be useful with JavaScript disabled.
- Public acquisition sites stay in their own Astro + HTMX + Alpine repositories. Document the contract when this application serves them.

Load `.agents/skills/server-rendered-frontend/SKILL.md` before editing views or client behavior. Use `inertia-frontend` only when a specification explicitly requires it.

Constitution 2.0.0 states the same rule. The welcome route still renders the scaffold Inertia page that predates that amendment. Replace that page with a Jinja template the next time it is changed. Do not add more Inertia pages.
