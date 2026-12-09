# Contract: HTTP Resources

Jinja templates under `resources/views/`. The UI rules are `docs/frontend.md`. Handlers under `src/http/handlers/` return a full view or an HTMX fragment and call the functions in `src/actions/tenancy.rs`. Guest auth pages stay the framework auth pages. These routes sit in the `web` group, in `src/routes/web.rs`, behind `resolve_tenant`.

Cross-tenant and missing rows return 404, and the body does not include the other organization's name. That includes a URL naming an organization the caller belongs to while another organization is current. Permission denial inside the current tenant returns 403. Guests on an authenticated route follow the framework login redirect. An unknown host and the host of an unavailable organization never reach these handlers with a customer context.

Every signed-in page on a resolved tenant receives the current tenant `{ id, name, slug }`, the user's level in that tenant (`owner`, `member`, or none), and the list of `{ id, name, slug }` for active tenants where the user holds a role. Unavailable organizations are absent from that list. The list is how the switcher works on the primary host. The switcher posts with HTMX and swaps the page region that shows the current organization. The invitation list and the member list are HTMX swaps as well. The member list eager-loads each user, orders by a stable column, and does not include each person's other tenants.

## Organizations

Resource `tenants`. Product copy says organization. The route key is `slug`.

| Action | Who | Result |
| --- | --- | --- |
| `index` | Signed-in user | Tenants where that user holds a role. Super admin on the primary host may open a separate admin index of every tenant. |
| `create` / `store` | Signed-in user | In one transaction, inserts a customer tenant with `is_primary` false and assigns global role `owner` for that team. Sets `current_tenant_id` when the user was in none. Dispatches `TenantCreated`. Duplicate slug returns a validation error. |
| `show` | `organization.view` in the current tenant | Name, slug, and domain. |
| `edit` / `update` | `organization.update` | Changes `name`, `slug`, and `domain`. Slug and domain stay unique. Memberships stay on the same id. A slug or domain change forgets the affected resolution-cache keys. |
| `destroy` | `organization.close`, and the caller is not closing the `is_primary` row | In one transaction, sets `suspended_at`, deletes that team's role and direct permission assignments, and deletes pending invitations. Forgets `current_tenant_id` when it pointed here. Dispatches `TenantSuspended`. The organization disappears from the switcher, and its host resolves like an unknown host. |

Switcher: `PUT` current tenant. Body is the target tenant id. The target must be active and the user must hold a role there. The session stores `current_tenant_id`. The next primary-host response shows only that tenant. Switching does not reveal the previous tenant's data.

Leave: `DELETE` the current user's assignment. The action refuses when that user is the last owner. Their earlier tenant-owned rows stay. The same action is covered by a direct test.

## Memberships

Resource `memberships`, nested under the current tenant. A membership is one `model_has_roles` row.

| Action | Who | Result |
| --- | --- | --- |
| `index` | `membership.view` | Name and email of users with a role in the current tenant, plus each user's level. The query eager-loads the user and uses a stable `ORDER BY`. Other tenants those users belong to are omitted. |
| `update` | `membership.promote` | `sync_roles` to `owner` or `member` for this team. Refused when the change would leave zero owners. |
| `destroy` | `membership.remove` | Deletes that user's assignment for this team. Refused for the last owner. The user's next request cannot read this tenant. |

## Invitations

| Action | Who | Result |
| --- | --- | --- |
| `index` | `invitation.view` | Pending invitations for the current tenant. |
| `store` | `membership.invite` | One pending invitation for the email, with `expires_at` set to `laravel::now()` plus 7 days. Mail is queued. The HTTP response is the same whether the email already has an account. The message names this tenant and the inviter. |
| `destroy` | `invitation.revoke` | Sets `revoked_at`. |
| Accept `store` | The invited email, signed in or after creating an account | In one transaction, assigns `role_name` for this tenant when the invitation is pending and sets `accepted_at`. Keeps the current tenant when the user already has one. Otherwise sets `current_tenant_id` to this tenant. Expired, revoked, accepted, or unavailable-tenant invitations fail. Expiry is seven days, and tests move the clock with `app.travel`. |

## Super-admin tenant administration

Routes use `resolve_tenant`, authentication, the super-admin email check, and `auth.primary`. `auth.primary` allows the request when `tenant_host_primary` is set. Anyone else receives 404, and the body does not confirm that the operator actions exist. `Registrar::before` may allow only `tenant.manage` for this email on that host.

| Action | Result |
| --- | --- |
| List and show any tenant | Includes suspended rows. This query reads the `tenants` table. |
| Suspend / reactivate | Sets or clears `suspended_at` on a customer row. The primary row is refused. Suspend leaves existing role assignments in place and drops the organization from the switcher until reactivation. Reactivate dispatches `TenantReactivated` and does not recreate assignments an owner close already removed. |
| Force delete | Refused for the `is_primary` row. Other rows are deleted and dispatch `TenantDeleted` |

These screens do not list another tenant's invitations or future customer records unless the operator switches into a tenant where they hold a role.

## Events the UI does not call

`TenantResolved` fires from middleware. Listeners must tolerate running on every matched request. No listener in this feature may copy customer rows across tenants.
