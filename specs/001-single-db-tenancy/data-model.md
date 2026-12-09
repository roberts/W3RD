# Data Model: Single-Database Multi-Tenancy

Schema adapted from [roberts/laravel-singledb-tenancy](https://github.com/roberts/laravel-singledb-tenancy) and from `spatie_permission::migrate` in [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust) 0.1.4 with teams enabled. Types are Laravel for Rust schema types on Postgres. `table.id()` is an auto-incrementing big integer primary key. The application models use `u64` for those ids, matching `User`.

Migrations are forward-only and live in `database/migrations/`. Permission tables are created by `spatie_permission::migrate`, which reads `PERMISSION_TEAMS`. A following migration adds foreign keys from the team columns to `tenants.id`. Do not hand-write the five permission tables.

## tenants

PHP source: README migration in `laravel-singledb-tenancy` (`Schema::create('tenants', ...)`).

| Column | Rust schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | Primary key. The database assigns it. Application code identifies the primary organization with `is_primary`. |
| `name` | `string` | no | Display name. Duplicates across tenants are allowed. |
| `slug` | `string` unique | no | Spec "short name". Generated from `name` when omitted. The creator must supply a new slug when it is taken. Route key. |
| `domain` | `string` unique | yes | Full host, such as `acme.example.com` or `acme.com`. Lookup key for resolution. Empty means the tenant is reached through the primary host and the switcher. |
| `is_primary` | `boolean`, default false | no | Exactly one row is true. That row is the primary organization. The seed sets it through the factory flag. |
| `created_at` | `timestamps()` | no | |
| `updated_at` | `timestamps()` | no | |
| `suspended_at` | `timestamp` nullable | yes | Null means active. Set means unavailable. The package README calls this soft delete. |

Indexes: unique `slug`, unique `domain`. At most one `is_primary = true` row. After the primary seed, exactly one row is true. Enforce that in the seed and in any later change that moves the mark, inside the same transaction as the write. A partial unique index may back the transaction when the schema builder can express it.

Model: `src/models/tenant.rs`, with `TenantPolicy` and `TenantFactory` in that file. `#[model(table = "tenants")]`. The factory flag `is_primary` marks the primary organization. Models that store `tenant_id` expose `query_for_current()` in the same file as their policy and factory. The organization row itself has no `tenant_id`.

State:

- **Active**: `suspended_at` is null. Resolution may select it. The switcher includes it when the user holds a role there.
- **Suspended**: `suspended_at` is set. Resolution leaves the context empty, the same outcome as an unknown host, and the response does not confirm a customer. The row is omitted from the switcher. An owner close also removes that tenant's role assignments and pending invitations. An operator suspend sets `suspended_at` and leaves existing assignments in place. A super admin may reactivate, which clears `suspended_at` and dispatches `TenantReactivated`. Reactivation does not recreate memberships or invitations that the close already removed. People who still hold a role can work in the organization again.
- **Force-deleted**: row removed. Allowed for a super admin when `is_primary` is false. Dispatches `TenantDeleted`. Database foreign keys remove invitations and team assignments.

Creating dispatches `TenantCreated`. The creating path fills `slug` from `name` when the slug is blank and inserts the owner assignment in the same transaction. Suspending, closing, or deleting the `is_primary` row fails before a row change.

The primary tenant is seeded with `is_primary` true, the application name, slug `primary`, and the host from the application URL. Customer organizations are inserted afterward with `is_primary` false. Their ids are whatever the database assigns.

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

Acceptance assigns the Spatie role named `role_name` for `tenant_id` and sets `accepted_at` in the same transaction. An email that already holds a role in that tenant does not gain a second assignment. The response tells them they already belong. The queued message names this organization and the inviter.

## Tenant-owned tables added later

The migration that creates a later tenant-owned table declares `tenant_id` as a big integer, not null, indexed, with a foreign key to `tenants.id` and cascade delete. There is no follow-up command that adds the column to an existing table.

Every model stored in such a table is tenant-owned: `query_for_current()` sits beside that model's policy and factory, creates copy the context tenant id, and the policy returns 404 when `tenant_id` is not the context tenant. `users` has no `tenant_id`. The `tenants` table is the organization list. The super-admin index queries it directly.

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
| `tenant_id` | Tenant the request is working in. Absent when no tenant is resolved, including an unknown host and the host of an unavailable organization. |
| `tenant_host_primary` | True when the request host is the marked primary organization's domain. Super-admin routes read this value. The switcher may still set `tenant_id` to a customer. |
| `tenant_scope` | `enforce` once any tenant exists, or `off` while `tenants` is empty. |

Resolution cache entries live in the application cache under the prefix `tenant_resolution:`. Production uses the database store. A change to `slug`, `domain`, `suspended_at`, or `is_primary` forgets the affected keys.

Session key `current_tenant_id` remembers the switcher choice on the primary host. It is not a substitute for a role assignment.
