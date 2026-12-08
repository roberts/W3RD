# Research: Single-Database Multi-Tenancy

## Package parity

### Decision

Implement the behavior of [roberts/laravel-singledb-tenancy](https://github.com/roberts/laravel-singledb-tenancy) inside this Laravel Rust application, and implement registered user levels with [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust) `0.1.4` (`spatie-laravel-permission` on crates.io, Rust import `spatie_permission`). Keep the product nouns from `spec.md`: a tenant row is the organization a person works in.

### Rationale

The PHP package is the functional source for resolution, isolation, lifecycle, cache, commands, and the primary tenant. The Spatie crate is the Rust port of the role and permission tables, including team-scoped grants. W3RD already has one `users` table and one Postgres database. Both packages assume that shape.

### Alternatives considered

- A hand-rolled `memberships` table with an `owner`/`member` enum. Rejected because the requested user levels are Spatie roles, and a second membership store would drift from `model_has_roles`.
- One database per tenant. Rejected by the spec, the constitution, and the PHP package.
- Porting Filament resources. Rejected because this application UI is server-rendered Jinja, HTMX, and Alpine.js. The Filament tenant resource becomes Jinja templates and handlers with the same authorization rules.

## Feature map

| PHP package behavior | Rust adaptation |
| --- | --- |
| `tenants` table: `name`, unique `slug`, nullable unique `domain`, timestamps, soft delete | Same columns. Suspension is a nullable `suspended_at` timestamp. See the column-name decision below. |
| Resolve tenant from the request host (`DomainResolver`, middleware `tenant`, `tenant:domain`, `tenant:subdomain`) | `src/http/middleware/resolve_tenant.rs` reads `request.host()`, with the same forced-domain and fallback order. |
| `TenantContext`, `current_tenant()`, `runWith`, `runWithout` | `laravel::context` on the request task. Jobs dispatched from that request already inherit context values (`docs/context.md`). |
| `TenantScope` + `HasTenant` global scope | No global scope exists in Laravel for Rust 0.2. A `tenant_query` helper on tenant-owned models applies the filter, and route `scope_bindings` plus policies refuse foreign rows with 404. |
| `forTenant` / `forAllTenants` | Explicit query helpers. `for_all_tenants` is limited to super-admin diagnostics and tenant-admin screens. |
| Smart fallback when zero tenants exist | Skip scoping and resolution, matching `SmartFallback`. |
| Unknown host falls back to tenant id 1 when that row is active | Same default `failure_handling = fallback`. |
| Unresolved strategy `continue`, `exception`, `redirect` | Same three outcomes, configured in `src/config/tenancy.rs`. |
| Suspended tenant returns 403 on resolution | Same. Owner "close" sets `suspended_at` and removes that tenant's role assignments and invitations. |
| Tenant id 1 cannot be deleted | Primary tenant is seeded as id 1 and represents the application host. Customer organizations receive later ids and can be closed. |
| `TenantCreated`, `TenantResolved`, `TenantSuspended`, `TenantReactivated`, `TenantDeleted` | One `src/events/tenancy.rs` module, dispatched with `laravel` events. |
| Cache by domain, existence, and primary tenant (`tenant_resolution:` prefix, TTL 3600) | Laravel cache. Default store is the application cache. Redis is already a `laravel-rust` feature. |
| `tenancy:info`, `tenancy:cache:clear`, `tenancy:cache-fallback-status`, `tenancy:add-column` | Same signatures under `src/console/`. |
| `TenantAware` jobs and `TenantAwareCommand` (`--tenant`, `--all-tenants`) | Job middleware restores `tenant_id` from the captured context value. Commands set context per tenant. |
| Per-tenant PHP route files `routes/tenants/{domain}.php` | Compiled registry `src/routes/tenants.rs`, keyed by slug. Rust cannot include a route file per request. |
| `AuthorizePrimaryTenant` (`auth.primary`) aborts 404 unless current tenant id is 1 | Same middleware, used on the super-admin tenant screens. |
| Super admin is `TENANCY_SUPER_ADMIN_EMAIL` | Same config check. It unlocks tenant administration on the primary host. It does not grant customer-data permissions in other organizations. |
| Filament tenant CRUD | Handlers in `src/http/handlers/tenants.rs` and Jinja templates under `resources/views/tenants/`. HTMX returns the updated fragment. |
| `FORCE_TENANT_DOMAIN` outside production | Same, ignored when the application environment is production. |

## Suspension column

### Decision

Store suspension in `tenants.suspended_at`, a nullable timestamp. Active tenants are rows where `suspended_at` is null. Do not call the schema helper `soft_deletes()`, which creates `deleted_at`.

### Rationale

The package README migration is `softDeletes('suspended_at')`. The package model uses Laravel's default `SoftDeletes` column, `deleted_at`, and does not set `DELETED_AT`. The published migration text is the schema this plan follows. Laravel for Rust names the soft-delete helper column `deleted_at` only, so an explicit nullable timestamp keeps the package's column name.

### Alternatives considered

- `soft_deletes()` / `deleted_at`. Closer to the PHP model's default trait, further from the published migration.
- A status string. Loses the package's suspend and reactivate timestamps.

## Current organization and domain resolution

### Decision

The request host selects the candidate tenant. On the primary tenant's domain, the signed-in person's session `current_tenant_id` selects which organization they are working in, and that value must be a tenant where they hold a role. A customer domain forces that customer tenant for the request. Tenant-owned reads and writes still require a Spatie role assignment for that team. A missing assignment yields an empty list or a 404, and the response does not reveal another organization's rows.

### Rationale

The package resolves only by host and then scopes every `HasTenant` query to that host's tenant. The spec also requires one login, many organizations, and an explicit switcher. Using the switcher on the primary host, and the host itself on a customer domain, keeps both. Spatie's own team docs say the application must validate team membership before building the team context.

### Alternatives considered

- Session switcher only, with no domain resolution. Drops package behavior the user asked to keep.
- Host resolution only, with no switcher. Breaks spec FR-014 for people who belong to several organizations on the shared application host.

## Isolation without a global scope

### Decision

Tenant-owned models expose `query_for_current()`, `for_tenant(id)`, and `for_all_tenants()`. `query_for_current()` filters `tenant_id` to the context id. When at least one tenant exists and the context has no tenant, it returns an empty result without querying customer rows. Inserts set `tenant_id` from the context and fail before insert when the context is empty. Policies and scoped route bindings return 404 when the row's `tenant_id` is not the current tenant.

### Rationale

Laravel for Rust 0.2 documents `scope_bindings` for nested routes and has no Eloquent global scope. A helper that every tenant-owned query goes through is the local equivalent of `HasTenant`. Short-circuiting to an empty result avoids a raw `1 = 0` predicate. The PHP scope uses `whereRaw('1 = 0')` when tenants exist and no context is set; the empty result matches that outcome.

### Alternatives considered

- Remembering to add `tenant_id` in each handler. Rejected because a missed filter leaks rows, which is the failure the PHP scope exists to prevent.
- A process-wide tenant singleton. Rejected because concurrent requests share the process. `laravel::context` is task-local to the request, command, or job.

## User levels via Spatie permissions

### Decision

Add `spatie-laravel-permission = "0.1.4"`. Register `spatie_permission::service_provider::<User, spatie_permission::TeamRole>()` from `src/app.rs`. Set `PERMISSION_TEAMS=true` and `PERMISSION_GUARD=web` before the permission migration runs. Call `spatie_permission::migrate` from an application migration. The team id is `tenants.id`.

Registered levels are global roles (`roles.team_id` is null) assigned per tenant on `model_has_roles`:

| Level | Role name | Who receives it | Permissions |
| --- | --- | --- | --- |
| Owner | `owner` | The person who creates the organization, and anyone an owner promotes | `organization.view`, `organization.update`, `organization.close`, `membership.view`, `membership.invite`, `membership.remove`, `membership.promote`, `invitation.view`, `invitation.revoke` |
| Member | `member` | A person who accepts an invitation | `organization.view`, `membership.view` |

Direct user permissions stay unused for these levels. Roles carry the permissions. A person has at most one of these roles per tenant. Changes use `sync_roles` with that single role so a second level cannot stick.

The super admin remains the configured email. `Registrar::before` may allow only the permission `tenant.manage`. It must leave organization and membership permissions to the team role check.

`User` keeps a global identity. Set `#[model(table = "users", morph = "user")]` so pivot `model_type` is the stable string `user`. The existing `users.id` is `u64`. Spatie's built-in `TeamRole` stores `model_id` as `i64` (`big_integer`, unsigned on MySQL). Serial ids fit in both. `Subject::for_model` stringifies `User::Id`.

Creating an organization assigns `owner` for that team inside the same database transaction. Accepting an invitation assigns `member` (or the invitation's `role_name` when that role exists) and does not change `current_tenant_id` when the person is already working in an organization. Removing a member, leaving, or closing the organization deletes that team assignment. The last remaining `owner` assignment for a tenant cannot be removed or replaced with `member`.

Package commands used by operators: `permission:create-permission`, `permission:create-role`, `permission:assign-role` with `--team-id`, `permission:show`, and `permission:cache-reset`.

### Rationale

The crate's teams mode is the PHP team feature: global roles have a null team id, and every assignment row requires a team id. That is the registered-user level for one person in one organization. The spec's membership entity is this assignment, so the plan does not add a parallel `memberships` table.

### Alternatives considered

- Teams disabled, with the tenant encoded in the role name (`owner:acme`). Rejected because renaming a slug would fork role identity, and the crate already has team columns.
- A custom `RoleModel` with `ModelKey = u64`. Deferred. Use it only if `Subject::for_model` fails to compile against `User`'s `u64` id. The table layout stays the package schema either way.
- Seeding a distinct owner role per tenant. Rejected. Global roles keep one definition of each level, and the assignment pivot supplies the tenant.

## Invitations

### Decision

Invitations stay a W3RD table. Neither reference package has them. `role_name` records the level that acceptance will assign, default `member`. Owners may invite only a level whose permissions are a subset of their own. The first version invites `member` only.

### Rationale

Spec FR-009 through FR-012 require email invitations, a seven-day expiry, revoke, and a single pending invite per email and organization. The role column lets a later level be invited without a second table.

## Spec boundaries this plan expands

### Decision

This plan includes domain resolution, suspension, the primary tenant, super-admin tenant administration, and Spatie levels. `spec.md` still lists custom domains, a platform operator, and roles beyond owner and member as out of scope. Amend `spec.md` before `/speckit-tasks` or `/speckit-implement`.

### Rationale

The planning request explicitly asks for all functionality of the PHP package and for Spatie user levels. Constitution principle I says implementation follows an approved spec. The design records the expansion now so the spec amendment has a concrete target.

### Alternatives considered

- Planning only the original spec and omitting domains and Spatie. That would ignore the planning request.
- Editing `spec.md` inside this command. Spec Kit planning stops at design artifacts. The amendment is a follow-up to `/speckit-specify` or a direct spec edit the owner accepts.
