# Implementation Plan: Single-Database Multi-Tenancy

**Branch**: `001-single-db-tenancy` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-single-db-tenancy/spec.md`, plus the planning request to match [roberts/laravel-singledb-tenancy](https://github.com/roberts/laravel-singledb-tenancy) and to implement registered user levels with [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust).

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

W3RD keeps every organization in one Postgres database and one root Laravel Rust application. The `tenants` table follows the PHP package: `name`, unique `slug`, nullable unique `domain`, timestamps, and `suspended_at`. The request host resolves the tenant. On the primary host (tenant id 1), a session switcher selects which organization a member is working in.

Laravel for Rust 0.2 has no Eloquent-style global scope. Tenant-owned models go through an explicit query helper that filters `tenant_id`, returns no rows when tenants exist and no tenant is current, and pairs with route `scope_bindings` and policies that 404 foreign rows.

Registered levels are Spatie teams. `spatie-laravel-permission` 0.1.4 is registered as `service_provider::<User, TeamRole>()` with `PERMISSION_TEAMS=true`. Global roles `owner` and `member` are assigned per tenant on `model_has_roles`. That pivot is the membership. Invitations remain a W3RD table because neither package has them. The super-admin email may administer tenant rows on the primary host and does not inherit customer permissions in other organizations.

Research decisions, the table design, the HTTP and permission contracts, and the validation guide are in this directory.

## Technical Context

**Language/Version**: Rust 1.99, edition 2024 (`rust-version` in `Cargo.toml`). Application crate `laravel-rust` 0.2 with `database-postgres`.

**Primary Dependencies**: `laravel-rust` 0.2 (Jinja views, session auth, cache, queues, events). `spatie-laravel-permission` 0.1.4 (`spatie_permission`, `TeamRole`, teams schema). Frontend: Jinja templates, HTMX, Alpine.js, and Tailwind. Reference behavior: `roberts/laravel-singledb-tenancy` (PHP), adapted as described in [research.md](research.md).

**Storage**: One Postgres database. Existing `users` and `sessions` tables. New `tenants` and `invitations` tables. Spatie tables `permissions`, `roles`, `role_has_permissions`, `model_has_roles`, `model_has_permissions` created by `spatie_permission::migrate`.

**Testing**: `cargo test` with `#[laravel::test]` HTTP feature tests. Subsystem fakes for mail and queue where a scenario dispatches them. `npm run check` when Tailwind or a script entry changes. Product UI follows `FRONTEND_RULES.md`: Jinja pages, HTMX fragments, Alpine.js for local state.

**Target Platform**: Linux server. Web application plus queue worker.

**Project Type**: Root-anchored Laravel Rust web application with a server-rendered Jinja, HTMX, and Alpine UI.

**Performance Goals**: Switching organization shows the new organization's information within 2 seconds (spec SC-004). Domain resolution is cached for 3600 seconds under prefix `tenant_resolution:`. Ordinary list, search, and membership screens stay limited to the current tenant at 1,000 tenants (spec SC-007).

**Constraints**: One shared database. Application stays at the repository root. No wrapper crate around Spatie or around a future contract workspace. Cross-tenant reads return 404 and do not reveal existence. Secrets stay out of git. `FORCE_TENANT_DOMAIN` is ignored in production. Amend [spec.md](spec.md) before implementation so domain resolution, suspension, the primary tenant, and Spatie levels are in the approved spec.

**Scale/Scope**: At least 1,000 organizations in one database. A person may belong to many organizations and works in one at a time. Two registered levels, `owner` and `member`, plus a configured super-admin email for primary-host tenant administration.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Pre-research | Post-design |
| --- | --- | --- |
| I. Spec Before Implementation | Spec `001` exists and is still Draft. This command produces the plan, not code. Package parity expands spec assumptions that currently exclude domains, a platform operator, and extra roles. Implementation stays blocked until the owner accepts an amended spec. | Design artifacts cite the spec and record the expansion in [research.md](research.md). No application code was added. Gate passes for planning. |
| II. Owner Approval Gate | Plan does not merge or deploy. | Unchanged. Super-admin screens and `tenancy:*` commands do not deploy contracts. |
| III. Organization Privacy | The tenant is the organization. One Postgres store. | Host resolution picks the candidate tenant. Role assignment on that team is still required to read or change its rows. Foreign rows 404. Super admin administers the `tenants` table from host id 1 and does not receive customer abilities in other teams. |
| IV. Root-Anchored Application | Feature stays in the root crate. | Models, handlers, middleware, config, console commands, events, and Jinja templates use the paths in Project Structure. `AGENTS.md` resource handlers and model-plus-policy-plus-factory files are followed. |
| V. Contract Workspaces | This feature adds no chain code. | `foundry/` and `anchor/` are not created. |
| VI. Tests Prove Behavior | Feature tests are the proof. | [quickstart.md](quickstart.md) lists the scenarios and the commands a pull request must record. |
| VII. Small Surface | Spatie is an imported crate, not a wrapper we write. Tenancy helpers exist because the framework has no global scope. | `src/tenancy/` holds context, cache, and the query helper for this domain. Permission tables are the crate migration. No `memberships` table beside `model_has_roles`. |

Post-design result: pass. The spec amendment is tracked under Complexity Tracking. It is a prerequisite for `/speckit-tasks` and `/speckit-implement`, and it is not a reason to discard this design.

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
src/config/tenancy.rs              # cache, failure handling, super admin, force domain
src/tenancy/                       # context, domain cache, query helper, fallback
src/models/tenant.rs               # model, TenantPolicy, factory
src/models/invitation.rs           # model, InvitationPolicy, factory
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
src/console/                       # tenancy:info, cache commands, add-column, tenant-aware base
src/routes/tenants.rs              # compiled per-slug route registry
src/routes/web.rs
database/migrations/               # tenants, invitations, spatie migrate, team foreign keys
database/seeders/                  # primary tenant id 1, owner and member roles
resources/views/layouts/app.html
resources/views/tenants/
resources/views/invitations/
resources/views/memberships/
tests/                             # feature tests named in quickstart.md
```

**Structure Decision**: Single root Laravel Rust application. Tenant administration and the member switcher are Jinja templates. HTMX swaps the fragments those screens update. Niche acquisition sites stay in other repositories and are not part of this feature's routes. Per-tenant route files from the PHP package become a compiled registry because route tables are built with the binary.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| Plan covers domain resolution, suspension, primary tenant id 1, and a super-admin email, which `spec.md` Assumptions still place outside the feature | The owner directed this plan to match `laravel-singledb-tenancy` | Implementing only the original assumptions would drop host resolution, suspend/reactivate, and primary-tenant protection that the package tests require |
| Registered levels use Spatie team roles instead of a two-value enum on a `memberships` table | The owner directed the plan to import `laravel-permission-rust` for registered user levels | A local enum would duplicate `model_has_roles` and would not gain the crate's guard, cache, commands, or team rules |
| `src/tenancy/` query helper instead of a framework global scope | Laravel for Rust 0.2 does not provide Eloquent global scopes. The PHP `TenantScope` returns no rows when tenants exist and no context is set | Leaving each handler to remember `tenant_id` is how cross-tenant leaks happen |
