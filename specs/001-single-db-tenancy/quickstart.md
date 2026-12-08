# Quickstart: Single-Database Multi-Tenancy

Validation guide for the design in [plan.md](plan.md). Implementation details belong in `tasks.md`. Table shapes are in [data-model.md](data-model.md). Resolution and HTTP outcomes are in [contracts/](contracts/).

## Prerequisites

- Postgres available to the application, the same database for every tenant.
- `PERMISSION_TEAMS=true` and `PERMISSION_GUARD=web` in the environment before the permission migration runs.
- `spatie-laravel-permission` 0.1.4 on the application crate.
- A seeded primary tenant with id 1. Customer tenants are created through the product after that.
- `TENANCY_SUPER_ADMIN_EMAIL` set to a real user when the admin screens are under test.

## Setup

```bash
npm install
cargo run -- migrate
npm run dev
```

`npm run dev` starts the HTTP server, the queue worker, and Vite.

Operator checks after migrate:

```bash
cargo run -- tenancy:info
cargo run -- permission:show web
```

Expected: primary tenant id 1 is active, roles `owner` and `member` exist for guard `web` with a null team, and `owner` holds every organization permission except `tenant.manage`.

## Scenarios

Run these as `#[laravel::test]` feature tests. Each scenario should be runnable on its own.

1. **Create an organization.** Sign in as a new user. Submit a name and a unique slug. Expect the user to be working in that tenant, one `model_has_roles` row for global role `owner` and that `team_id`, and `users` still holding a single row. A second submit with the same slug fails validation. See [http.md](http.md).

2. **Isolation.** With two customer tenants and two owners, create a tenant-owned row in the first. From the second, list and open that row by id. The list omits it. The open returns 404 and does not confirm that the id exists. See [tenant-resolution.md](tenant-resolution.md).

3. **Invite and accept.** As owner, invite an email. The response omits whether an account exists. Accept as that person within seven days. Expect role `member`, `organization.view`, and no invite permission. Accepting again, or accepting after revoke or expiry, does not add a second assignment.

4. **Switch.** Give one user a role in two tenants. On the primary host, switch. The following page shows only the chosen tenant's rows, and the session keeps that choice. Opening the other tenant's row by id returns 404 until the next switch.

5. **Domain.** Create a tenant with `domain` set to a host. Request that host as a member and expect that tenant's context. Request it as a non-member and expect no customer rows. Request it while the tenant is suspended and expect 403.

6. **Last owner and close.** Demote or remove the only owner and expect refusal. Add a second owner, then remove the first, and expect the tenant to remain. Close a customer tenant and expect `suspended_at` set, assignments gone, invitations gone, the former member still able to sign in, and that tenant's rows unavailable. Closing tenant id 1 is refused.

7. **Primary admin.** As the super-admin email, on tenant id 1, list tenants including a suspended one and reactivate it. As anyone else, the same admin URL returns 404. The super admin does not gain `membership.invite` in a customer tenant where they hold no role.

8. **Smart fallback and jobs.** With zero tenant rows, a tenant-owned read is unscoped. After one tenant exists, a read with the context cleared returns no rows. Dispatch a job while a tenant is current and expect the worker to read `tenant_id` from the inherited context and to query only that tenant.

9. **Cache.** Resolve a host twice and expect the second resolution to use the cache entry. Change the domain and expect `tenancy:cache:clear` or the model update to make the old host miss.

## Commands that must pass before review

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
npm run types:check
npm run check
```

Run `npm run check` when Tailwind or a script entry changes. The tenant screens and switcher are Jinja templates. HTMX swaps the fragments those screens update. Alpine.js is only for local interface state. The rules are in `FRONTEND_RULES.md`.
