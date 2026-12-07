# Data Model: Single-Database Multi-Tenancy

Schema adapted from [roberts/laravel-singledb-tenancy](https://github.com/roberts/laravel-singledb-tenancy) and from `spatie_permission::migrate` in [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust) 0.1.4 with teams enabled. Types are Laravel for Rust schema types on Postgres. `table.id()` is an auto-incrementing big integer primary key. The application models use `u64` for those ids, matching `User`.

Migrations are forward-only and live in `database/migrations/`. Permission tables are created by `spatie_permission::migrate`, which reads `PERMISSION_TEAMS`. A following migration adds foreign keys from the team columns to `tenants.id`. Do not hand-write the five permission tables.

## tenants

PHP source: README migration in `laravel-singledb-tenancy` (`Schema::create('tenants', ...)`).

| Column | Rust schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | Primary key. The seeded primary tenant is id 1 and cannot be deleted or suspended by an owner. |
| `name` | `string` | no | Display name. Duplicates across tenants are allowed. |
| `slug` | `string` unique | no | Spec "short name". Generated from `name` when omitted. The creator must supply a new slug when it is taken. Route key. |
| `domain` | `string` unique | yes | Full host, such as `acme.example.com` or `acme.com`. Lookup key for resolution. Empty means the tenant is reached only through the primary host and the switcher. |
| `created_at` | `timestamps()` | no | |
| `updated_at` | `timestamps()` | no | |
| `suspended_at` | `timestamp` nullable | yes | Null means active. Set means suspended. The package README calls this soft delete. |

Indexes: unique `slug`, unique `domain`.

Model: `src/models/tenant.rs`, with `TenantPolicy` and `TenantFactory` in that file. `#[model(table = "tenants")]`.

State:

- **Active**: `suspended_at` is null. Resolution may select it.
- **Suspended**: `suspended_at` is set. Resolution returns 403. Role assignments and pending invitations for this tenant are already removed when an owner closes it. A super admin may reactivate, which clears `suspended_at` and dispatches `TenantReactivated`. Reactivation does not recreate memberships.
- **Force-deleted**: row removed. Allowed for a super admin when `id` is not 1. Dispatches `TenantDeleted`. Database foreign keys remove invitations and team assignments.

Creating dispatches `TenantCreated`. The creating path fills `slug` from `name` when the slug is blank. Deleting id 1 fails before a row change.

The primary tenant is seeded with id 1, the application name, slug `primary`, and the host from the application URL. Customer organizations are inserted afterward and receive later ids.

## users

Existing table and model. Unchanged columns. No `tenant_id`. A person is global (spec FR-007).

Adaptation: set the model morph to `user` so Spatie stores `model_type = 'user'`.

```rust
#[model(table = "users", morph = "user")]
#[derive(Authenticatable)]
pub struct User { /* existing fields */ }
```

`password` and `remember_token` stay `#[serde(skip)]`.

On user delete, the permission provider already deletes that morph's assignments (`Deleted<User>` listener inside `service_provider`).

## Permission tables

Created by `spatie_permission::migrate` when `PermissionConfig.teams` is true. Column layout matches `src/schema.rs` for `TeamRole` in the crate. Names match the PHP Spatie tables.

### permissions

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | big integer, auto-increment, primary | no | Crate uses `i64` keys. |
| `name` | string | no | Ability name. Unique together with `guard_name`. |
| `guard_name` | string | no | Namespace. This app uses `web`. It is not the session guard. |
| `created_at` | timestamp | yes | Added by `GrantModel::additional_columns` on the built-in model. |
| `updated_at` | timestamp | yes | |

Unique index: (`name`, `guard_name`).

Seeded names, all guard `web`:

- `organization.view`
- `organization.update`
- `organization.close`
- `membership.view`
- `membership.invite`
- `membership.remove`
- `membership.promote`
- `invitation.view`
- `invitation.revoke`
- `tenant.manage`

`tenant.manage` is the super-admin tenant-administration ability. It is not given to `owner` or `member`.

### roles

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | big integer, auto-increment, primary | no | |
| `name` | string | no | `owner` or `member` for registered levels. |
| `guard_name` | string | no | `web`. |
| `team_id` | big integer | yes | Null means a global role, visible in every tenant. A non-null value is a role that exists only for that tenant. This plan seeds global roles only. |
| `created_at` | timestamp | yes | |
| `updated_at` | timestamp | yes | |

Indexes from the crate: index on `team_id`; unique (`team_id`, `name`, `guard_name`).

Follow-up migration: nullable foreign key `team_id` references `tenants.id`, null on delete. Global rows stay valid because the column is null.

### role_has_permissions

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `permission_id` | big integer | no | FK to `permissions.id`, cascade delete. |
| `role_id` | big integer | no | FK to `roles.id`, cascade delete. |

Primary key: (`permission_id`, `role_id`). No `guard_name` and no `team_id` on this pivot. The guard and team come from the role and permission rows.

Seed:

- `owner` receives every permission except `tenant.manage`.
- `member` receives `organization.view` and `membership.view`.

### model_has_roles

This pivot is the membership. One row means the user holds that level in that tenant.

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `team_id` | big integer | no | Tenant id. Required by the crate when teams are on. |
| `role_id` | big integer | no | FK to `roles.id`, cascade delete. |
| `model_id` | big integer | no | `users.id`. |
| `model_type` | string | no | `user`. |

Primary key: (`team_id`, `role_id`, `model_id`, `model_type`).

Index: (`model_id`, `model_type`). Index: (`team_id`).

Follow-up migration: `team_id` references `tenants.id` and cascades on delete.

Application rule, enforced in the membership action: a `(team_id, model_id, model_type)` triple has at most one row. `sync_roles` replaces the previous level. The last `owner` row for a `team_id` cannot be deleted or swapped to `member`.

### model_has_permissions

Same shape as `model_has_roles`, with `permission_id` instead of `role_id`. Primary key: (`team_id`, `permission_id`, `model_id`, `model_type`). Foreign keys cascade. `team_id` references `tenants.id`.

Registered levels do not insert rows here. The table exists because the crate creates it and because a later direct grant must stay team-scoped. A direct grant never bypasses the last-owner rule.

## invitations

W3RD table. Tenant-owned. Not part of either package.

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | |
| `tenant_id` | `foreign_id` to `tenants.id`, cascade delete | no | Set from the current tenant. |
| `email` | string | no | Stored in a normalized form the application uses for user emails. |
| `role_name` | string | no | Level to assign on acceptance. First version allows `member` only. |
| `invited_by` | `foreign_id` to `users.id` | no | The owner who sent it. Restrict on delete, or set null only if the product later allows owners to be removed while invites remain. First version: restrict, and the close action deletes invitations before user deletion is relevant. |
| `expires_at` | timestamp | no | `laravel::now()` plus 7 days at insert. |
| `revoked_at` | timestamp | yes | Set when the owner revokes. |
| `accepted_at` | timestamp | yes | Set when acceptance assigns the role. |
| `created_at` | timestamps | no | |
| `updated_at` | timestamps | no | |

Index: (`tenant_id`, `email`).

Pending means `accepted_at` is null, `revoked_at` is null, and `expires_at` is in the future. A second pending row for the same tenant and email is refused in a transaction. A unique index cannot express expiry, so the transaction is the rule. After revoke or expiry, a new row is inserted with a new seven-day `expires_at`.

Acceptance assigns the Spatie role named `role_name` for `tenant_id` and sets `accepted_at`. An email that already holds a role in that tenant does not gain a second assignment. The response tells them they already belong.

## Tenant-owned tables added later

`tenancy:add-column {table}` scaffolds a forward migration. Default options match the PHP command: `tenant_id` big integer, not null, indexed, foreign key to `tenants.id` with cascade delete. `--nullable` and flags to skip the foreign key or the index match the PHP options.

Every model stored in such a table is tenant-owned: queries go through `query_for_current()`, creates copy the context tenant id, and policies 404 a row whose `tenant_id` is not current. `users` is not a candidate for this command.

## Relationships

- `Tenant` has many `Invitation` rows.
- `Tenant` has many users through `model_has_roles` where `model_type = 'user'` and `team_id = tenants.id`. The crate helper `User::teams` is the inverse, from a person to the tenants where they hold a role.
- `Invitation` belongs to `Tenant` and belongs to the inviting `User`.
- `User` has many role assignments. The user's organizations are the distinct `team_id` values on those rows joined to active tenants.
- `Role` belongs to many `Permission` through `role_has_permissions`.

Eager-load these with `.with(...)`. Laravel for Rust does not lazy-load relationships.

## Context values

Stored with `laravel::context` for the current request, command, or job. Queued jobs dispatched inside a request inherit them.

| Key | Meaning |
| --- | --- |
| `tenant_id` | Tenant the request is working in. Absent when no tenant is resolved. |
| `tenant_scope` | `enforce` (default once any tenant exists), `bypass` (`for_all_tenants`), or `off` (zero tenants, smart fallback). |

Session key `current_tenant_id` remembers the switcher choice on the primary host. It is not a substitute for a role assignment.
