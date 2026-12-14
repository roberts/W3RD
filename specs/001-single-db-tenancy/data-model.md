# Data Model: Single-Database Multi-Tenancy

Schema adapted from [roberts/laravel-singledb-tenancy](https://github.com/roberts/laravel-singledb-tenancy) and from `spatie_permission::migrate` in [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust) 0.1.4 with teams enabled. Types are Laravel for Rust schema types on Postgres. `table.id()` is an auto-incrementing big integer primary key. The application models use `u64` for those ids, matching `User`.

Migrations are forward-only and live in `database/migrations/`. Permission tables are created by `spatie_permission::migrate`, which reads `PERMISSION_TEAMS`. A following migration adds foreign keys from the team columns to `teams.id`. Do not hand-write the five permission tables. `teams` and `clients` are application tables.

Application removal is a soft delete. `soft_deletes()` adds `deleted_at`. The row stays, ordinary queries omit it, and nothing in this application erases a stored row. A foreign key's database `ON DELETE` clause is not the application's delete. Suspension uses `suspended_at` and is not a soft delete.

## tenants

PHP source: README migration in `laravel-singledb-tenancy` (`Schema::create('tenants', ...)`).

| Column | Rust schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | Primary key. The database assigns it. Application code identifies the primary clan with `is_primary`. |
| `name` | `string` | no | Display name. Duplicates across tenants are allowed. |
| `slug` | `string` unique | no | Spec "short name". Generated from `name` when omitted. The creator must supply a new slug when it is taken. Route key. |
| `domain` | `string` unique | yes | Full host, such as `acme.example.com` or `acme.com`. Lookup key for resolution. Empty means the tenant is reached through the primary host and the switcher. |
| `is_primary` | `boolean`, default false | no | Exactly one row is true. That row is the primary clan. The seed sets it through the factory flag. |
| `clan_type` | Postgres enum `clan_type` | no | `team` or `founded`. Default `team`. A person creating a clan stores `team`. A founding join stores `founded`. The primary seed stores `team`. The value is not changed afterward. |
| `source_client_id` | `foreign_id` to `clients.id` | yes | Set only when `clan_type` is `founded`. The client whose application created this clan. Null on a team clan. `ON DELETE RESTRICT` so a source client cannot disappear while the founded clan remains. |
| `founded_by_user_id` | `foreign_id` to `users.id` | yes | Set only when `clan_type` is `founded`, and it is the owner created with the clan. Null on a team clan. Unique together with `source_client_id`. |
| `created_at` | `timestamps()` | no | |
| `updated_at` | `timestamps()` | no | |
| `suspended_at` | `timestamp` nullable | yes | Null means active. Set means unavailable. This is suspension, not a soft delete. |

Indexes: unique `slug`, unique `domain`. At most one `is_primary = true` row. After the primary seed, exactly one row is true. Enforce that in the seed and in any later change that moves the mark, inside the same transaction as the write. A partial unique index may back the transaction when the schema builder can express it.

Model: `src/models/tenant.rs`, with `TenantPolicy` and `TenantFactory` in that file. `#[model(table = "tenants")]`. The factory flag `is_primary` marks the primary clan. Models that store `tenant_id` expose `query_for_current()` in the same file as their policy and factory. The clan row itself has no `tenant_id`.

State:

- **Active**: `suspended_at` is null. Resolution may select it. The switcher includes it when the user holds a role there.
- **Suspended**: `suspended_at` is set. Resolution leaves the context empty, the same outcome as an unknown host, and the response does not confirm a customer. The row is omitted from the switcher. An owner close also removes that tenant's role assignments and pending invitations. An operator suspend sets `suspended_at` and leaves existing assignments in place. A super admin may reactivate, which clears `suspended_at` and dispatches `TenantReactivated`. Reactivation does not recreate memberships or invitations that the close already removed. People who still hold a role can work in the clan again.
- **Soft-deleted**: `deleted_at` is set and the row stays. Allowed for a super admin when `is_primary` is false. Dispatches `TenantDeleted`. Ordinary queries omit the row. Related invitations and team assignments are soft-deleted with it and stay stored.

Creating dispatches `TenantCreated`. The creating path fills `slug` from `name` when the slug is blank, inserts the clan team, and inserts the owner assignment on that team in the same transaction. Suspending, closing, or soft-deleting the `is_primary` row fails before a row change.

The primary tenant is seeded with `is_primary` true, the application name, slug `primary`, and the host from the application URL. The same transaction inserts that clan's team. Customer clans are inserted afterward with `is_primary` false, each with its own clan team. Their ids are whatever the database assigns.

## clients

A customer inside one clan. Spec 001 FR-028 through FR-032.

| Column | Rust schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | Primary key. Not a Spatie team id. |
| `tenant_id` | `foreign_id` to `tenants.id`, on delete cascade; application removal is a soft delete and keeps the row | no | The clan that owns this client. |
| `name` | `string` | no | Display name. Duplicates inside a clan are allowed. |
| `slug` | `string` | no | Short name. Unique together with `tenant_id`. |
| `client_type` | Postgres enum `client_type` | no | `intern` or `founding`. Default `intern`. The clan owner sets it. Approval copies it onto the application. |
| `suspended_at` | `timestamp` nullable | yes | Null means open. Set when the client is closed. |
| `created_at` | `timestamps()` | no | |
| `updated_at` | `timestamps()` | no | |

Unique (`tenant_id`, `slug`). Index `tenant_id`.

Model: `src/models/client.rs`, with policy and factory in that file. Creating a client inserts this row and its `teams` row in one transaction. Closing sets `suspended_at` and soft-deletes that client team's role assignments, direct permission grants, and pending invitations. Those rows stay stored. The clan team is left in place.

## teams

The Spatie team. One row per clan and one row per client. `model_has_roles.team_id`, `model_has_permissions.team_id`, and `roles.team_id` reference `teams.id`.

| Column | Rust schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | The value passed to `for_team`. |
| `tenant_id` | `foreign_id` to `tenants.id`, on delete cascade; application removal is a soft delete and keeps the row | no | The clan this team belongs to. |
| `client_id` | `foreign_id` to `clients.id`, on delete cascade; application removal is a soft delete and keeps the row | yes | Null is the clan team. Set is that client's team. |
| `created_at` | `timestamps()` | no | |
| `updated_at` | `timestamps()` | no | |

One clan team per tenant: unique `tenant_id` where `client_id` is null. One team per client: unique `client_id` where it is not null. A client team's `tenant_id` matches that client's `tenant_id`.

Clan creation inserts the clan team in the same transaction as the tenant and the `owner` assignment. Client creation inserts the client team in the same transaction as the client and assigns no role. Deleting a tenant cascades its teams. Deleting a client cascades its team.

## users

Existing table and model. Unchanged columns. No `tenant_id`. A person is global (spec FR-007).

Adaptation: set the model morph to `user` so Spatie stores `model_type = 'user'`.

```rust
#[model(table = "users", morph = "user")]
#[derive(Authenticatable)]
pub struct User { /* existing fields */ }
```

`password` and `remember_token` stay `#[serde(skip)]`.

Application removal of a user is a soft delete and keeps the user row. The permission provider's `Deleted<User>` listener removes that morph's assignments only when a user row is actually removed, which this application does not do.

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

- `clan.view`
- `clan.update`
- `clan.close`
- `membership.view`
- `membership.invite`
- `membership.remove`
- `membership.promote`
- `invitation.view`
- `invitation.revoke`
- `client.view`
- `client.update`
- `client.close`
- `client-membership.view`
- `client-membership.invite`
- `client-membership.remove`
- `client-membership.promote`
- `application.view`
- `application.approve`
- `comment.view`
- `comment.create`
- `tenant.manage`

`tenant.manage` is the super-admin tenant-administration ability. It is not given to `owner` or `member`.

### roles

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | big integer, auto-increment, primary | no | |
| `name` | string | no | `owner`, `member`, `intern`, `client-owner`, or `client-member`. |
| `guard_name` | string | no | `web`. |
| `team_id` | big integer | yes | Null means a global role, visible in every tenant. A non-null value is a role that exists only for that tenant. This plan seeds global roles only. |
| `created_at` | timestamp | yes | |
| `updated_at` | timestamp | yes | |

Indexes from the crate: index on `team_id`; unique (`team_id`, `name`, `guard_name`).

Follow-up migration: nullable foreign key `team_id` references `teams.id`, null on a database delete. Application removal is a soft delete and keeps the row. Global rows stay valid because the column is null.

### role_has_permissions

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `permission_id` | big integer | no | FK to `permissions.id`, on delete cascade; application removal is a soft delete and keeps the row. |
| `role_id` | big integer | no | FK to `roles.id`, on delete cascade; application removal is a soft delete and keeps the row. |

Primary key: (`permission_id`, `role_id`). No `guard_name` and no `team_id` on this pivot. The guard and team come from the role and permission rows.

Seed:

- `owner` receives every permission except `tenant.manage`. On the clan team, client and application permissions cover every client in that clan.
- `member` receives `clan.view`, `membership.view`, `client.view`, `application.view`, `comment.view`, and `comment.create`.
- `intern` receives `clan.view`, `comment.view`, and `comment.create`. Policy also lets an intern read an application whose joined user is themselves. `intern` does not receive `client.view` or `application.view`.
- `client-owner` receives the `client.*`, `client-membership.*`, `invitation.view`, `invitation.revoke`, `application.view`, and `application.approve` permissions. Policy limits those invitation permissions to that client.
- `client-member` receives `client.view` and `application.view`.

### model_has_roles

This pivot is the membership. One row means the user holds that role on that team. A user may hold one clan-team row and one row on each client team. An approved application with `client_type = intern` assigns `intern` on the clan team unless that user already holds `owner` or `member` there. `sync_roles` must not replace `owner` or `member` with `intern`. An approved application with `client_type = founding` inserts a `founded` tenant, its clan team, and `owner` for `founded_by_user_id`, and does not assign a role on the source clan. Accepting an invitation assigns the invitation's `role_name` on the invitation's team. A join leaves the current tenant unchanged when the user is already working in one.

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `team_id` | big integer | no | `teams.id`. Required by the crate when teams are on. |
| `role_id` | big integer | no | FK to `roles.id`, on delete cascade; application removal is a soft delete and keeps the row. |
| `model_id` | big integer | no | `users.id`. |
| `model_type` | string | no | `user`. |

Primary key: (`team_id`, `role_id`, `model_id`, `model_type`).

Index: (`model_id`, `model_type`). Index: (`team_id`).

Follow-up migration: `team_id` references `teams.id` and cascades on a database delete. Application removal is a soft delete and keeps the row.

Application rule, enforced in the membership action: a `(team_id, model_id, model_type)` triple has at most one row. `sync_roles` replaces the previous level on that team. The last `owner` row on a clan team cannot be soft-deleted or swapped to `member`. A client team may have zero `client-owner` rows.

### model_has_permissions

Same shape as `model_has_roles`, with `permission_id` instead of `role_id`. Primary key: (`team_id`, `permission_id`, `model_id`, `model_type`). Foreign keys cascade. `team_id` references `teams.id`.

`application.approve` is granted here on the clan team or on one client team. Other registered levels do not need a row here. A direct grant never bypasses the last clan-owner rule and never widens a client grant to another client.

## invitations

W3RD table. Tenant-owned. Not part of either package.

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | |
| `tenant_id` | `foreign_id` to `tenants.id`, on delete cascade; application removal is a soft delete and keeps the row | no | Set from the current tenant. |
| `client_id` | `foreign_id` to `clients.id`, on delete cascade; application removal is a soft delete and keeps the row | yes | Null invites onto the clan team. Set invites onto that client's team. The client must belong to `tenant_id`. |
| `email` | string | no | Stored in a normalized form the application uses for user emails. |
| `role_name` | string | no | `member` or `intern` when `client_id` is null. `client-owner` or `client-member` when `client_id` is set. |
| `invited_by` | `foreign_id` to `users.id` | no | The owner who sent it. Restrict on a database delete, or set null only if the product later allows owners to be removed while invites remain. First version: restrict on a database delete. Application removal is a soft delete, and the close action soft-deletes invitations. The rows stay stored. |
| `expires_at` | timestamp | no | `laravel::now()` plus 7 days at insert. |
| `revoked_at` | timestamp | yes | Set when the owner revokes. |
| `accepted_at` | timestamp | yes | Set when acceptance assigns the role. |
| `created_at` | timestamps | no | |
| `updated_at` | timestamps | no | |

Index: (`tenant_id`, `client_id`, `email`).

Pending means `accepted_at` is null, `revoked_at` is null, and `expires_at` is in the future. A second pending row for the same tenant, client (including a null client), and email is refused in a transaction. A unique index cannot express expiry, so the transaction is the rule. After revoke or expiry, a new row is inserted with a new seven-day `expires_at`.

Acceptance assigns the Spatie role named `role_name` on the clan team or the client team and sets `accepted_at` in the same transaction. An email that already holds a role on that same team does not gain a second assignment. The response tells them they already belong. The queued message names this clan and the inviter, and names the client when `client_id` is set.

## Tenant-owned tables added later

The migration that creates a later tenant-owned table declares `tenant_id` as a big integer, not null, indexed, with a foreign key to `tenants.id` and on delete cascade; application removal is a soft delete and keeps the row. A table kept for one client also declares `client_id`, not null, indexed, with a foreign key to `clients.id` and on delete cascade; application removal is a soft delete and keeps the row. There is no follow-up command that adds the column to an existing table.

Every model stored in such a table is tenant-owned: `query_for_current()` sits beside that model's policy and factory, creates copy the context tenant id, and the policy returns 404 when `tenant_id` is not the context tenant. Client-owned rows also return 404 when the caller is an intern, or has no clan role and no role on that `client_id`, except an application row whose joined user is that intern. The body omits the other client's name. `users` has no `tenant_id`. The `tenants` table is the clan list. The super-admin index queries it directly.

The applications migration from spec 002 includes `client_type_at_approval`, a nullable copy of `client_type` set when the application is approved, and `founded_tenant_id`, a nullable foreign key set when a founding join creates the clan. The join reads `client_type_at_approval`, not the client's current `client_type`.

## Relationships

- `Tenant` has many `Client` rows and one clan `Team` (`client_id` null).
- `Client` belongs to `Tenant` and has one `Team`.
- `Team` belongs to `Tenant` and optionally belongs to `Client`.
- `Tenant` has many `Invitation` rows. `Client` has many of those rows where `client_id` is set.
- `Tenant` has many users through `model_has_roles` joined to that tenant's teams. The user's clans are the distinct `teams.tenant_id` values for active tenants where they hold a role.
- `Invitation` belongs to `Tenant`, optionally belongs to `Client`, and belongs to the inviting `User`.
- `User` has many role assignments.
- `Role` belongs to many `Permission` through `role_has_permissions`.

Eager-load these with `.with(...)`. Laravel for Rust does not lazy-load relationships.

## Context values

Stored with `laravel::context` for the current request, command, or job. Queued jobs dispatched inside a request inherit them.

| Key | Meaning |
| --- | --- |
| `tenant_id` | Tenant the request is working in. Absent when no tenant is resolved, including an unknown host and the host of an unavailable clan. |
| `client_id` | Client the request is focused on. Absent when a clan-level member has not focused a client. Set when the person holds only client roles. |
| `tenant_host_primary` | True when the request host is the marked primary clan's domain. Super-admin routes read this value. The switcher may still set `tenant_id` to a customer. |
| `tenant_scope` | `enforce` once any tenant exists, or `off` while `tenants` is empty. |

Resolution cache entries live in the application cache under the prefix `tenant_resolution:`. Production uses the database store. A change to `slug`, `domain`, `suspended_at`, or `is_primary` forgets the affected keys.

Session key `current_tenant_id` remembers the switcher choice on the primary host. Session key `current_client_id` remembers the focused client inside that clan. Neither key is a substitute for a role assignment. Switching clans clears a `current_client_id` that belongs to the previous clan.
