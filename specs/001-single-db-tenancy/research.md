# Research: Single-Database Multi-Tenancy

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


## Package parity

### Decision

Implement the privacy boundary from [spec.md](spec.md) inside this Laravel Rust application, and implement team roles with [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust) `0.1.5` (`spatie-laravel-permission` on crates.io, Rust import `spatie_permission`). The spec is the product source. The PHP package [roberts/laravel-singledb-tenancy](https://github.com/roberts/laravel-singledb-tenancy) is a reference for one shared database, soft delete, and a pause timestamp. Where that package treats its tenant row as the clan a person works in, this product uses `teams`. A tenant here is a record that belongs to exactly one team.

### Rationale

W3RD already has one `users` table and one Postgres database. The Spatie crate supplies team-scoped role rows. The product decisions below keep one membership store and one team row per team.

### Alternatives considered

- A hand-rolled `memberships` table. Rejected. The role assignment is `model_has_roles`, and a second store would drift from it.
- One database per team. Rejected by the spec and the constitution.
- A Spatie team per tenant, or a `clients` table beside `tenants`. Rejected. `tenants.team_id` is the only link, and any role on the working team can view every tenant of that team.
- Porting Filament resources. Rejected. The UI is server-rendered Jinja and HTMX.

## What was adapted from the PHP package

| PHP package behavior | Rust adaptation |
| --- | --- |
| One table for the privacy boundary, with `name`, unique `slug`, timestamps, soft delete, and a separate pause timestamp | `teams` has those columns, plus unique nullable `address`, `team_type`, and `is_primary`. Pause is `teams.suspended_at`. Close is `deleted_at`. |
| Resolve the boundary from the request host | `resolve_team` selects a team only on `CRM_HOST`, from session `current_team_id` or the person's only open team. Any other host leaves `team_id` empty. `teams.address` is stored and is not used for selection. |
| Context helpers and jobs that inherit the current boundary | `laravel::context` keys `team_id`, `team_scope`, and `on_crm`. A queued job dispatched from the request inherits them. `tokio::spawn` drops context. Work that must keep it uses `laravel::task::spawn`. |
| A global scope on every owned row | Laravel for Rust 0.3 has no Eloquent-style global scope. `query_for_current()` on the team-owned model applies the filter. The policy returns 404 when the row's `team_id` is not the working team. |
| Unknown host falls back to id 1 | The context stays empty. Reads return nothing. Writes store nothing. The response does not confirm that a team exists. |
| Suspended host returns 403 | An unavailable or closed team is omitted from the switcher. A non-CRM host uses the empty-context path. |
| Primary row cannot be removed | The row with `is_primary` set cannot be paused or closed. The id is whatever the database assigns. A partial unique index allows one primary row. |
| Domain cache, `tenancy:info`, and per-tenant route files | Not ported. Selection is the CRM session, so there is no `tenant_resolution:` cache and no `tenancy:*` command. Routes stay in `src/routes/web.rs`. |
| Super admin by email on the primary host | `OPERATOR_EMAIL` on `CRM_HOST`. See the registrar decision below. |

## Close and unavailable

### Decision

Unavailable is an operator pause of a team: `teams.suspended_at` is set, memberships and invitations stay, every tenant's public form stops, and the team cannot be the working team. Clearing `suspended_at` makes the same people able to work again. Close sets `deleted_at` on the team and soft-deletes pending invitations. It does not set `deleted_at` on `model_has_roles`. The team's `deleted_at` ends ordinary work, and an owner can still see who belonged. Making the team available clears only `suspended_at` and leaves a close in place. Closing one tenant sets that tenant's `deleted_at` and leaves the team and its other tenants in place. There is no `suspended_at` on `tenants` and no separate delete action.

### Rationale

The spec separates a reversible pause from a close that stays stored. The PHP package's published migration used a soft-delete helper named `suspended_at` while the model used `deleted_at`. This application keeps the two columns apart so a pause and a close cannot overwrite each other.

### Alternatives considered

- Using `deleted_at` as the pause column. That would make "make available" reopen a close.
- Hard-deleting role rows on close. The constitution requires stored records to remain, and the owner of a closed team can still see the roster.

## Working team

### Decision

On the CRM host, `resolve_team` uses session `current_team_id` when the signed-in person holds a live role on that open team. One open team is stored in the session automatically. Zero open teams leaves `team_id` empty and shows how to create a team, plus pending invitations for that person's email. A non-CRM host does not read the session team, including when the host equals a tenant's bare domain or the primary team's address. While `teams` is empty, `team_scope` is `off`. After a team exists, an empty working team sets `team_scope` to `enforce`, and `query_for_current()` matches no rows.

A public form is spec 002. It follows the tenant whose bare domain was asked and does not use this middleware to pick a team.

### Rationale

Spec FR-014, FR-022, and FR-023 select the working team on W3RD.io and refuse to treat any other address as a team selector. The PHP package's host order would confirm a team by answering on its address.

### Alternatives considered

- Selecting the team from `teams.address` or from `tenants.domain` for signed-in CRM pages. That collapses the CRM address, the public bare domain, and the working team into one field.
- Falling back to the primary team. The spec says the primary team is not a default destination.

## Isolation without a global scope

### Decision

Team-owned models expose `query_for_current()` next to the policy and factory. When `team_scope` is `enforce` and `team_id` is absent, the helper filters to a key that matches nothing. Inserts that require a team read `current_team_id()` and store nothing when it is absent. The model policy returns 404 when the row's team is not the working team. `can_view_team` still allows a closed team when the caller holds a live owner role, so the owner can see the kept records. A paused team is not a working team.

`scope_bindings` remains the framework's parent/child check. It does not decide which team is current. Membership updates bind the second `User` with the route parameter `{user}`, because route model binding uses the model's parameter name.

### Rationale

Laravel for Rust documents `scope_bindings` for nested routes and has no global scope. A helper on the model is the local equivalent of a tenant scope, and principle VII keeps that helper beside the model.

### Alternatives considered

- Filtering only inside each handler. A missed filter would leak another team's rows.
- A process-wide team singleton. Concurrent requests share the process. `laravel::context` is task-local.

## Roles

### Decision

Use `spatie-laravel-permission` 0.1.5 with `default-features = false`. Register `service_provider::<User, TeamRole>()` from `src/app.rs`. Set `PermissionConfig.teams = true` in application config before `spatie_permission::migrate` runs. The published 0.1.4 migration function takes `laravel::db::AnyTransaction`, which 0.3 removed. 0.1.5 takes `&mut Transaction<'_>` and requires `laravel-rust` 0.3. The application crate is 0.3 for that reason.

Global roles `owner`, `member`, and `intern` are created with a null `roles.team_id`. The permission lists are in `src/support/tenancy.rs` and [permission-levels.md](contracts/permission-levels.md). `team.manage` is seeded and given to no role.

`Registrar::before` is installed and returns `None`. In 0.1.5 the callback is `Fn(Subject) -> Option<bool>` for every permission check. It cannot see the permission name. `Some(true)` would allow every ability, including owner actions in teams the operator does not belong to. `authorize_operator` therefore checks `OPERATOR_EMAIL` and the CRM host for the admin routes.

`assign_role` writes `model_has_roles` itself. It sets `deleted_at` on other live rows for that person and team, then clears `deleted_at` on the target role or inserts it. Authorization uses that `deleted_at` column because the crate's `has_role` ignores it. Direct permission grants are not seeded.

`User.id` is `u64`. Pivot `model_id` is `i64`. Assignment converts with `i64::try_from`. The morph is `user`. Guard name comes from `PERMISSION_GUARD` and defaults to `web`.

### Rationale

One global role definition per level keeps the grid the same on every team. The assignment pivot supplies the team. The crate's team schema is the membership store the spec describes.

### Alternatives considered

- Calling `remove_role` or `sync_roles` for a departure. Those crate methods hard-delete the pivot row.
- Returning `Some(true)` from `Registrar::before` for the operator email. That grants every permission on every team.
- A custom role type with `ModelKey = u64`. Serial ids fit in `i64`. The extra type is unnecessary.

## Closed values

### Decision

`TeamType` (`ordinary`, `founded`), `TenantType` (`member`, `founding`), `InvitationRole` (`member`, `intern`), and `TeamRoleName` (`owner`, `member`, `intern`) derive `Clone`, `Debug`, `Serialize`, `Deserialize`, and `Enum`, with `#[serde(rename_all = "snake_case")]`. Columns are `string`. There is no Postgres enum type and no second list inside `enumeration()`.

### Rationale

Constitution IX. The schema `enumeration()` helper decodes as `String` and would be a second list of the same names.

### Alternatives considered

- Separate PHP-style enum class files. The Laravel Rust pattern is the enum beside the model, or in `src/support/` when two features share it.
- Storing the ordinary team type as `team`. That name collides with the entity.

## Invitations and sign-in

### Decision

Invitations are a W3RD table. `role_name` is `member` or `intern`. `expires_at` is seven days. One pending row per email and team is enforced in the invite transaction. Ending an invitation sets `deleted_at`. The queued message names the team and the inviter. The HTTP response does not reveal whether the email has an account.

Sign-in is the X driver in `src/social/`. Password may be stored and is not a sign-in method. There is no public registration form. The X callback signs in an existing provider identity. With a pending invitation in the session and no matching provider user, it creates the account from the invitation email. Without that session it returns to login and creates no account. X identity is `provider` plus `provider_id`. An existing row with no `provider_id` may be linked when the invitation email matches, so the seeded operator can complete a first X login. A second provider identity for an email that already has a provider id is not attached to that row.

`finish_member_join` and `finish_founding_join` live in `src/actions/tenancy.rs` for spec 002 to call. This feature does not register the public form, the approval screen for applications, or the join page.

### Rationale

Spec FR-007 and FR-009 through FR-012 require X sign-in, a seven-day email invitation, and a single pending invite. The join finishers are the tenancy outcome of an approved application. The form that collects the application is the next feature.

## Tests

### Decision

Proof is `#[laravel::test]` feature tests listed in [quickstart.md](quickstart.md). Isolation uses two teams and asserts not found. Invitation expiry uses `app.travel`. Delivery uses `mail::fake`. The working-record job uses `queue::fake` and then the sync driver. The primary team comes from `ensure_setup`, which looks up `OPERATOR_EMAIL`. Tests do not assume that row's id.

### Rationale

Constitution principle VI asks for tests of this application's behavior. The framework's router and Spatie's cache already have their own tests.

## Spec alignment

### Decision

On 2026-12-14 the owner settled the product language. The privacy boundary is a team. A tenant belongs to one team and has one bare domain. A new team starts empty until an owner of the admin team approves each tenant. Intern is a team role. Founding creates a team with no tenants. [spec.md](spec.md), [data-model.md](data-model.md), this research, the contracts, and the quickstart describe that model. The spec status remains Draft.
