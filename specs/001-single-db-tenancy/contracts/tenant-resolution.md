# Contract: Tenant Resolution

Package source: `TenantResolutionMiddleware`, `DomainResolver`, `SmartFallback`, `AuthorizePrimaryTenant`.

Middleware `resolve_tenant` runs in the `web` group after the session starts. It writes `tenant_id` and `tenant_scope` into `laravel::context` and dispatches `TenantResolved` when it selects a tenant.

## Order

1. Outside production, `FORCE_TENANT_DOMAIN` selects the active tenant with that `domain` and stops.
2. When the `tenants` table has no rows, set `tenant_scope` to `off` and continue. Customer queries are unscoped only in this state.
3. When the host equals an active tenant `domain`, select that tenant.
4. When the host matches a suspended tenant, respond 403 with the message `Tenant is suspended`.
5. When the host matches no tenant and failure handling is `fallback` (the default), select active tenant id 1 if it exists.
6. When the host is tenant id 1, replace the context tenant with the session `current_tenant_id` if that id is an active tenant and the signed-in user holds a role there. A guest, or a session value the user does not belong to, keeps tenant id 1 for the public shell and still cannot read other organizations' rows.
7. Otherwise apply failure handling:
   - `continue`: leave `tenant_id` empty and set `tenant_scope` to `enforce`. Tenant-owned reads return empty. Tenant-owned writes fail. The response does not say whether any other tenant exists.
   - `exception`: return an error that the tenant could not be resolved.
   - `redirect`: redirect to the configured route name, default `home`.

Subdomain mode treats the host as the full `domain` column, which is how the package stores `beta.acme.com` as its own tenant row. There is no separate parent-domain parse.

## Isolation outcomes

| Situation | Result |
| --- | --- |
| Current tenant is set, caller holds a role there, row `tenant_id` matches | Allowed when the role's permissions allow the action |
| Row belongs to another tenant, including a tenant the caller also belongs to but is not currently working in | 404 for a single record. Lists omit the row |
| Caller has no role on the current tenant | 404 for tenant-owned records. Lists are empty |
| No tenant context while any tenant exists | Empty reads, failed writes |
| No tenants exist | Smart fallback, scope off |
| Suspended tenant host | 403 at resolution |
| Primary-tenant admin route while current id is not 1 | 404 (`auth.primary`) |

404 is required where a 403 would confirm that a foreign row exists (spec FR-004).

## Cache

Keys use the prefix `tenant_resolution:` and a TTL of 3600 seconds unless `TENANT_CACHE_TTL` overrides it. Entries cover domain lookup, whether any tenant exists, and the primary tenant row. Create, suspend, reactivate, domain change, and force delete clear the affected keys. `tenancy:cache:clear` drops them. Caching can be turned off with `TENANT_CACHE_ENABLED=false`.

## Commands

| Command | Behavior |
| --- | --- |
| `tenancy:info` | Prints model, column, cache, failure handling, and active versus suspended counts |
| `tenancy:cache:clear {--tenant=} {--all}` | Clears one domain or the resolution cache |
| `tenancy:cache-fallback-status` | Reports whether smart fallback is active |
| `tenancy:add-column {table} {--foreign} {--index} {--nullable}` | Writes a new forward migration for `tenant_id` |
| Application command with `--tenant=<id>` | Runs once in that tenant's context |
| Application command with `--all-tenants` | Runs once per active tenant |

`--tenant` and `--all-tenants` are the `TenantAwareCommand` options. A command implements its body as the per-tenant function.
