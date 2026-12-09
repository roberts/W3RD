# Contract: Tenant Resolution

Package source, adapted to [spec.md](../spec.md): `TenantResolutionMiddleware`, `DomainResolver`, `SmartFallback` while no organizations exist, and `AuthorizePrimaryTenant` checked against the primary host.

Middleware `resolve_tenant` runs in the `web` group after the session starts. It writes `tenant_id`, `tenant_host_primary`, and `tenant_scope` into `laravel::context` and dispatches `TenantResolved` when it selects a tenant. Routes stay in `src/routes/web.rs`. A queued job dispatched during the request inherits this context.

The primary organization is the row with `is_primary` set. Its `domain` is the application host.

## Order

1. Outside production, `FORCE_TENANT_DOMAIN` selects the active tenant with that `domain` and stops. Production ignores the variable.
2. When the `tenants` table has no rows, set `tenant_scope` to `off` and continue. Customer queries are unscoped only in this state, so the first organization can be created.
3. When the host equals an active customer `domain` (`suspended_at` is null and `is_primary` is false), select that tenant. The session switcher does not apply.
4. When the host equals the marked primary organization's `domain`, set `tenant_host_primary`. Replace `tenant_id` with the session `current_tenant_id` when that id is an active tenant and the signed-in user holds a role there. A guest, or a session value the user does not belong to, keeps the primary organization for the public shell and still cannot read other organizations' rows.
5. When the host matches a suspended tenant, or matches no tenant, leave `tenant_id` empty and set `tenant_scope` to `enforce`. Leave the primary organization unselected. Tenant-owned reads return empty. Tenant-owned writes fail. The response uses the same shape for both cases and does not confirm that a customer exists.

Subdomain mode treats the host as the full `domain` column, which is how the package stores `beta.acme.com` as its own tenant row. There is no separate parent-domain parse.

## Isolation outcomes

| Situation | Result |
| --- | --- |
| Current tenant is set, caller holds a role there, row `tenant_id` matches | Allowed when the role's permissions allow the action |
| Row belongs to another tenant, including a tenant the caller also belongs to but is not currently working in | 404 for a single record. The body does not include the other organization's name. Lists omit the row |
| URL names another organization the caller belongs to | 404. Membership in the named organization does not make it current (FR-003). `scope_bindings` only checks that a child belongs to the parent parameter in the URL |
| Caller has no role on the current tenant | 404 for tenant-owned records. Lists are empty |
| No tenant context while any tenant exists | Empty reads, failed writes, no confirmation of a customer |
| No tenants exist | Scope off |
| Unknown host, or the host of a suspended or closed tenant | Empty context, same response shape |
| Primary-host admin route while `tenant_host_primary` is absent | 404 (`auth.primary`) |

404 is required where a 403 would confirm that a foreign row or a customer host exists (spec FR-004, FR-023, FR-024). Handlers receive rows the policy has already kept inside the current tenant.

## Cache

The application cache store holds the entries. Production uses the database store. Keys use the prefix `tenant_resolution:` and a TTL of 3600 seconds unless `TENANT_CACHE_TTL` overrides it. Entries cover domain lookup, whether any tenant exists, and the primary tenant row. Create, suspend, reactivate, slug change, domain change, primary-mark change, and force delete forget the affected keys. `tenancy:cache:clear` drops them. Caching can be turned off with `TENANT_CACHE_ENABLED=false`.

## Commands

| Command | Behavior |
| --- | --- |
| `tenancy:info` | Prints the primary mark, cache, and active versus suspended counts |
| `tenancy:cache:clear {--tenant=} {--all}` | Clears one domain or the resolution cache |
| `tenancy:cache-fallback-status` | Reports whether the empty-table scope is active |

A command that runs once per organization loops over active tenants, sets `laravel::context` for each one, and calls a plain function. The migration that creates a later tenant-owned table declares `tenant_id`.
