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

`migrate` selects the teams schema from `PermissionConfig`. The next migration adds foreign keys from `roles.team_id`, `model_has_roles.team_id`, and `model_has_permissions.team_id` to `tenants.id`.

## How a level is checked

Build the subject only after the application has chosen the current tenant. The package does not verify that the user belongs there. Membership is the existence of the assignment the check is about to read.

```rust
let registrar = laravel::resolve::<spatie_permission::Registrar<spatie_permission::TeamRole>>().await?;
let user = registrar.user(
    spatie_permission::Subject::for_model(&account, "web").for_team(tenant_id)?,
)?;
user.has_role("owner").await?;
user.has_permission_to("membership.invite").await?;
```

`HasRoles` on `User` uses the default guard and no team. Do not use those helpers for organization checks. Handlers and policies call `Registrar<TeamRole>` with `.for_team(current_tenant_id)`.

Route middleware, when the route's tenant is already validated by `resolve_tenant` and a membership lookup:

```rust
PermissionMiddleware::<User, TeamRole>::new(
    registrar,
    MiddlewareKind::Permission,
    ["membership.invite"],
)
.team(tenant_id)
```

Empty middleware name lists deny. Authenticated denial is 403. A cross-tenant record still 404s in the policy before this middleware matters.

Policies live on the model file. `TenantPolicy::before`, or `Registrar::before`, returns an allow only when the user email equals `TENANCY_SUPER_ADMIN_EMAIL`, the ability is `tenant.manage`, and `tenant_host_primary` is set. Organization and membership abilities fall through to the team role, including when this email is switched into a customer organization. There is no second membership table.

Assign and change levels with the registrar, inside the same transaction as the tenant or invitation write:

- Create organization: `assign_role("owner")` for the new `team_id`.
- Accept invitation: `sync_roles` to the invitation `role_name`.
- Promote or demote: `sync_roles` to the target level after the last-owner check.
- Remove, leave, or close: delete that team's assignments for the affected users.

`permission:assign-role writer 42 web --team-id=17` is the operator form of the same write. The id is `users.id`.

## Level matrix

| Ability | Owner | Member | Super admin email |
| --- | --- | --- | --- |
| `organization.view` | yes | yes | only with a role in that tenant |
| `organization.update` | yes | no | only with a role in that tenant |
| `organization.close` | yes, except the `is_primary` row | no | no, unless they also hold `owner` there |
| `membership.view` | yes | yes | only with a role in that tenant |
| `membership.invite` | yes | no | only with a role in that tenant |
| `membership.remove` | yes | no | only with a role in that tenant |
| `membership.promote` | yes | no | only with a role in that tenant |
| `invitation.view` | yes | no | only with a role in that tenant |
| `invitation.revoke` | yes | no | only with a role in that tenant |
| `tenant.manage` | no | no | yes, and only when the request host is the marked primary organization |

Closing, removing, and demoting still run the last-owner check after the permission check. A permission grant does not allow the last owner to leave.

## Seeding

A seeder, run after migrate, creates the permissions and the two global roles (`create_role(name, "web", None)`) and attaches the permissions in the matrix. The seeder is idempotent: creating an existing name is a no-op or a caught unique violation followed by the existing row. The primary tenant is created with the factory flag `is_primary`. The seed does not assign `owner` to a customer user and does not assume the primary row's id. The configured super-admin user, when that email already exists, receives no customer role from this seed. `sync_roles` is how a person keeps a single level in one organization.
