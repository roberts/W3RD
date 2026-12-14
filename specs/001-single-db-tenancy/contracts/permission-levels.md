# Contract: Registered User Levels

Import [spatie/laravel-permission-rust](https://github.com/spatie/laravel-permission-rust) 0.1.4.

```toml
spatie-laravel-permission = "0.1.4"
```

The library name is `spatie_permission`. Register one provider for the real `User` model and the crate's teams role:

```rust
.with_providers(|providers| {
    providers.add(spatie_permission::service_provider::<User, spatie_permission::TeamRole>());
})
```

Environment before migrate:

```text
PERMISSION_TEAMS=true
PERMISSION_GUARD=web
PERMISSION_WILDCARD=false
PERMISSION_EVENTS=true
```

`PERMISSION_EVENTS=true` dispatches assignment events. Wildcard matching stays off so a level cannot imply abilities it was not given.

Migration, in its own file included by `laravel::db::migrations!`:

```rust
pub async fn migrate(tx: &mut laravel::db::AnyTransaction<'_>) -> laravel::Result<()> {
    spatie_permission::migrate(tx).await
}
```

`migrate` selects the teams schema from `PermissionConfig`. The next migration adds foreign keys from `roles.team_id`, `model_has_roles.team_id`, and `model_has_permissions.team_id` to `teams.id`. `teams.id` is not `tenants.id`. The clan team is the row with that `tenant_id` and a null `client_id`. A client team is the row whose `client_id` is set.

## How a level is checked

Build the subject only after the application has chosen the current tenant and, when the record is client-owned, the client. The package does not verify that the user belongs there, and it does not inherit a parent team. Membership is the existence of the assignment the check is about to read.

```rust
let registrar = laravel::resolve::<spatie_permission::Registrar<spatie_permission::TeamRole>>().await?;
let clan_user = registrar.user(
    spatie_permission::Subject::for_model(&account, "web").for_team(clan_team_id)?,
)?;
clan_user.has_role("owner").await?;
clan_user.has_permission_to("membership.invite").await?;

let client_user = registrar.user(
    spatie_permission::Subject::for_model(&account, "web").for_team(client_team_id)?,
)?;
client_user.has_permission_to("application.approve").await?;
```

A client-owned action is allowed when the clan team grants it (clan `owner` or `member`, for the permissions those roles hold) or the client team grants it. A clan grant covers every client in that clan. A client grant covers that client. `HasRoles` on `User` uses the default guard and no team. Do not use those helpers for these checks. Handlers and policies call `Registrar<TeamRole>` with `.for_team(clan_team_id)` or `.for_team(client_team_id)`.

Route middleware, when the route's tenant is already validated by `resolve_tenant` and a membership lookup:

```rust
PermissionMiddleware::<User, TeamRole>::new(
    registrar,
    MiddlewareKind::Permission,
    ["membership.invite"],
)
.team(clan_team_id)
```

Empty middleware name lists deny. Authenticated denial is 403. A cross-tenant record still 404s in the policy before this middleware matters.

Policies live on the model file. `TenantPolicy::before`, or `Registrar::before`, returns an allow only when the user email equals `TENANCY_SUPER_ADMIN_EMAIL`, the ability is `tenant.manage`, and `tenant_host_primary` is set. Clan and membership abilities fall through to the team role, including when this email is switched into a customer clan. There is no second membership table.

Assign and change levels with the registrar, inside the same transaction as the tenant or invitation write:

- Create clan: insert the clan team, then `assign_role("owner")` for that `teams.id`.
- Create client: insert the client team. Do not copy the clan owner's role onto it.
- Accept invitation: `sync_roles` to the invitation `role_name` on the clan team or the client team.
- Promote or demote: `sync_roles` to the target level on that team. The last clan `owner` cannot be removed. A client team may be left with no `client-owner`.
- Grant approval: `give_permission_to("application.approve")` on the clan team or one client team.
- Remove, leave, or close: soft-delete that team's assignments for the affected users. The rows stay stored. Closing a clan soft-deletes its clan team assignments and each client team's assignments.

`permission:assign-role writer 42 web --team-id=17` is the operator form of the same write. The id is `users.id`.

## Level matrix

`owner` and `member` are checked on the clan team and cover every client in that clan. `intern` is checked on the clan team and does not. Client columns are checked on that client team only. An intern may read an application they joined. That exception is policy, not `application.view`.

| Ability | Clan owner | Clan member | Intern | Client owner | Client member | Super admin email |
| --- | --- | --- | --- | --- | --- | --- |
| `clan.view` | yes | yes | yes | no | no | only with a role in that clan |
| `clan.update` | yes | no | no | no | no | only with a clan role there |
| `clan.close` | yes, except the `is_primary` row | no | no | no | no | no, unless they also hold `owner` there |
| `membership.view` | yes | yes | no | no | no | only with a clan role there |
| `membership.invite` | yes | no | no | no | no | only with a clan role there |
| `membership.remove` | yes | no | no | no | no | only with a clan role there |
| `membership.promote` | yes | no | no | no | no | only with a clan role there |
| `invitation.view` | yes | no | no | for that client | no | only with a role that holds it |
| `invitation.revoke` | yes | no | no | for that client | no | only with a role that holds it |
| `client.view` | every client | every client | no | that client | that client | only with a role that holds it |
| `client.update` | every client | no | no | that client | no | only with a role that holds it |
| `client.close` | every client | no | no | that client | no | only with a role that holds it |
| `client-membership.view` | every client | no | no | that client | no | only with a role that holds it |
| `client-membership.invite` | every client | no | no | that client | no | only with a role that holds it |
| `client-membership.remove` | every client | no | no | that client | no | only with a role that holds it |
| `client-membership.promote` | every client | no | no | that client | no | only with a role that holds it |
| `application.view` | every client | every client | own application only | that client | that client | only with a role that holds it |
| `application.approve` | every client | only when granted on the clan team | no | that client | only when granted on that client team | only with a role that holds it |
| `comment.view` | yes | yes | yes | no | no | only with a role that holds it |
| `comment.create` | yes | yes | yes | no | no | only with a role that holds it |
| `tenant.manage` | no | no | no | no | no | yes, and only when the request host is the marked primary clan |

Closing, removing, and demoting a clan owner still run the last-owner check after the permission check. A permission grant does not allow the last clan owner to leave. A client may have no client owner.

## Seeding

A seeder, run after migrate, creates the permissions and the five global roles (`create_role(name, "web", None)`) and attaches the permissions in the matrix. The primary tenant's `clan_type` is `team`. Assigning `intern` is refused by the action when that user already holds `owner` or `member` on the same clan team. The seeder is idempotent: creating an existing name is a no-op or a caught unique violation followed by the existing row. The primary tenant is created with the factory flag `is_primary`, and its clan team is inserted in that same transaction. The seed does not assign `owner` to a customer user and does not assume the primary row's id. The configured super-admin user, when that email already exists, receives no customer role from this seed. `sync_roles` is how a person keeps a single level on one team.
