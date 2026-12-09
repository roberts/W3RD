# Implementation Plan: Single-Database Multi-Tenancy

**Branch**: `001-single-db-tenancy` | **Date**: 2026-12-07 | **Amended**: 2026-12-09 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-single-db-tenancy/spec.md`, plus the planning request to match [roberts/laravel-singledb-tenancy](https://github.com/roberts/laravel-singledb-tenancy) and to implement registered user levels with [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust).

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

W3RD keeps every organization in one Postgres database and one root Laravel Rust application. [spec.md](spec.md), amended 2026-12-09, is the behavior this plan implements. The `tenants` table carries `name`, unique `slug`, nullable unique `domain`, timestamps, `suspended_at`, and `is_primary`. The request host selects an open organization. On the marked primary organization's host, a session switcher selects which organization a member is working in.

Laravel for Rust 0.2 has no Eloquent-style global scope. Each tenant-owned model exposes `query_for_current()` beside its policy and factory. That helper filters `tenant_id` and returns no rows when tenants exist and no tenant is current. The model policy returns 404 when a row's `tenant_id` is not the context tenant. Handlers receive rows already inside that boundary.

Registered levels are Spatie teams. `spatie-laravel-permission` 0.1.4 is registered as `service_provider::<User, TeamRole>()` from `src/app.rs`, with teams enabled through config. Global roles `owner` and `member` are assigned per tenant on `model_has_roles`. That pivot is the membership. Invitations remain a W3RD table because neither package has them. `Registrar::before` may allow only `tenant.manage` for `TENANCY_SUPER_ADMIN_EMAIL` when the request host is the primary organization.

Research decisions, the table design, the HTTP and permission contracts, and the validation guide are in this directory.

## Design decisions

These seven decisions are specified in [spec.md](spec.md). The rest of this directory matches them.

1. **The spec is the source.** Web addresses, making an organization unavailable, the marked primary organization, the owner and member levels, and the limited operator are in [spec.md](spec.md). [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), and [quickstart.md](quickstart.md) describe the same behavior. Implementation of this feature follows that spec.

2. **One route table.** Routes are declared in `src/routes/web.rs`. `resolve_tenant` writes `laravel::context`. A queued job dispatched from a request inherits that context, as described in the framework's `docs/context.md`. `scope_bindings` checks that a child route parameter belongs to the parent parameter in the URL, as described in the framework's `docs/models.md`. It is a relationship check on that URL. The tenancy boundary is `query_for_current()` and the model policy. A URL that names another organization the person also belongs to returns 404, because FR-003 allows access only while that organization is current. The response body does not include the other organization's name.

3. **Unknown and unavailable hosts leave the context empty.** While `tenants` has no rows, resolution leaves scoping off so the first organization can be created. After a row exists, a host that matches no open organization leaves `tenant_id` empty: reads return nothing, writes fail, and the response does not confirm a customer. The host of a suspended or closed customer organization uses that same path. Closed and unavailable organizations are omitted from the switcher (Story 4, FR-024). The primary organization is the row with `is_primary` set. Seeders, tests, and runtime checks use that column.

4. **Structure follows the framework.** `query_for_current()` lives on the tenant-owned model with its policy and factory. Host selection is `src/http/middleware/resolve_tenant.rs`. Create, invite, accept, switch, leave, and close are functions in `src/actions/tenancy.rs`. Each function runs in one `db::transaction`. The last-owner refusal lives in the action. A later tenant-owned table includes `tenant_id` in the migration that creates it. A command that runs once per organization calls a plain function inside a loop that sets `laravel::context` for each active tenant.

5. **Membership is one Spatie team row.** The row is on `model_has_roles`. Roles `owner` and `member` are global (`roles.team_id` is null). `sync_roles` leaves a person with one of those roles in an organization. `User` is `#[model(table = "users", morph = "user")]`. The permission provider is registered from `src/app.rs`. `PERMISSION_TEAMS` comes from config and is set before the permission migration runs. `Registrar::before` may allow only `tenant.manage` for `TENANCY_SUPER_ADMIN_EMAIL` on the primary host. It leaves organization and membership abilities to the team role. Resolution cache uses the application cache. Production sets `CACHE_STORE=database`. The `redis` feature is not enabled. Keys use the prefix `tenant_resolution:`, the TTL comes from config, and a change to slug, domain, suspension, or the primary mark forgets the affected keys.

6. **Invitations and screens.** `expires_at` is `laravel::now()` plus 7 days. Invitation mail is queued. The HTTP response is the same whether the email already has an account. The message names this organization and the inviter. Accepting assigns the role and sets `accepted_at` in the same transaction. Creating an organization inserts the tenant and the owner assignment in one transaction. Screens are Jinja under `resources/views/`. HTMX swaps the switcher, the invitation list, and the member list. The member list eager-loads the user, orders by a stable column, and includes only the current organization. UI rules are `docs/frontend.md`.

7. **Tests prove this application's behavior.** Tests are `#[laravel::test]` feature tests. Isolation uses two organizations and two owners, asserts not found on a cross-tenant URL, and asserts the body lacks the other organization's name. Expiry uses `app.travel` past seven days. Invitation delivery uses `mail::fake` and `queue::fake`. The last-owner refusal is tested on the action directly as well as through HTTP. The primary organization is created with the factory's `is_primary` flag. Tests leave Spatie's permission cache and the framework router to those projects. The scenarios are in [quickstart.md](quickstart.md).

## Technical Context

**Language/Version**: Rust 1.99, edition 2024 (`rust-version` in `Cargo.toml`). Application crate `laravel-rust` 0.2 with `database-postgres`.

**Primary Dependencies**: `laravel-rust` 0.2 (Jinja views, session auth, database cache, queues, events). `spatie-laravel-permission` 0.1.4 (`spatie_permission`, `TeamRole`, teams schema). Frontend: Jinja templates, HTMX, Alpine.js, and Tailwind. Reference behavior: `roberts/laravel-singledb-tenancy` (PHP), adapted as described in [research.md](research.md). The application crate enables `database-postgres` only.

**Storage**: One Postgres database. Existing `users` and `sessions` tables. New `tenants` and `invitations` tables. Spatie tables `permissions`, `roles`, `role_has_permissions`, `model_has_roles`, `model_has_permissions` created by `spatie_permission::migrate`.

**Testing**: `cargo test` with `#[laravel::test]` HTTP feature tests, plus a direct test of the last-owner action. `mail::fake`, `queue::fake`, and `app.travel` cover invitation delivery and the seven-day expiry. `npm run check` when Tailwind or a script entry changes. Product UI follows `docs/frontend.md`: Jinja pages, HTMX fragments, Alpine.js for local state.

**Target Platform**: Linux server. Web application plus queue worker.

**Project Type**: Root-anchored Laravel Rust web application with a server-rendered Jinja, HTMX, and Alpine UI.

**Performance Goals**: Switching organization shows the new organization's information within 2 seconds (spec SC-004). Domain resolution is cached under prefix `tenant_resolution:` for the TTL in config, 3600 seconds unless overridden. Ordinary list, search, and membership screens stay limited to the current tenant at 1,000 tenants (spec SC-007).

**Constraints**: One shared database. Application stays at the repository root. One route table. No wrapper crate around Spatie or around a future contract workspace. Cross-tenant reads return 404 and do not reveal existence. The primary organization is the `is_primary` row. An unknown or unavailable host leaves tenant context empty. Secrets stay out of git. `FORCE_TENANT_DOMAIN` is ignored in production. This plan implements the amended spec and adds no application code.

**Scale/Scope**: At least 1,000 organizations in one database. A person may belong to many organizations and works in one at a time. Two registered levels, `owner` and `member`, plus a configured super-admin email whose `tenant.manage` ability applies on the primary host.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Pre-research | Post-design |
| --- | --- | --- |
| I. Spec Before Implementation | Spec `001` exists and is still Draft. This command produces the plan, not code. | The 2026-12-09 amendment puts web addresses, unavailability, the marked primary organization, owner and member levels, and the limited operator in [spec.md](spec.md). Design artifacts cite that spec. No application code was added. Gate passes for planning. Tasks and implementation wait until they are requested. |
| II. Owner Approval Gate | Plan does not merge or deploy. | Unchanged. Super-admin screens and `tenancy:*` commands do not deploy contracts. |
| III. Organization Privacy | The tenant is the organization. One Postgres store. | An open customer host selects that organization. An unknown or unavailable host leaves context empty and does not select the primary organization. A role assignment on the current team is still required to read or change its rows. Foreign rows, including rows of another organization the person belongs to, return 404. The super admin may use `tenant.manage` on the primary host and does not receive customer abilities in other teams. |
| IV. Root-Anchored Application | Feature stays in the root crate. | Models, handlers, middleware, actions, config, console commands, events, and Jinja templates use the paths in Project Structure. `AGENTS.md` resource handlers and model-plus-policy-plus-factory files are followed. |
| V. Contract Workspaces | This feature adds no chain code. | `foundry/` and `anchor/` are not created. |
| VI. Tests Prove Behavior | Feature tests are the proof. | [quickstart.md](quickstart.md) lists the scenarios, the direct last-owner test, the fakes, and the commands a pull request must record. |
| VII. Small Surface | Spatie is an imported crate, not a wrapper we write. The framework has no global scope. | `query_for_current()` lives on the model that owns the rows. Permission tables are the crate migration. No `memberships` table beside `model_has_roles`. No directory whose job is remembering `tenant_id`. |

Post-design result: pass. The amended spec and this plan describe the same feature. `/speckit-tasks` and `/speckit-implement` wait until they are requested.

## Project Structure

### Documentation (this feature)

```text
specs/001-single-db-tenancy/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── tenant-resolution.md
│   ├── http.md
│   └── permission-levels.md
└── tasks.md              # /speckit-tasks, not created here
```

### Source Code (repository root)

```text
Cargo.toml                         # add spatie-laravel-permission = "0.1.4"
src/app.rs                         # permission provider, tenancy config, web middleware
src/config/tenancy.rs              # cache TTL and prefix, super admin, force domain
src/actions/tenancy.rs             # create, invite, accept, switch, leave, close
src/models/tenant.rs               # model, query_for_current, TenantPolicy, factory
src/models/invitation.rs           # model, query_for_current, InvitationPolicy, factory
src/models/user.rs                 # morph = "user"; no tenant_id
src/http/middleware/resolve_tenant.rs
src/http/middleware/authorize_primary_tenant.rs
src/http/handlers/tenants.rs
src/http/handlers/tenant_suspensions.rs
src/http/handlers/current_tenant.rs
src/http/handlers/memberships.rs
src/http/handlers/invitations.rs
src/http/handlers/invitation_acceptances.rs
src/events/tenancy.rs
src/console/                       # tenancy:info and resolution-cache commands
src/routes/web.rs                  # the only route table
database/migrations/               # tenants, invitations, spatie migrate, team foreign keys
database/seeders/                  # primary tenant via is_primary, owner and member roles
resources/views/layouts/app.html
resources/views/tenants/
resources/views/invitations/
resources/views/memberships/
tests/                             # feature tests named in quickstart.md
```

**Structure Decision**: Single root Laravel Rust application. Tenant administration and the member switcher are Jinja templates. HTMX swaps the switcher, the invitation list, and the member list. Niche acquisition sites stay in other repositories and are not part of this feature's routes. Every organization uses the same route table. The host changes `laravel::context` and does not change which routes exist.

## Complexity Tracking

No constitution violations remain. The rows from 2026-12-07 are closed:

| Earlier gap | Resolution |
| --- | --- |
| Plan covered behavior the spec's assumptions excluded | [spec.md](spec.md) was amended on 2026-12-09. This plan implements that spec. |
| A `memberships` table beside Spatie | Membership is `model_has_roles`. The crate supplies the team schema. |
| A `src/tenancy/` module and a compiled `src/routes/tenants.rs` registry | `query_for_current()` is on the model. Routes stay in `src/routes/web.rs`. |
| Primary tenant identified as id 1, unknown hosts selecting that row, suspended hosts returning 403 | The primary row has `is_primary` set. Unknown and unavailable hosts leave the context empty. |
