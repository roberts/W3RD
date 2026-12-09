# Quickstart: Single-Database Multi-Tenancy

Validation guide for the design in [plan.md](plan.md). Implementation details belong in `tasks.md`. Table shapes are in [data-model.md](data-model.md). Resolution and HTTP outcomes are in [contracts/](contracts/).

## Prerequisites

- Postgres available to the application, the same database for every tenant.
- `PERMISSION_TEAMS=true` and `PERMISSION_GUARD=web` in the environment before the permission migration runs.
- `spatie-laravel-permission` 0.1.4 on the application crate.
- A seeded primary tenant created with the factory flag `is_primary`. Customer tenants are created through the product after that. Tests and seeders recognize the primary row by that flag.
- `TENANCY_SUPER_ADMIN_EMAIL` set to a real user when the admin screens are under test.
- The application cache available for resolution. Production uses `CACHE_STORE=database`. Tests may use the memory store. The `redis` feature is not required.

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

Expected: the tenant with `is_primary` set is active, roles `owner` and `member` exist for guard `web` with a null team, and `owner` holds every organization permission except `tenant.manage`.

## Scenarios

Run these as `#[laravel::test]` feature tests. Each scenario should be runnable on its own.

1. **Create an organization.** Sign in as a new user. Submit a name and a unique slug. Expect the user to be working in that tenant, one `model_has_roles` row for global role `owner` and that `team_id`, and `users` still holding a single row. The tenant insert and the owner assignment commit in one transaction. A second submit with the same slug fails validation. See [http.md](contracts/http.md).

2. **Isolation.** With two customer tenants and two owners, create a tenant-owned row in the first. From the second, list and open that row by id, and also request a URL that names the first organization. The list omits the row. Each open is `assert_not_found`, and the body lacks the other organization's name. See [tenant-resolution.md](contracts/tenant-resolution.md).

3. **Invite and accept.** Use `mail::fake` and `queue::fake`. As owner, invite an email. The response is the same whether an account exists. The queued message names this organization and the inviter. Accept as that person within seven days and expect `accepted_at` and role `member` from the same transaction, plus `organization.view` and no invite permission. Accepting again, or accepting after revoke, does not add a second assignment. `app.travel` past seven days and expect acceptance to fail.

4. **Switch.** Give one user a role in two tenants. On the primary host, switch with the HTMX swap. The following page shows only the chosen tenant's rows, and the session keeps that choice. Opening the other tenant's row by id returns 404 until the next switch. A closed tenant is absent from the switcher.

5. **Domain.** Create a tenant with `domain` set to a host and `is_primary` false. Request that host as a member and expect that tenant's context. Request it as a non-member and expect no customer rows. Request it while the tenant is suspended, and request an unknown host, and expect the same empty context: no customer rows, the primary organization left unselected, and a body that does not confirm a customer.

6. **Last owner and close.** Call the leave, remove, and demote action directly and expect refusal while one owner remains. Repeat the refusal through HTTP. Add a second owner, then remove the first, and expect the tenant to remain. Close a customer tenant and expect `suspended_at` set, assignments gone, invitations gone, the former member still able to sign in, and that tenant's rows unavailable. Closing the `is_primary` tenant is refused.

7. **Primary admin.** As the super-admin email, on the marked primary host, list tenants including a suspended one and reactivate it. As anyone else, the same admin URL returns 404. `tenant.manage` stays available for organization records while the request host is that primary host. After the operator is working in a customer tenant where they hold no role, `membership.invite` and the other organization abilities stay denied.

8. **Empty table and jobs.** With zero tenant rows, a tenant-owned read is unscoped. After one tenant exists, a read with the context cleared returns no rows. Dispatch a job while a tenant is current and expect the worker to read `tenant_id` from the inherited context and to query only that tenant.

9. **Cache.** Resolve a host twice and expect the second resolution to use the application cache entry under `tenant_resolution:`. Change the domain, slug, or suspension and expect the model update to forget the old key. `tenancy:cache:clear` forgets the remaining resolution keys.

## Commands that must pass before review

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
npm run types:check
npm run check
```

Run `npm run check` when Tailwind or a script entry changes. The tenant screens and switcher are Jinja templates. HTMX swaps the fragments those screens update. Alpine.js is only for local interface state. The rules are in `docs/frontend.md`.
