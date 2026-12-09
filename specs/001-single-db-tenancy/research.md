# Research: Single-Database Multi-Tenancy

## Package parity

### Decision

Implement the behavior of [roberts/laravel-singledb-tenancy](https://github.com/roberts/laravel-singledb-tenancy) inside this Laravel Rust application, and implement registered user levels with [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust) `0.1.4` (`spatie-laravel-permission` on crates.io, Rust import `spatie_permission`). [spec.md](spec.md) is the product source. Where the PHP package disagrees with that spec, the spec wins. A tenant row is the organization a person works in.

### Rationale

The PHP package is the starting point for resolution, isolation, lifecycle, cache, and commands. The Spatie crate is the Rust port of the role and permission tables, including team-scoped grants. W3RD already has one `users` table and one Postgres database. Both packages assume that shape. The product decisions below keep the privacy rules in the amended spec.

### Alternatives considered

- A hand-rolled `memberships` table with an `owner`/`member` enum. Rejected because the requested user levels are Spatie roles, and a second membership store would drift from `model_has_roles`.
- One database per tenant. Rejected by the spec, the constitution, and the PHP package.
- Porting Filament resources. Rejected because this application UI is server-rendered Jinja, HTMX, and Alpine.js. The Filament tenant resource becomes Jinja templates and handlers with the same authorization rules.

## Feature map

| PHP package behavior | Rust adaptation |
| --- | --- |
| `tenants` table: `name`, unique `slug`, nullable unique `domain`, timestamps, soft delete | Same columns. Suspension is a nullable `suspended_at` timestamp. See the column-name decision below. |
| Resolve tenant from the request host (`DomainResolver`, middleware `tenant`, `tenant:domain`, `tenant:subdomain`) | `src/http/middleware/resolve_tenant.rs` reads `request.host()`. Outside production, `FORCE_TENANT_DOMAIN` still selects that domain. The order after that is the product order in [tenant-resolution.md](contracts/tenant-resolution.md). |
| `TenantContext`, `current_tenant()`, `runWith`, `runWithout` | `laravel::context` on the request task. A queued job dispatched from that request inherits the context values (`docs/context.md`). `tokio::spawn` drops context; work that must keep it uses `laravel::task::spawn`. |
| `TenantScope` + `HasTenant` global scope | No global scope exists in Laravel for Rust 0.2. `query_for_current()` on the tenant-owned model applies the filter. The model policy returns 404 when `tenant_id` is not the context tenant. |
| `scope_bindings` | Stays the framework's parent/child check (`docs/models.md`). It requires the child in the URL to belong to the parent parameter. It does not decide which organization is current. |
| `forTenant` / `forAllTenants` | The super-admin organization index queries the `tenants` table. Customer rows go through `query_for_current()` after the command or request has set context. |
| Smart fallback when zero tenants exist | `query_for_current()` leaves scoping off only while `tenants` is empty. |
| Unknown host falls back to tenant id 1 | Left in the PHP package. Here the context stays empty, reads return nothing, and writes fail. The response does not confirm a customer. |
| Unresolved strategy `continue`, `exception`, `redirect` | The empty-context outcome is the product behavior. Those three strategies are not configuration. |
| Suspended tenant returns 403 on resolution | Left in the PHP package. A suspended or closed host uses the same empty-context path as an unknown host. Owner "close" sets `suspended_at` and removes that tenant's role assignments and invitations. |
| Tenant id 1 cannot be deleted | The row with `is_primary` set cannot be suspended or deleted. The id is whatever the database assigns. |
| `TenantCreated`, `TenantResolved`, `TenantSuspended`, `TenantReactivated`, `TenantDeleted` | One `src/events/tenancy.rs` module, dispatched with `laravel` events. |
| Cache by domain, existence, and primary tenant (`tenant_resolution:` prefix, TTL 3600) | The application cache. Production uses the database store (`CACHE_STORE=database`). The `redis` feature is not enabled. TTL comes from config and defaults to 3600 seconds. Slug, domain, suspension, and primary-mark changes forget the affected keys. |
| `tenancy:info`, `tenancy:cache:clear`, `tenancy:cache-fallback-status` | Those three commands live under `src/console/`. |
| `tenancy:add-column` | Not ported. A later table includes `tenant_id` in the migration that creates it. |
| `TenantAware` jobs and `TenantAwareCommand` | Not ported. Dispatched jobs already inherit context. A per-tenant command calls a plain function inside a loop that sets context. |
| Per-tenant PHP route files `routes/tenants/{domain}.php` | One route table in `src/routes/web.rs`. The host changes context and does not add routes. |
| `AuthorizePrimaryTenant` (`auth.primary`) aborts 404 unless current tenant id is 1 | The middleware returns 404 unless the request host is the marked primary organization. The check is the host, including when the switcher has selected a customer as the working organization. |
| Super admin is `TENANCY_SUPER_ADMIN_EMAIL` | `Registrar::before` may allow only `tenant.manage` for that email on the primary host. It does not grant organization or membership abilities in a customer organization. |
| Filament tenant CRUD | Handlers in `src/http/handlers/` and Jinja templates under `resources/views/`. HTMX swaps the switcher, the invitation list, and the member list. The rules are `docs/frontend.md`. |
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

The request host selects the candidate tenant. The primary organization is the row with `is_primary` set, and its `domain` is the application host. On that host, the signed-in person's session `current_tenant_id` selects which organization they are working in, and that value must be an active tenant where they hold a role. A customer domain forces that customer tenant for the request and ignores the switcher session. Tenant-owned reads and writes still require a Spatie role assignment for that team. A missing assignment yields an empty list or a 404, and the response body does not include another organization's name.

A host that matches no open organization, including the host of a suspended or closed customer, leaves `tenant_id` empty. It does not select the primary organization. Reads return nothing and writes fail.

### Rationale

The package resolves by host and then scopes every `HasTenant` query to that host's tenant, and its default failure handling selects tenant id 1. Spec FR-023 and FR-024 require an unmatched or unavailable address to select no organization. The switcher on the primary host, and the host itself on a customer domain, satisfy FR-014 and FR-022 together. Spatie's team docs say the application must validate team membership before building the team context. A numeric id is a poor primary mark because tests, a reseed, and a restore assign ids independently.

### Alternatives considered

- Session switcher only, with no domain resolution. That drops FR-022.
- Host resolution only, with no switcher. That breaks FR-014 for people who belong to several organizations on the application host.
- Falling back to the primary row, returning 403 with `Tenant is suspended`, or branching on `id == 1`. Each of those contradicts the amended spec.

## Isolation without a global scope

### Decision

Tenant-owned models expose `query_for_current()` next to the policy and factory. `query_for_current()` filters `tenant_id` to the context id. When at least one tenant exists and the context has no tenant, it returns an empty result without querying customer rows. Inserts set `tenant_id` from the context and fail before insert when the context is empty. The model policy returns 404 when the row's `tenant_id` is not the context tenant, including when the signed-in person holds a role in that other organization. Handlers receive rows that already passed that check.

`scope_bindings` remains available for a nested resource whose child must belong to the parent parameter in the URL. A binding that succeeds for a parent organization the person belongs to is still refused when that organization is not the context tenant.

### Rationale

Laravel for Rust 0.2 documents `scope_bindings` for nested routes and has no Eloquent global scope. A helper on the model is the local equivalent of `HasTenant`, and principle VII keeps that helper beside the model that owns the rows. Short-circuiting to an empty result avoids a raw `1 = 0` predicate. The PHP scope uses `whereRaw('1 = 0')` when tenants exist and no context is set; the empty result matches that outcome. FR-003 allows access only while the organization is current, so a URL that names another membership is a 404.

### Alternatives considered

- Remembering to add `tenant_id` in each handler. A missed filter leaks rows, which is the failure the PHP scope exists to prevent.
- A process-wide tenant singleton. Concurrent requests share the process. `laravel::context` is task-local to the request, command, or job.
- Treating `scope_bindings` as the tenancy boundary. It answers "does this child belong to the parent in the URL?" and still serves a person who belongs to the parent named in the URL. That parent may be a different organization from the one they are working in.
- A `src/tenancy/` module whose job is remembering `tenant_id`. The model method and the middleware already have those jobs.

## User levels via Spatie permissions

### Decision

Add `spatie-laravel-permission = "0.1.4"`. Register `spatie_permission::service_provider::<User, spatie_permission::TeamRole>()` from `src/app.rs`. Set `PERMISSION_TEAMS=true` and `PERMISSION_GUARD=web` before the permission migration runs. Call `spatie_permission::migrate` from an application migration. The team id is `tenants.id`.

Registered levels are global roles (`roles.team_id` is null) assigned per tenant on `model_has_roles`:

| Level | Role name | Who receives it | Permissions |
| --- | --- | --- | --- |
| Owner | `owner` | The person who creates the organization, and anyone an owner promotes | `organization.view`, `organization.update`, `organization.close`, `membership.view`, `membership.invite`, `membership.remove`, `membership.promote`, `invitation.view`, `invitation.revoke` |
| Member | `member` | A person who accepts an invitation | `organization.view`, `membership.view` |

Direct user permissions stay unused for these levels. Roles carry the permissions. A person has at most one of these roles per tenant. Changes use `sync_roles` with that single role so a second level cannot stick.

The super admin remains the configured email. `Registrar::before` may allow only the permission `tenant.manage`, and only when the request host is the marked primary organization. It leaves organization and membership permissions to the team role check, including while the operator is switched into a customer organization.

`User` keeps a global identity. Set `#[model(table = "users", morph = "user")]` so pivot `model_type` is the stable string `user`. The existing `users.id` is `u64`. Spatie's built-in `TeamRole` stores `model_id` as `i64` (`big_integer`, unsigned on MySQL). Serial ids fit in both. `Subject::for_model` stringifies `User::Id`.

Creating an organization inserts the tenant and assigns `owner` for that team inside one `db::transaction`. Accepting an invitation assigns `member` (or the invitation's `role_name` when that role exists) and sets `accepted_at` in that same transaction, and it does not change `current_tenant_id` when the person is already working in an organization. Removing a member, leaving, or closing the organization deletes that team assignment inside the action's transaction. The last remaining `owner` assignment for a tenant cannot be removed or replaced with `member`. That refusal lives in the action, and a test calls the action directly.

Package commands used by operators: `permission:create-permission`, `permission:create-role`, `permission:assign-role` with `--team-id`, `permission:show`, and `permission:cache-reset`.

### Rationale

The crate's teams mode is the PHP team feature: global roles have a null team id, and every assignment row requires a team id. That is the registered-user level for one person in one organization. The spec's membership entity is this assignment, so the plan does not add a parallel `memberships` table.

### Alternatives considered

- Teams disabled, with the tenant encoded in the role name (`owner:acme`). Rejected because renaming a slug would fork role identity, and the crate already has team columns.
- A custom `RoleModel` with `ModelKey = u64`. Deferred. Use it only if `Subject::for_model` fails to compile against `User`'s `u64` id. The table layout stays the package schema either way.
- Seeding a distinct owner role per tenant. Rejected. Global roles keep one definition of each level, and the assignment pivot supplies the tenant.

## Tests

### Decision

Proof is `#[laravel::test]` feature tests of this application's behavior, plus a direct call to the last-owner action. Isolation creates two organizations with two owners, requests the other organization's URL, asserts not found, and asserts the body lacks the other organization's name. Invitation expiry calls `app.travel` past seven days. The invitation scenario uses `mail::fake` and `queue::fake`. The primary organization is built with the factory flag `is_primary`. Scenarios are listed in [quickstart.md](quickstart.md).

### Rationale

Constitution principle VI asks for tests of W3RD's behavior. The action test calls the last-owner refusal directly, so the rule is proven in the transaction that enforces it. Spatie's permission-cache internals and the framework router already have their own tests.

### Alternatives considered

- Assuming the seeded primary row is id 1. A reseed or a restore assigns a different id and the test would protect the wrong row.
- Asserting the PHP package's 403 `Tenant is suspended`. Spec FR-023 and FR-024 require the empty, non-confirming response.

## Invitations

### Decision

Invitations stay a W3RD table. Neither reference package has them. `role_name` records the level that acceptance will assign, default `member`. Owners may invite only a level whose permissions are a subset of their own. The first version invites `member` only. `expires_at` is `laravel::now()` plus 7 days. The invitation mail is queued. The HTTP response is the same whether the email already has an account, and the message names this organization and the inviter.

Screens are Jinja under `resources/views/`. HTMX swaps the switcher, the invitation list, and the member list. The member list eager-loads the user, uses a stable `ORDER BY`, and includes only the current organization. `docs/frontend.md` is the UI rule.

### Rationale

Spec FR-009 through FR-012 require email invitations, a seven-day expiry, revoke, and a single pending invite per email and organization. The role column lets a later level be invited without a second table. One transaction keeps the role assignment and `accepted_at` together. Queued mail keeps the HTTP response free of account-existence timing.

## Commands and later tables

### Decision

Console support is `tenancy:info`, `tenancy:cache:clear`, and `tenancy:cache-fallback-status`. Create, invite, accept, switch, leave, and close are functions in `src/actions/tenancy.rs`, each in one `db::transaction`. A command that must visit every active organization loops, sets `laravel::context` to that tenant, and calls a plain function. Later tenant-owned tables declare `tenant_id` in the migration that creates them.

### Rationale

The framework already inherits context into queued jobs, so a `TenantAware` job wrapper would record the same value twice. A `TenantAwareCommand` base and a `tenancy:add-column` scaffolder each exist to remember `tenant_id` for tables that should name their column when they are born. Principle VII leaves that work on the model, the action, and the migration.

### Alternatives considered

- Porting `tenancy:add-column` and `TenantAwareCommand` for package parity. The spec's later-table rule is the creating migration, and a per-tenant command is a loop at the call site.

## Spec alignment

### Decision

On 2026-12-09 the owner asked for these product decisions to be written into the feature documents. [spec.md](spec.md) now includes web addresses, unavailable organizations, the marked primary organization, owner and member as the only membership levels, and a limited operator. This research, the data model, the contracts, and the quickstart match that spec. Tasks and application code wait until they are requested.

### Rationale

Constitution principle I says implementation follows the spec. The earlier plan recorded package behavior the spec still excluded. The amendment closes that gap before tasks exist.

### Alternatives considered

- Leaving the spec's original assumptions in place and treating the plan as a second source. Implementation would then have two sources, and principle I would still block the work.
- Encoding Rust type names, middleware, and status codes in `spec.md`. The spec stays in product language. The plan and contracts carry the Laravel Rust shape.
