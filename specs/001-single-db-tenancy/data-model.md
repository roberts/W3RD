# Data Model: Single-Database Multi-Tenancy

Spec 003, still Draft, replaces the team role `owner` with `director` and replaces nullable `founded_by_user_id` with required `chairman_id` on every team, including ordinary teams and the primary team W3RD frens (`w3rd-frens`). It adds nullable `cmo_id`. The unique pair becomes a partial index on `(chairman_id, source_tenant_id)` where `deleted_at` is null. There is no later migration `000019`. Nothing in spec 003 is shipped, so those changes edit the existing create migrations. The column notes below record the spec 001 shape and name the spec 003 replacement. Implementers of spec 003 must not treat the nullable founded-only rule as the schema to build. The second farm host is `fee.farm`.

Schema for [spec.md](spec.md). Types are Laravel for Rust schema types on Postgres. `table.id()` is an auto-incrementing big integer primary key. `User.id` is `u64`. Team, tenant, invitation, and team-record ids are `i64`.

Migrations are forward-only and live in `database/migrations/`. Permission tables are created by `spatie_permission::migrate`, which reads `PERMISSION_TEAMS`. A following migration adds foreign keys from the team columns to `teams.id`. Do not hand-write the five permission tables. `teams` and `tenants` are the application tables. There is no second table beside `tenants` and no second team row per tenant.

`teams.id` is the product team and the Spatie team. `model_has_roles.team_id` references `teams.id`. A tenant belongs to exactly one team through `tenants.team_id`. A team has many tenants. A new team has none until an owner of the admin team approves each one.

Application removal is a soft delete. `soft_deletes()` adds `deleted_at`. The row stays, ordinary queries omit it, and nothing in this application erases a stored row. A foreign key's database `ON DELETE` clause is not the application's delete. Making a team unavailable uses `teams.suspended_at` and is not a soft delete. Closing a team or a tenant sets `deleted_at`.

Closed sets follow constitution principle IX. Each is a Rust enum deriving `Enum`, stored in a `string` column under its Serde name. The migration does not list the names again and does not add a Postgres enum type.

| Enum | File | Column | Stored names |
| --- | --- | --- | --- |
| `TeamType` | `src/models/team.rs` | `teams.team_type` | `ordinary`, `founded` |
| `TenantType` | `src/support/tenancy.rs` | `tenants.tenant_type` | `member`, `founding` |
| `InvitationRole` | `src/models/invitation.rs` | `invitations.role_name` | `member`, `intern` |
| `TeamRoleName` | `src/models/team.rs` | Spatie `roles.name`, written by this application | `owner`, `member`, `intern`. Spec 003 stores `director` in place of `owner`. |

`TenantType` is shared with spec 002, which copies it onto an application at approval. `TeamRoleName` is the name this application passes when it seeds a role or assigns one. The package column stays text because the package creates it. `#[serde(rename_all = "snake_case")]` on each enum.

## teams

The privacy boundary and the Spatie team. One row per team. Spec 001 FR-001, FR-018, FR-022, FR-025, FR-026, and FR-033.

| Column | Rust schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | Primary key. This is the value stored in Spatie `team_id`. |
| `name` | `string` | no | Display name. Duplicates across teams are allowed. |
| `slug` | `string` unique | no | Short name. Unique across the product. The creator supplies a new slug when it is taken. |
| `address` | `string` unique | yes | The CRM admin address on W3RD.io. It does not choose the working team. Null until an owner sets it. |
| `team_type` | `string` | no | Model field `TeamType`. Default stored text `ordinary`. A person creating a team stores `ordinary`. A founding join stores `founded`. Setup stores `ordinary` on the primary team. The value is not changed afterward. |
| `is_primary` | `boolean`, default false | no | Exactly one row is true. That row is the primary team, and it is the admin team. Setup sets it. A team a person creates stays false. |
| `suspended_at` | `timestamp` | yes | Null means available. Set means the operator has paused the team. This is not a soft delete. Clearing it does not clear `deleted_at`. |
| `deleted_at` | `soft_deletes()` | yes | Set when an owner closes the team. The row stays. The primary team cannot be closed. |
| `founded_by_user_id` | `foreign_id` to `users.id` | yes | Spec 001 sets this only when `team_type` is `founded`, and leaves it null on an ordinary team. Spec 003 removes the column. Required `chairman_id` replaces it on every team. |
| `source_tenant_id` | `foreign_id` to `tenants.id` | yes | Added after `tenants` exists. Set only when `team_type` is `founded`. The tenant whose application created this team. Spec 001 makes it unique together with `founded_by_user_id`. Spec 003 keeps the column and uses a partial unique index on `(chairman_id, source_tenant_id)` where `deleted_at` is null. Restrict on a database delete. Application close keeps the row. There is no later migration `000019`. |
| `created_at`, `updated_at` | `timestamps()` | no | |

Indexes: unique `slug`, unique `address`, and a partial unique index `teams_one_primary` on `is_primary` where that column is true. There is no `tenant_id` on this table.

Model: `src/models/team.rs`, with `TeamPolicy` and `TeamFactory` in that file. `#[model(table = "teams")]`. The factory flag `is_primary` marks the primary team. Team-owned models expose `query_for_current()` beside their policy and factory and filter on the working `team_id`.

State:

- **Open**: `deleted_at` is null and `suspended_at` is null. The switcher includes it when the user holds a role there.
- **Unavailable**: `suspended_at` is set and `deleted_at` is null. Memberships and invitations stay. The team cannot be the working team. The same people can work in it again when `suspended_at` is cleared. Public forms for its tenants stop.
- **Closed**: `deleted_at` is set. The row stays. Pending invitations are soft-deleted with it. The team leaves the working switcher. Its owner can still see that it existed and see the records it kept. Clearing `suspended_at` does not clear `deleted_at`. The primary team cannot enter this state.

Creating a team inserts this row and the `owner` assignment on `teams.id` in one transaction, and inserts no tenant. Setup creates the primary team the same way, with `is_primary` true and no tenants. Suspending or closing the `is_primary` row fails before a row change.

## tenants

A tenant belongs to exactly one team. Spec 001 FR-028 through FR-034. Many tenants may belong to one team. Each tenant has at most one bare domain.

| Column | Rust schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | Primary key. Not a Spatie team id. |
| `team_id` | `foreign_id` to `teams.id` | no | The one team this tenant belongs to. Restrict on a database delete. Application close keeps the row. |
| `name` | `string` | no | Display name. This is the name visitors see. Duplicates inside a team are allowed. |
| `slug` | `string` | no | Short name. Unique together with `team_id`. |
| `tenant_type` | `string` | no | Model field `TenantType`. Default stored text `member`. The team owner sets it after the tenant exists. Approval copies it onto the application. A later project type is reserved and is not stored by this feature. |
| `domain` | `string` unique | yes | One bare hostname, such as `drewroberts.com`. Lowercase. No scheme, no path, and no `www` prefix. Null until the team owner sets it. A unique index allows many nulls. This is not `teams.address`. |
| `github_repo` | `string` | yes | The site codebase as `owner/name`, such as `drewroberts/website`. A pasted `https://github.com/drewroberts/website` is stored as that slug. Null until the owner sets it. |
| `step_one_choices` | `json` | yes | Choices for step 1 of the public form. Spec 002 defines how they are used. |
| `step_two_choices` | `json` | yes | Choices for step 2 of the public form. Spec 002 defines how they are used. |
| `deleted_at` | `soft_deletes()` | yes | Set when the team owner closes the tenant. The row stays. There is no `suspended_at` on a tenant. |
| `created_at`, `updated_at` | `timestamps()` | no | |

Unique (`team_id`, `slug`). Unique `domain`. Index `team_id`.

Model: `src/models/tenant.rs`, with policy and factory in that file. An owner of the admin team approves a tenant onto an existing team. That approval inserts this row only. It does not insert a role and it does not insert a second team. A team owner, a member, and an intern cannot insert a tenant. Repeating the approval adds another tenant to the same team. Closing sets `deleted_at` and leaves the team, its memberships, and its other tenants in place.

A tenant is open while `deleted_at` is null. Closing it stops that tenant's public form. The team's `deleted_at` or `suspended_at` stops every tenant of that team.

## users

Existing table and model. No `team_id` and no `tenant_id`. A person is global (spec FR-007).

Adaptation: set the model morph to `user` so Spatie stores `model_type = 'user'`. Add `provider` and `provider_id`, unique together, for the X identity. Leave `password` in place. A stored password is never accepted as a sign-in.

```rust
#[model(table = "users", morph = "user")]
#[derive(Authenticatable)]
pub struct User { /* existing fields, plus provider and provider_id */ }
```

`password` and `remember_token` stay `#[serde(skip)]`.

This feature does not remove user rows. The permission provider's `Deleted<User>` listener removes that morph's assignments only when a user row is actually removed, which this application does not do.

## Permission tables

Created by `spatie_permission::migrate` when `PermissionConfig.teams` is true. Column layout matches the crate's `TeamRole` schema. Enable teams in application config before this migration runs. A fresh database does not use `permission:setup-teams`.

### permissions

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | big integer, auto-increment, primary | no | Crate uses `i64` keys. |
| `name` | string | no | Ability name. Unique together with `guard_name`. |
| `guard_name` | string | no | Namespace. This app uses `web`. It is not the session guard. |
| `created_at` | timestamp | yes | Added by the built-in model. |
| `updated_at` | timestamp | yes | |

Unique index: (`name`, `guard_name`).

Seeded names, all guard `web`:

- `team.view`
- `team.update`
- `team.close`
- `tenant.view`
- `tenant.update`
- `tenant.close`
- `record.create`
- `record.update`
- `membership.view`
- `membership.invite`
- `membership.remove`
- `membership.promote`
- `invitation.view`
- `invitation.revoke`
- `application.view`
- `application.approve`
- `comment.view`
- `comment.create`
- `team.manage`

`team.manage` is the operator ability. It is not given to `owner`, `member`, or `intern`. The operator check lives in `authorize_operator` and allows the configured operator email on the CRM host. `Registrar::before` returns `None` on every check. That callback receives only the subject, so it cannot grant `team.manage` alone. Returning `Some(true)` would allow every permission.

### roles

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | big integer, auto-increment, primary | no | |
| `name` | string | no | Package column. This application writes `TeamRoleName`: `owner`, `member`, or `intern`. |
| `guard_name` | string | no | `web`. |
| `team_id` | big integer | yes | Null means a global role. This feature seeds global roles only. A non-null value would be a role that exists only for that team, which this feature does not create. |
| `created_at` | timestamp | yes | |
| `updated_at` | timestamp | yes | |

Indexes from the crate: index on `team_id`; unique (`team_id`, `name`, `guard_name`).

Follow-up migration: `team_id` references `teams.id`. Global rows stay valid because the column is null.

Seed:

- `owner` receives every permission except `team.manage`.
- `member` receives `team.view`, `tenant.view`, `record.create`, `record.update`, `membership.view`, `application.view`, `comment.view`, and `comment.create`.
- `intern` receives `team.view`, `tenant.view`, `application.view`, `comment.view`, and `comment.create`.

Any of those roles can view every tenant of the working team. The permission grid is the same on every team. This feature writes no per-person permission grants.

### role_has_permissions

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `permission_id` | big integer | no | FK to `permissions.id`. |
| `role_id` | big integer | no | FK to `roles.id`. |

Primary key: (`permission_id`, `role_id`). No `guard_name` and no `team_id` on this pivot. The guard and team come from the role and permission rows.

### model_has_roles

This pivot is the membership. One row means the user holds that role on that team. A person holds at most one role on a given team and may hold a role on many teams. There is no second membership list for tenants.

An approved member join assigns `member` on that tenant's team unless that user already holds `owner` or `member` there. An invitation assigns the offered `member` or `intern` and leaves an existing `owner` or `member` in place. A founding join inserts a `founded` team with no tenants and assigns `owner` for `founded_by_user_id`. It assigns no role on the source team. A join leaves the working team unchanged when the user is already working in one.

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `team_id` | big integer | no | `teams.id`. Required by the crate when teams are on. |
| `role_id` | big integer | no | FK to `roles.id`. |
| `model_id` | big integer | no | `users.id`. |
| `model_type` | string | no | `user`. |
| `deleted_at` | `timestamp` | yes | Added by the follow-up migration. Set when the membership ends. The row stays. Application checks treat a row with `deleted_at` set as ended even if the crate still returns the role. |

Primary key: (`team_id`, `role_id`, `model_id`, `model_type`).

Index: (`model_id`, `model_type`). Index: (`team_id`).

Follow-up migration: `team_id` references `teams.id`. Application close of a team does not set `deleted_at` on these rows. The team's own `deleted_at` ends ordinary work, and the owner can still see who belonged.

Application rule, enforced in the membership action: a `(team_id, model_id, model_type)` triple has at most one live row. The last `owner` row on a team cannot be ended or swapped to `member`.

### model_has_permissions

Same shape as `model_has_roles`, with `permission_id` instead of `role_id`, and without this feature's `deleted_at`. Primary key: (`team_id`, `permission_id`, `model_id`, `model_type`). `team_id` references `teams.id`.

This feature seeds no rows here. Approval belongs to the `owner` role. A direct grant is not used to give one person a permission the role does not have.

## invitations

W3RD table. Team-owned. Not part of either package.

| Column | Schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | |
| `team_id` | `foreign_id` to `teams.id` | no | The team that issued the invitation. |
| `email` | string | no | Stored in the normalized form the application uses for user emails. |
| `role_name` | `string` | no | Model field `InvitationRole`. Stored text `member` or `intern`. |
| `invited_by` | `foreign_id` to `users.id` | no | The owner who sent it. Restrict on a database delete. Application removal is a soft delete. |
| `expires_at` | timestamp | no | `laravel::now()` plus 7 days at insert. |
| `accepted_at` | timestamp | yes | Set when acceptance assigns the role. |
| `deleted_at` | `soft_deletes()` | yes | Set when the owner ends the invitation, or when the team is closed. The row stays. |
| `created_at`, `updated_at` | `timestamps()` | no | |

Index: (`team_id`, `email`).

Pending means `accepted_at` is null, `deleted_at` is null, and `expires_at` is in the future. One pending row per email and team is enforced in the invite transaction. After the invitation ends or expires, a new row is inserted with a new seven-day `expires_at`.

Acceptance assigns `role_name` on that `team_id` and sets `accepted_at` in the same transaction. An email that already holds `owner` or `member` on that team does not gain a second assignment, and the role they hold stays. The queued message names this team and the inviter.

## Team-owned tables added later

The migration that creates a later team-owned table declares `team_id` as a big integer, not null, indexed, with a foreign key to `teams.id`. A row kept for one tenant also declares `tenant_id`, nullable when the record can belong to the team itself, with a foreign key to `tenants.id`. The working-record table in this feature is that shape: `team_id` required, `tenant_id` nullable. There is no follow-up command that adds the column to an existing table. Application close keeps the row.

`query_for_current()` sits beside that model's policy and factory, creates copy the working `team_id`, and the policy returns 404 when `team_id` is not the working team. The body omits the other team's name. `users` has no `team_id`. The operator's team-administration list reads `teams` directly and withholds membership and tenant working records unless that operator already belongs to the team.

Spec 002 stores applications with `team_id` and `tenant_id`, and copies `tenant_type` onto the application at approval. The join reads that stored type, not the tenant's later `tenant_type`.

## Relationships

- `Team` has many `Tenant`.
- `Tenant` belongs to `Team`.
- `Team` has many `Invitation`.
- `Invitation` belongs to `Team` and belongs to the inviting `User`.
- A founded `Team` belongs to its source `Tenant` through `source_tenant_id` and to its founder `User` through `founded_by_user_id`. Spec 003 replaces that user column with required `chairman_id` and does not add `source_team_id`. The source team is derived.
- `Team` has many users through `model_has_roles` on `teams.id`.
- `User` has many role assignments.
- `Role` belongs to many `Permission` through `role_has_permissions`.

Eager-load these with `.with(...)`. Laravel for Rust does not lazy-load relationships.

## Context values

Stored with `laravel::context` for the current request, command, or job. Queued jobs dispatched inside a request inherit them.

| Key | Meaning |
| --- | --- |
| `team_id` | Team the request is working in. On the CRM host this is the remembered team when the person holds a role on that open team. Absent on a non-CRM host, including a request that names the primary team, and absent when no team is selected. |
| `team_scope` | `enforce` once any team exists, or `off` while `teams` is empty so setup can create the primary team. |

The signed-in CRM uses the remembered working team. `teams.address` does not select it. A public form does not read these keys. Spec 002 resolves the tenant by its bare domain and writes `team_id` from that tenant inside the action.

Session key `current_team_id` remembers the switcher choice on the CRM host. It is not a substitute for a role assignment.
