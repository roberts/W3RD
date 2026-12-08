# Contract: HTTP Resources

Jinja templates under `resources/views/`. Handlers under `src/http/handlers/` return a full view or an HTMX fragment. Guest auth pages stay the framework auth pages. These routes sit in the `web` group behind `resolve_tenant`.

Cross-tenant and missing rows return 404. Permission denial inside the current tenant returns 403. Guests on an authenticated route follow the framework login redirect.

Every signed-in page receives the current tenant `{ id, name, slug }`, the user's level in that tenant (`owner`, `member`, or none), and the list of `{ id, name, slug }` for active tenants where the user holds a role. The list is how the switcher works on the primary host. The switcher posts with HTMX and swaps the page region that shows the current organization. Member lists elsewhere do not include each person's other tenants.

## Organizations

Resource `tenants`. Product copy says organization. The route key is `slug`.

| Action | Who | Result |
| --- | --- | --- |
| `index` | Signed-in user | Tenants where that user holds a role. Super admin on the primary host may open a separate admin index of every tenant. |
| `create` / `store` | Signed-in user | Inserts a customer tenant, assigns global role `owner` for that team, and sets `current_tenant_id` when the user was in none. Dispatches `TenantCreated`. Duplicate slug returns a validation error. |
| `show` | `organization.view` in the current tenant | Name, slug, and domain. |
| `edit` / `update` | `organization.update` | Changes `name`, `slug`, and `domain`. Slug and domain stay unique. Memberships stay on the same id. |
| `destroy` | `organization.close`, and the caller is not closing tenant id 1 | Sets `suspended_at`, deletes that team's role and direct permission assignments, deletes pending invitations, forgets `current_tenant_id` when it pointed here. Dispatches `TenantSuspended`. |

Switcher: `PUT` current tenant. Body is the target tenant id. The target must be active and the user must hold a role there. The session stores `current_tenant_id`. The next primary-host response shows only that tenant. Switching does not reveal the previous tenant's data.

Leave: `DELETE` the current user's assignment. Refused when that user is the last owner. Their earlier tenant-owned rows stay.

## Memberships

Resource `memberships`, nested under the current tenant. A membership is one `model_has_roles` row.

| Action | Who | Result |
| --- | --- | --- |
| `index` | `membership.view` | Name and email of users with a role in the current tenant, plus each user's level. Other tenants those users belong to are omitted. |
| `update` | `membership.promote` | `sync_roles` to `owner` or `member` for this team. Refused when the change would leave zero owners. |
| `destroy` | `membership.remove` | Deletes that user's assignment for this team. Refused for the last owner. The user's next request cannot read this tenant. |

## Invitations

| Action | Who | Result |
| --- | --- | --- |
| `index` | `invitation.view` | Pending invitations for the current tenant. |
| `store` | `membership.invite` | One pending invitation for the email. The response does not say whether the email already has an account. Body of the message names this tenant and the inviter only. |
| `destroy` | `invitation.revoke` | Sets `revoked_at`. |
| Accept `store` | The invited email, signed in or after creating an account | Assigns `role_name` for this tenant when the invitation is pending. Sets `accepted_at`. Keeps the current tenant when the user already has one. Otherwise sets `current_tenant_id` to this tenant. Expired, revoked, accepted, or suspended-tenant invitations fail. |

## Super-admin tenant administration

Routes use `resolve_tenant`, authentication, the super-admin email check, and `auth.primary`. Anyone else receives 404.

| Action | Result |
| --- | --- |
| List and show any tenant | Includes suspended rows |
| Suspend / reactivate | Sets or clears `suspended_at`. Reactivate dispatches `TenantReactivated` and does not restore assignments |
| Force delete | Refused for id 1. Other ids are deleted and dispatch `TenantDeleted` |

These screens use `for_all_tenants` for the tenant table itself. They do not list another tenant's invitations or future customer records unless the operator switches into a tenant where they hold a role.

## Events the UI does not call

`TenantResolved` fires from middleware. Listeners must tolerate running on every matched request. No listener in this feature may copy customer rows across tenants.
