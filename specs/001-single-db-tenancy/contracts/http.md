# Contract: HTTP Resources

Jinja templates under `resources/views/`. The UI rules are `docs/frontend.md`. Handlers under `src/http/handlers/` return a full view or an HTMX fragment and call the functions in `src/actions/tenancy.rs`. Guest auth pages stay the framework auth pages. These routes sit in the `web` group, in `src/routes/web.rs`, behind `resolve_tenant`.

Cross-tenant and missing rows return 404, and the body does not include the other clan's name. That includes a URL naming a clan the caller belongs to while another clan is current. Permission denial inside the current tenant returns 403. Guests on an authenticated route follow the framework login redirect. An unknown host and the host of an unavailable clan never reach these handlers with a customer context.

Every signed-in page on a resolved tenant receives the current tenant `{ id, name, slug }`, the user's clan level (`owner`, `member`, or none), the focused client when one is selected, and the list of `{ id, name, slug }` for active tenants where the user holds a clan role or a client role. Unavailable clans are absent from that list. The list is how the switcher works on the primary host. The switcher posts with HTMX and swaps the page region that shows the current clan. A client switcher lists the clients that person may see and posts the focused `client_id`. The invitation list and the member list are HTMX swaps as well. The member list eager-loads each user, orders by a stable column, and does not include each person's other tenants or, for a client-only member, other clients.

## Clans

Resource `tenants`. Product copy says clan. The route key is `slug`.

| Action | Who | Result |
| --- | --- | --- |
| `index` | Signed-in user | Tenants where that user holds a clan role or a client role. Super admin on the primary host may open a separate admin index of every tenant. |
| `create` / `store` | Signed-in user | In one transaction, inserts a customer tenant with `is_primary` false and `clan_type = team`, inserts the clan team, and assigns global role `owner` on that team. Sets `current_tenant_id` when the user was in none. Dispatches `TenantCreated`. Duplicate slug returns a validation error. A `founded` clan is not created on this route. |
| `show` | `clan.view` in the current tenant | Name, slug, and domain. |
| `edit` / `update` | `clan.update` | Changes `name`, `slug`, and `domain`. Slug and domain stay unique. Memberships stay on the same id. A slug or domain change forgets the affected resolution-cache keys. |
| `destroy` | `clan.close`, and the caller is not closing the `is_primary` row | In one transaction, sets `suspended_at`, soft-deletes the clan team's and each client team's role and direct permission assignments, and soft-deletes pending invitations. The rows stay stored. Forgets `current_tenant_id` when it pointed here. Dispatches `TenantSuspended`. The clan disappears from the switcher, and its host resolves like an unknown host. |

Switcher: `PUT` current tenant. Body is the target tenant id. The target must be active and the user must hold a role there. The session stores `current_tenant_id`. The next primary-host response shows only that tenant. Switching does not reveal the previous tenant's data.

Leave: `DELETE` the current user's assignment. The action refuses when that user is the last owner. Their earlier tenant-owned rows stay. The same action is covered by a direct test.

## Clients

Resource `clients`, nested under the current tenant. Product copy says client.

| Action | Who | Result |
| --- | --- | --- |
| `index` | A clan role, or any client role in this tenant | Clan roles see every open client. A person with only client roles sees the clients where they hold a role. Closed clients are omitted. |
| `store` | `clan.update` | In one transaction, inserts the client, its `client_type` (`intern` by default, or `founding`), and its team. Duplicate slug inside the clan returns a validation error. No client role is copied onto the clan owner. |
| `update` | `client.update` for that client, including a clan owner | Changes `name`, `slug`, and `client_type`. The team id stays the same. A `client_type` change does not rewrite `client_type_at_approval` on applications already approved. |
| `destroy` | `client.close` for that client, including a clan owner | Sets `suspended_at`, soft-deletes that client team's assignments and direct grants, and soft-deletes its pending invitations. The rows stay stored. Other clients and the clan team stay. |

Client focus: `PUT` the current client. The target must be open and visible to the caller. The session stores `current_client_id`. Switching clans clears a focused client that belongs to the previous clan.

## Memberships

Resource `memberships`, nested under the current tenant for clan roles and under a client for client roles. A membership is one `model_has_roles` row.

| Action | Who | Result |
| --- | --- | --- |
| `index` | `membership.view` or `client-membership.view` | Name and email of users with a role on that team, plus each user's level. The query eager-loads the user and uses a stable `ORDER BY`. Other tenants and other clients are omitted for a client-only caller. |
| `update` | `membership.promote` or `client-membership.promote` | `sync_roles` to the target level for this team. Clan targets are `owner`, `member`, and `intern`. Refused when the change would leave the clan team with zero owners. A client team may be left with no `client-owner`. |
| `destroy` | `membership.remove` or `client-membership.remove` | Soft-deletes that user's assignment for this team. The row stays stored. Refused for the last clan owner. The user's next request cannot read that team. |

## Invitations

| Action | Who | Result |
| --- | --- | --- |
| `index` | `invitation.view` | Pending invitations for the current tenant. |
| `store` | `membership.invite` or `client-membership.invite` | One pending invitation for the email and the clan team, or for the email and one client team. `role_name` is `member` or `intern` for a clan invitation and `client-owner` or `client-member` for a client invitation. `expires_at` is `laravel::now()` plus 7 days. Mail is queued. The HTTP response is the same whether the email already has an account. The message names this clan and the inviter, and the client when the invitation is for a client. |
| `destroy` | `invitation.revoke` | Sets `revoked_at`. |
| Accept `store` | The invited email, signed in or after creating an account | In one transaction, assigns `role_name` on the invitation's team when the invitation is pending and sets `accepted_at`. Keeps the current tenant when the user already has one. Otherwise sets `current_tenant_id` to this tenant and, for a client invitation, `current_client_id` to that client. Expired, revoked, accepted, or unavailable invitations fail. Expiry is seven days, and tests move the clock with `app.travel`. |

## Super-admin tenant administration

Routes use `resolve_tenant`, authentication, the super-admin email check, and `auth.primary`. `auth.primary` allows the request when `tenant_host_primary` is set. Anyone else receives 404, and the body does not confirm that the operator actions exist. `Registrar::before` may allow only `tenant.manage` for this email on that host.

| Action | Result |
| --- | --- |
| List and show any tenant | Includes suspended rows. This query reads the `tenants` table. |
| Suspend / reactivate | Sets or clears `suspended_at` on a customer row. The primary row is refused. Suspend leaves existing role assignments in place and drops the clan from the switcher until reactivation. Reactivate dispatches `TenantReactivated` and does not recreate assignments an owner close already removed. |
| Soft delete | Refused for the `is_primary` row. Other rows are soft-deleted (`deleted_at` set, row kept) and dispatch `TenantDeleted` |

These screens do not list another tenant's invitations or future customer records unless the operator switches into a tenant where they hold a role.

## Events the UI does not call

`TenantResolved` fires from middleware. Listeners must tolerate running on every matched request. No listener in this feature may copy customer rows across tenants.
