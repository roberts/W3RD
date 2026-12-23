# Contract: Team Roles

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


Import [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust) 0.1.5.

```toml
spatie-laravel-permission = { version = "0.1.5", default-features = false }
```

The locked crate is 0.1.5. Its `migrate` takes `&mut Transaction<'_>` and requires `laravel-rust` 0.3. The 0.1.4 signature takes `AnyTransaction`, which 0.3 removed.

The library name is `spatie_permission`. Register one provider for `User` and the crate's team role:

```rust
.with_providers(|providers| {
    providers.add(spatie_permission::service_provider::<User, spatie_permission::TeamRole>());
})
```

Enable teams in application config before that migration runs:

```rust
.with_config(|config, env| {
    let mut permissions = spatie_permission::config::PermissionConfig::from_env(env);
    permissions.teams = true;
    config.set(permissions);
})
```

`PERMISSION_GUARD` defaults to `web`. A fresh database does not call `permission:setup-teams`.

Migration, included by `laravel::db::migrations!`:

```rust
pub async fn migrate(tx: &mut laravel::db::Transaction<'_>) -> laravel::Result<()> {
    spatie_permission::migrate(tx).await
}
```

The following migration adds foreign keys from `roles.team_id`, `model_has_roles.team_id`, and `model_has_permissions.team_id` to `teams.id`, and adds nullable `deleted_at` on `model_has_roles`.

## How a role is checked

Handlers and policies call the helpers in `src/actions/tenancy.rs`. Those helpers read `model_has_roles` where `deleted_at` is null. The crate's `has_role` and `can` ignore `deleted_at`, so a membership this application has ended must not be treated as live.

`Registrar::before` is registered as:

```rust
Registrar::new(config)?.before(|_subject| async { Ok(None) })
```

The 0.1.5 callback receives the subject and returns `Option<bool>` for every permission check. It cannot see the permission name. `Some(true)` would allow every ability. `team.manage` is enforced by `authorize_operator`: the signed-in email equals `OPERATOR_EMAIL` and the request host is the CRM host. Anyone else receives 404.

This feature seeds no `model_has_permissions` rows. A person holds at most one live role on a team. `assign_role` sets `deleted_at` on the other live rows for that person and team, then restores or inserts the target role. It does not call the crate methods that hard-delete pivot rows.

Creating a team inserts the `teams` row and the owner assignment in one transaction. Accepting an invitation assigns the offered role and sets `accepted_at` in one transaction. An invitation or join that would assign `member` or `intern` leaves an existing `owner` or `member` in place. The last owner cannot leave, be removed, or be demoted.

## Role matrix

Checked on the working team's `teams.id`. The same permissions apply on every team.

| Ability | Owner | Member | Intern | Operator email on the CRM host |
| --- | --- | --- | --- | --- |
| `team.view` | yes | yes | yes | only with a role on that team |
| `team.update` | yes | no | no | only with a role that holds it |
| `team.close` | yes, except the primary team | no | no | only with a role that holds it |
| `tenant.view` | yes, every tenant | yes, every tenant | yes, every tenant | only with a role on that team |
| `tenant.update` | yes | no | no | only with a role that holds it |
| `tenant.close` | yes | no | no | only with a role that holds it |
| `record.create` | yes | yes | no | only with a role that holds it |
| `record.update` | yes | yes | no | only with a role that holds it |
| `membership.view` | yes | yes | no | only with a role that holds it |
| `membership.invite` | yes | no | no | only with a role that holds it |
| `membership.remove` | yes | no | no | only with a role that holds it |
| `membership.promote` | yes | no | no | only with a role that holds it |
| `invitation.view` | yes | no | no | only with a role that holds it |
| `invitation.revoke` | yes | no | no | only with a role that holds it |
| `application.view` | yes | yes | yes | only with a role on that team |
| `application.approve` | yes | no | no | only with a role that holds it |
| `comment.view` | yes | yes | yes | only with a role that holds it |
| `comment.create` | yes | yes | yes | only with a role that holds it |
| `team.manage` | no | no | no | yes, for the admin team-record and pause routes |

An owner of the primary team may approve a tenant onto another team. That path is `is_admin_owner`: CRM host plus a live owner role on the open primary team. It is not `team.manage`, and it does not require the operator email. A second owner of the primary team may approve. A member or intern of the primary team may not. The operator who owns the primary team uses this path. The operator does not gain owner or member abilities in a team they do not belong to, and cannot set a tenant domain there.

Closing, removing, and demoting an owner still run the last-owner check. The primary team refuses close and pause before a row change.

Role changes that are allowed: intern to member, member to owner, and owner to member while another owner remains. Any other change returns a field error.

## Seeding

`ensure_catalog` creates the permissions and the three global roles and attaches the matrix. It is idempotent. `ensure_setup` calls it, finds or creates the user for `OPERATOR_EMAIL`, and inserts the primary team `W3RD Admin` (`w3rd-admin`, `ordinary`, `is_primary`) with that user as owner when no primary team exists. The team has no tenants. A team a person creates never receives the primary mark.

Optional `OPERATOR_PROVIDER_ID` is stored on that user. The first X login matches the seeded row when the provider id was configured, or when the invitation-email link finds a row whose `provider_id` is still empty. Until one of those happens, the X identity is a different account from the seeded operator.
