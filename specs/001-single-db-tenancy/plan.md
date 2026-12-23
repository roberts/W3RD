# Implementation Plan: Single-Database Multi-Tenancy

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


**Branch**: `001-single-db-tenancy` | **Date**: 2026-12-07 | **Amended**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/001-single-db-tenancy/spec.md`.

## Summary

W3RD keeps every team in one Postgres database and one root Laravel Rust application. [spec.md](spec.md) is the behavior this plan implements. The product noun is team. A team is the privacy boundary and the gamification-based project-management group. A tenant is a record inside exactly one team. A screen may label a tenant as a brand. Brand is not a second record.

Spatie's team is this product team. `model_has_roles.team_id` references `teams.id`. There is one `teams` row per team, no second membership table, and no Spatie team per tenant. `PermissionConfig.teams` is set in `src/app.rs` before the permission migration runs. A fresh database does not call `permission:setup-teams`.

A new team starts with no tenants. That includes the primary team at setup, a team a person creates, and a founded team. An owner of the primary team approves each tenant from CRM admin. That approval adds the tenant and does not give the admin a role on the receiving team. The usual tenant type later adds a member on that tenant's team. The founding type creates one founded team with no tenants, records the source tenant and the founder, and adds no role on the source team.

The signed-in CRM is the host in `CRM_HOST`. The working team is the session value `current_team_id` when the person holds a live role on that open team. A person with one open team is placed there. A host that is not the CRM selects no team, including the primary team. `teams.address` is a CRM field and does not choose the working team. Each tenant has at most one bare domain. Public forms follow that domain and are specified in spec 002.

Roles are the global Spatie roles `owner`, `member`, and `intern` on guard `web`. One person holds one live role on a team. Ended memberships stay stored: this application sets `model_has_roles.deleted_at` and does not hard-delete the pivot. The crate's role checks ignore `deleted_at`, so authorization reads the live row itself.

`spatie-laravel-permission` 0.1.5 is registered as `service_provider::<User, TeamRole>()`. The published 0.1.4 `migrate` takes `AnyTransaction`, which Laravel for Rust 0.3 removed, so the lockfile uses 0.1.5. `Registrar::before` returns `None`. That callback receives only the subject and cannot grant `team.manage` by itself. `Some(true)` would allow every permission. `authorize_operator` allows the configured operator email on the CRM host and returns 404 for everyone else.

## Design decisions

These decisions follow [spec.md](spec.md) and [data-model.md](data-model.md).

1. **The spec is the source.** Team, tenant, the role grid, the CRM address, the bare domain, close, and unavailable are defined in [spec.md](spec.md). This plan, [research.md](research.md), [contracts/](contracts/), and [quickstart.md](quickstart.md) describe that same behavior.

2. **One route table.** Routes are declared in `src/routes/web.rs`. `resolve_team` writes `team_id`, `team_scope`, and `on_crm` into `laravel::context`. A queued job dispatched from a request inherits that context. `scope_bindings` checks that a child route parameter belongs to the parent parameter in the URL. The tenancy boundary is `query_for_current()` and the model policy. A request for another team's information returns 404. When the caller does not belong to that team, the body omits its name. A signed-in CRM refusal still lists the teams the caller belongs to in the switcher.

3. **The CRM host selects the working team.** While `teams` has no rows, `team_scope` is `off` so setup can create the primary team. After a team exists, a non-CRM host leaves `team_id` empty and sets `team_scope` to `enforce`. Reads return nothing and writes store nothing. The response does not confirm that a team exists. Closed and unavailable teams are absent from the switcher. The primary team is the row with `is_primary` set.

4. **Structure follows the framework.** `query_for_current()` lives on the team-owned model with its policy and factory. Working-team selection is `src/http/middleware/resolve_team.rs`. Create, invite, accept, switch, leave, close, approve, pause, and the join finishers are functions in `src/actions/tenancy.rs`. The last-owner refusal lives in the action. A later team-owned table includes `team_id` in the migration that creates it. A row kept for one tenant also includes `tenant_id`.

5. **Membership is one Spatie assignment per team.** The row is on `model_has_roles`, and `team_id` references `teams.id`. Roles `owner`, `member`, and `intern` are global (`roles.team_id` is null). Permissions belong to the role and are the same on every team. This feature writes no `model_has_permissions` rows. `User` is `#[model(table = "users", morph = "user")]`. The permission provider is registered from `src/app.rs`. `assign_role` ends other live rows by setting `deleted_at` and then clears or inserts the target role. The crate's `remove_role` hard-deletes pivot rows, so this application does not call it for a membership that must stay stored.

6. **Invitations and screens.** `expires_at` is `laravel::now()` plus 7 days. The offered role is `member` or `intern`. Invitation mail is queued. The HTTP response is the same whether the email already has an account. Accepting assigns that role and sets `accepted_at` in the same transaction. An existing owner or member stays in place. Creating a team inserts the team and the owner assignment in one transaction and inserts no tenant. Screens are Jinja under `resources/views/`. HTMX swaps the invitation list and the roster. The switcher is a form that works without JavaScript and uses `hx-boost`. UI rules are `docs/frontend.md`.

7. **Tests prove this application's behavior.** Tests are `#[laravel::test]` feature tests. The scenarios and the files that cover them are in [quickstart.md](quickstart.md). Tests call `ensure_catalog` or `ensure_setup` themselves. The default seeder is not part of `refresh_database`.

8. **Closed values are Rust enums.** Constitution IX. `TeamType`, `TenantType`, `InvitationRole`, and `TeamRoleName` derive `Enum` and are stored as text under their Serde names. `TenantType` lives in `src/support/tenancy.rs` because spec 002 stores the same enum on an application at approval. The other three live in the model file that owns the column. The migration uses `string` and does not add a Postgres enum type. Spec 002's application status is outside this feature.

## Technical Context

**Language/Version**: Rust 1.99, edition 2024. Application crate `laravel-rust` 0.3 with `database-postgres`.

**Primary Dependencies**: `laravel-rust` 0.3. `spatie-laravel-permission` 0.1.5 (`spatie_permission`, `TeamRole`, teams schema). The application moved from laravel-rust 0.2.0 to 0.3.0 so the permission crate and the application share one database transaction type. Frontend: Jinja templates, HTMX, and Tailwind. Alpine.js stays available for local interface state and is not required by these screens. Reference behavior from `roberts/laravel-singledb-tenancy` is adapted in [research.md](research.md). The application crate enables `database-postgres` only.

**Storage**: One Postgres database. Existing `users` and `sessions` tables, plus X identity columns on `users`. New `teams`, `tenants`, `invitations`, and `team_records` tables. Spatie tables created by `spatie_permission::migrate`. `teams.id` is the only Spatie team id.

**Testing**: `cargo test` with `#[laravel::test]` HTTP feature tests. `mail::fake`, `queue::fake`, `social::fake`, and `app.travel` cover invitation delivery, the working-record job, X sign-in, and the seven-day expiry. `npm run check` covers the Jinja screens and layout. Product UI follows `docs/frontend.md`.

**Target Platform**: Linux server. Web application plus queue worker. Production sessions, cache, and queue use Postgres. `FILESYSTEM_DISK` stays local.

**Project Type**: Root-anchored Laravel Rust web application with server-rendered Jinja and HTMX.

**Performance Goals**: Switching teams replaces the screen that showed the previous team (spec SC-004). Ordinary list, search, and membership screens stay limited to the working team at 1,000 teams (spec SC-007).

**Constraints**: One shared database. Application stays at the repository root. One route table. No wrapper crate around Spatie. Cross-team reads return 404. The primary team is the `is_primary` row and cannot be closed or paused. A non-CRM host leaves team context empty. Secrets stay out of git. This feature does not add public form routes. Those belong to spec 002. CSRF mismatches in Laravel for Rust 0.3 are HTTP 403. The deployment idle timeout of 75 seconds is an operations note, not application code.

**Scale/Scope**: At least 1,000 teams in one database, each with many tenants. A person may belong to many teams and works in one at a time. Three global roles, plus `team.manage` for the operator on the CRM host.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Post-design |
| --- | --- |
| I. Spec Before Implementation | Spec `001` is still Draft. The owner ordered implementation of this task list. The status field stays Draft. |
| II. Owner Approval Gate | This plan does not merge or deploy. |
| III. Team Privacy | The team is the privacy boundary. One Postgres store. Any role on the working team can view every tenant of that team. Another team's rows return 404. A non-CRM host selects no team. |
| IV. Root-Anchored Application | Models, handlers, middleware, actions, config, jobs, and Jinja templates use the paths below. |
| V. Contract Workspaces | This feature adds no chain code. |
| VI. Tests Prove Behavior | [quickstart.md](quickstart.md) lists the scenarios and the commands a pull request records. |
| VII. Small Surface | Spatie is an imported crate. `query_for_current()` lives on the model. There is no `memberships` table beside `model_has_roles` and no second team row per tenant. |
| VIII. Historical Data | Close, ended memberships, and ended invitations set `deleted_at` and keep the row. There is no separate delete action. |
| IX. Closed Values | `TeamType`, `TenantType`, `InvitationRole`, and `TeamRoleName` derive `Enum` and are stored as text. No Postgres enum type. |

Post-design result: pass for the behavior in [spec.md](spec.md). The spec status remains Draft.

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
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
Cargo.toml                                      # laravel-rust 0.3, spatie-laravel-permission 0.1.5
src/app.rs                                      # teams enabled, Registrar::before returns None
src/config/tenancy.rs                           # CRM_HOST, OPERATOR_EMAIL, OPERATOR_PROVIDER_ID, PERMISSION_GUARD
src/actions/tenancy.rs                          # catalog, setup, team, tenant, invitation, membership, joins
src/support/tenancy.rs                          # TenantType, permission names, current_team_id, bare_domain
src/models/team.rs                              # Team, TeamType, TeamRoleName, policy, factory
src/models/tenant.rs
src/models/invitation.rs                        # InvitationRole
src/models/team_record.rs
src/models/user.rs                              # morph = "user", provider, provider_id
src/http/middleware/resolve_team.rs
src/http/middleware/authorize_operator.rs
src/http/handlers/teams.rs
src/http/handlers/current_team.rs
src/http/handlers/tenants.rs
src/http/handlers/tenant_approvals.rs
src/http/handlers/team_records.rs
src/http/handlers/team_suspensions.rs
src/http/handlers/memberships.rs
src/http/handlers/membership_departures.rs
src/http/handlers/invitations.rs
src/http/handlers/invitation_acceptances.rs
src/http/handlers/login.rs
src/http/handlers/social.rs
src/jobs/store_working_note.rs
src/social/                                     # X driver
src/routes/web.rs
database/migrations/                            # teams, users identity, permissions, invitations, tenants, records
database/seeders/                               # ensure_setup, then a local test user
resources/views/layouts/app.html
resources/views/teams/
resources/views/tenants/
resources/views/invitations/
resources/views/memberships/
resources/views/team_records/
resources/views/auth/login.html
resources/views/mail/team-invitation.html
tests/
```

**Structure Decision**: Single root Laravel Rust application. Team administration, the switcher, invitations, and the roster are Jinja templates. HTMX swaps the invitation list and the roster. Niche acquisition sites stay in other repositories. Public form routes are spec 002 and are not registered here. Every team uses the same route table. The CRM host and the session change `laravel::context`. They do not change which routes exist.

## Complexity Tracking

| Earlier gap | Resolution |
| --- | --- |
| A second membership table, a `clients` table, or a Spatie team per tenant | Membership is `model_has_roles` on `teams.id`. A tenant is a row in `tenants` with a required `team_id`. |
| Host-selected tenancy and a resolution cache | The CRM session selects the working team. `teams.address` does not. No `tenant_resolution:` cache and no `tenancy:*` commands. |
| `Registrar::before` granting `team.manage` | The callback cannot see the permission name. It returns `None`. `authorize_operator` performs the operator check. |
| Permission crate 0.1.4 on Laravel for Rust 0.3 | Locked at 0.1.5 because 0.1.4's `migrate` takes the removed `AnyTransaction` type. |
