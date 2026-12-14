# Implementation Plan: Single-Database Multi-Tenancy

**Branch**: `001-single-db-tenancy` | **Date**: 2026-12-07 | **Amended**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-single-db-tenancy/spec.md`, plus the planning request to match [roberts/laravel-singledb-tenancy](https://github.com/roberts/laravel-singledb-tenancy) and to implement registered user levels with [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust).

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

W3RD keeps every clan in one Postgres database and one root Laravel Rust application. [spec.md](spec.md), amended 2026-12-10, is the behavior this plan implements. The product noun is clan. A clan is the gamification-based project-management team and may have many clients. A person may hold clan roles and client roles in many clans, and works in one clan at a time. Joining another clan or another client adds that assignment and leaves the working clan unchanged. Scores, ranks, boards, and gigs are later work and are outside this plan. The `tenants` table carries `name`, unique `slug`, nullable unique `domain`, timestamps, `suspended_at`, and `is_primary`. Clients live in `clients`, each with `tenant_id`. Spatie `team_id` points at `teams.id`, not at `tenants.id`: one clan team per clan (`client_id` null) and one client team per client. The request host selects an open clan. On the marked primary clan's host, a session switcher selects which clan a person is working in. A second choice selects the focused client when the person does not have a clan-wide role.

Laravel for Rust 0.2 has no Eloquent-style global scope. Each tenant-owned model exposes `query_for_current()` beside its policy and factory. That helper filters `tenant_id` and returns no rows when tenants exist and no tenant is current. The model policy returns 404 when a row's `tenant_id` is not the context tenant. Handlers receive rows already inside that boundary.

Registered levels are Spatie teams. `spatie-laravel-permission` 0.1.4 is registered as `service_provider::<User, TeamRole>()` from `src/app.rs`, with teams enabled through config. Global roles `owner`, `member`, and `intern` are assigned on the clan's team. Global roles `client-owner` and `client-member` are assigned on a client's team. `teams.team_type` is the `TeamType` enum (`ordinary`, `founded`). `tenants.tenant_type` is the `TenantType` enum (`member`, `founding`). `invitations.role_name` is the `InvitationRole` enum (`member`, `intern`). Each derives `Enum` and is stored as text, as [data-model.md](data-model.md) defines. The usual approval adds `member`. A founding tenant creates a `founded` team and assigns `owner` to the applicant. Both assignments are rows in `model_has_roles`. That pivot is the only membership store. The package has no parent team, so a policy checks the clan team first and treats `owner` and `member` as covering every client in that clan, then checks the client team. Invitations remain a W3RD table because neither package has them. `Registrar::before` may allow only `tenant.manage` for `TENANCY_SUPER_ADMIN_EMAIL` when the request host is the primary clan.

Research decisions, the table design, the HTTP and permission contracts, and the validation guide are in this directory.

## Design decisions

These seven decisions are specified in [spec.md](spec.md). The rest of this directory matches them.

1. **The spec is the source.** Web addresses, making a clan unavailable, the marked primary clan, the owner and member levels, and the limited operator are in [spec.md](spec.md). [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), and [quickstart.md](quickstart.md) describe the same behavior. Implementation of this feature follows that spec.

2. **One route table.** Routes are declared in `src/routes/web.rs`. `resolve_tenant` writes `laravel::context`. A queued job dispatched from a request inherits that context, as described in the framework's `docs/context.md`. `scope_bindings` checks that a child route parameter belongs to the parent parameter in the URL, as described in the framework's `docs/models.md`. It is a relationship check on that URL. The tenancy boundary is `query_for_current()` and the model policy. A URL that names another clan the person also belongs to returns 404, because FR-003 allows access only while that clan is current. The response body does not include the other clan's name.

3. **Unknown and unavailable hosts leave the context empty.** While `tenants` has no rows, resolution leaves scoping off so the first clan can be created. After a row exists, a host that matches no open clan leaves `tenant_id` empty: reads return nothing, writes fail, and the response does not confirm a customer. The host of a suspended or closed customer clan uses that same path. Closed and unavailable clans are omitted from the switcher (Story 4, FR-024). The primary clan is the row with `is_primary` set. Seeders, tests, and runtime checks use that column.

4. **Structure follows the framework.** `query_for_current()` lives on the tenant-owned model with its policy and factory. Host selection is `src/http/middleware/resolve_tenant.rs`. Create, invite, accept, switch, leave, and close are functions in `src/actions/tenancy.rs`. Each function runs in one `db::transaction`. The last-owner refusal lives in the action. A later tenant-owned table includes `tenant_id` in the migration that creates it. A command that runs once per clan calls a plain function inside a loop that sets `laravel::context` for each active tenant.

5. **Membership is one Spatie assignment per team.** The row is on `model_has_roles`, and `team_id` references `teams.id`. A clan has one team row with `client_id` null. A client has one team row with `client_id` set. Roles `owner`, `member`, `intern`, `client-owner`, and `client-member` are global (`roles.team_id` is null). Policy treats `owner` and `member` as covering every client. `intern` does not. `sync_roles` leaves a person with one role on a given team. A person may hold the clan role and a role on many client teams. `User` is `#[model(table = "users", morph = "user")]`. The permission provider is registered from `src/app.rs`. `PERMISSION_TEAMS` comes from config and is set before the permission migration runs. `Registrar::before` may allow only `tenant.manage` for `TENANCY_SUPER_ADMIN_EMAIL` on the primary host. It leaves clan, client, and membership abilities to the team role. Clan-wide access is a policy check on the clan team, not a second grant copied onto every client team. `application.approve` may also be granted directly on the clan team or a client team through `model_has_permissions`. Resolution cache uses the application cache. Production sets `CACHE_STORE=database`. The `redis` feature is not enabled. Keys use the prefix `tenant_resolution:`, the TTL comes from config, and a change to slug, domain, suspension, or the primary mark forgets the affected keys.

6. **Invitations and screens.** `expires_at` is `laravel::now()` plus 7 days. Invitation mail is queued. The HTTP response is the same whether the email already has an account. The message names this clan and the inviter. Accepting assigns the role and sets `accepted_at` in the same transaction. Creating a clan inserts the tenant and the owner assignment in one transaction. Screens are Jinja under `resources/views/`. HTMX swaps the switcher, the invitation list, and the member list. The member list eager-loads the user, orders by a stable column, and includes only the current clan. UI rules are `docs/frontend.md`.

7. **Tests prove this application's behavior.** Tests are `#[laravel::test]` feature tests. Isolation uses two clans and two owners, asserts not found on a cross-tenant URL, and asserts the body lacks the other clan's name. Expiry uses `app.travel` past seven days. Invitation delivery uses `mail::fake` and `queue::fake`. The last-owner refusal is tested on the action directly as well as through HTTP. The primary clan is created with the factory's `is_primary` flag. Tests leave Spatie's permission cache and the framework router to those projects. The scenarios are in [quickstart.md](quickstart.md).

8. **Closed values are Rust enums.** Constitution IX. `TeamType`, `TenantType`, `InvitationRole`, and `TeamRoleName` are the fixed sets in this feature. Each derives `Enum` and is stored as text under its Serde name. `TenantType` lives in `src/support/tenancy.rs` because spec 002 stores the same enum on `applications.tenant_type_at_approval`. The other three live in the model file that owns the column. `TeamRoleName` is the name this application writes into Spatie's `roles.name`. The migration uses `table.string` and does not add a Postgres enum type. Application `status` is `ApplicationStatus` in spec 002: `started`, `submitted`, `approved`, `declined`, `joined`. [data-model.md](data-model.md) is the column list. Where an earlier sentence in this plan names `clan_type` or `client_type`, the column to build is the one in that data model.

## Technical Context

**Language/Version**: Rust 1.99, edition 2024 (`rust-version` in `Cargo.toml`). Application crate `laravel-rust` 0.2 with `database-postgres`.

**Primary Dependencies**: `laravel-rust` 0.2 (Jinja views, session auth, database cache, queues, events). `spatie-laravel-permission` 0.1.4 (`spatie_permission`, `TeamRole`, teams schema). Frontend: Jinja templates, HTMX, Alpine.js, and Tailwind. Reference behavior: `roberts/laravel-singledb-tenancy` (PHP), adapted as described in [research.md](research.md). The application crate enables `database-postgres` only.

**Storage**: One Postgres database. Existing `users` and `sessions` tables. New `tenants`, `clients`, `teams`, and `invitations` tables. Spatie tables `permissions`, `roles`, `role_has_permissions`, `model_has_roles`, `model_has_permissions` created by `spatie_permission::migrate`. `teams.id` is the Spatie team id for both clan roles and client roles.

**Testing**: `cargo test` with `#[laravel::test]` HTTP feature tests, plus a direct test of the last-owner action. `mail::fake`, `queue::fake`, and `app.travel` cover invitation delivery and the seven-day expiry. `npm run check` when Tailwind or a script entry changes. Product UI follows `docs/frontend.md`: Jinja pages, HTMX fragments, Alpine.js for local state.

**Target Platform**: Linux server. Web application plus queue worker.

**Project Type**: Root-anchored Laravel Rust web application with a server-rendered Jinja, HTMX, and Alpine UI.

**Performance Goals**: Switching clan shows the new clan's information within 2 seconds (spec SC-004). Domain resolution is cached under prefix `tenant_resolution:` for the TTL in config, 3600 seconds unless overridden. Ordinary list, search, and membership screens stay limited to the current tenant at 1,000 tenants (spec SC-007).

**Constraints**: One shared database. Application stays at the repository root. One route table. No wrapper crate around Spatie or around a future contract workspace. Cross-tenant reads return 404 and do not reveal existence. The primary clan is the `is_primary` row. An unknown or unavailable host leaves tenant context empty. Secrets stay out of git. `FORCE_TENANT_DOMAIN` is ignored in production. This plan implements the amended spec and adds no application code.

**Scale/Scope**: At least 1,000 clans in one database, each with many clients. A person may belong to many clans and works in one at a time. Five global roles, `owner`, `member`, `intern`, `client-owner`, and `client-member`, plus a configured super-admin email whose `tenant.manage` ability applies on the primary host.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Pre-research | Post-design |
| --- | --- | --- |
| I. Spec Before Implementation | Spec `001` exists and is still Draft. This command produces the plan, not code. | The 2026-12-09 amendment puts web addresses, unavailability, the marked primary clan, owner and member levels, and the limited operator in [spec.md](spec.md). Design artifacts cite that spec. No application code was added. Gate passes for planning. Tasks and implementation wait until they are requested. |
| II. Owner Approval Gate | Plan does not merge or deploy. | Unchanged. Super-admin screens and `tenancy:*` commands do not deploy contracts. |
| III. Clan Privacy | The tenant is the clan. One Postgres store. Charter version 2.3.0. A clan may have many clients. Owner and member cover every client. Intern does not. | An open customer host selects that clan. An unknown or unavailable host leaves context empty and does not select the primary clan. `owner` and `member` on the clan team cover every client in that clan. `intern` can view the clan, comment, and read their own application. A client role covers that client team only. Another clan's rows, and another client's rows for an intern or a person without access, return 404 without the other name. The super admin may use `tenant.manage` on the primary host and does not receive customer abilities in other teams. |
| IV. Root-Anchored Application | Feature stays in the root crate. | Models, handlers, middleware, actions, config, console commands, events, and Jinja templates use the paths in Project Structure. `AGENTS.md` resource handlers and model-plus-policy-plus-factory files are followed. |
| V. Contract Workspaces | This feature adds no chain code. | `foundry/` and `anchor/` are not created. |
| VI. Tests Prove Behavior | Feature tests are the proof. | [quickstart.md](quickstart.md) lists the scenarios, the direct last-owner test, the fakes, and the commands a pull request must record. |
| VII. Small Surface | Spatie is an imported crate, not a wrapper we write. The framework has no global scope. | `query_for_current()` lives on the model that owns the rows. Permission tables are the crate migration. No `memberships` table beside `model_has_roles`. No directory whose job is remembering `tenant_id`. |
| IX. Closed Values | Charter 2.1.0. A fixed set of stored names is one Rust enum. | `TeamType`, `TenantType`, `InvitationRole`, and `TeamRoleName` derive `Enum` and are stored as text. Spec 002's `ApplicationStatus` is the same rule. No Postgres enum type. |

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

**Structure Decision**: Single root Laravel Rust application. Tenant administration and the member switcher are Jinja templates. HTMX swaps the switcher, the invitation list, and the member list. Niche acquisition sites stay in other repositories and are not part of this feature's routes. Every clan uses the same route table. The host changes `laravel::context` and does not change which routes exist.

## Complexity Tracking

No constitution violations remain. The rows from 2026-12-07 are closed:

| Earlier gap | Resolution |
| --- | --- |
| Plan covered behavior the spec's assumptions excluded | [spec.md](spec.md) was amended on 2026-12-09. This plan implements that spec. |
| A `memberships` table beside Spatie | Membership is `model_has_roles`. The crate supplies the team schema. |
| A `src/tenancy/` module and a compiled `src/routes/tenants.rs` registry | `query_for_current()` is on the model. Routes stay in `src/routes/web.rs`. |
| Primary tenant identified as id 1, unknown hosts selecting that row, suspended hosts returning 403 | The primary row has `is_primary` set. Unknown and unavailable hosts leave the context empty. |
