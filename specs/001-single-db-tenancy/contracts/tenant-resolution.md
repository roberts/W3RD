# Contract: Working-Team Resolution

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


Middleware `resolve_team` runs in the `web` group after the session starts. It writes `on_crm`, `team_scope`, and, when a team is selected, `team_id` into `laravel::context`. Routes stay in `src/routes/web.rs`. A queued job dispatched during the request inherits this context. `StoreWorkingNote` writes a `team_records` row only when `team_id` is present and returns without writing when it is absent.

The CRM host is `CRM_HOST` (`Tenancy.crm_host`). Comparison is case-insensitive. The primary team is the row with `is_primary` set. Its address, when an owner later sets one, does not select it.

## Order

1. Record `on_crm` from `request.host()` and the configured CRM host.
2. When `teams` has no rows, set `team_scope` to `off` and continue. Team-owned queries are unscoped only in this state, so setup can create the primary team.
3. Set `team_scope` to `enforce`.
4. When the caller is signed out, continue with no `team_id`.
5. When the host is not the CRM host, continue with no `team_id`. Do not read `current_team_id`. Do not select the primary team. Share no team navigation.
6. On the CRM host, share team navigation. Read session `current_team_id`. Keep it when that team is open and the person holds a live role there. A missing, closed, paused, or unassigned id is dropped.
7. When no id remains and the person has exactly one open team, store that id in the session and in `team_id`.
8. When an id remains, set `team_id` and share the team name, slug, and live role. When none remains, share pending invitations addressed to the person's email.

Public form routes are not behind this middleware. Spec 002 resolves the tenant from the bare domain that was asked.

## Isolation outcomes

| Situation | Result |
| --- | --- |
| Working team is set, the caller holds a live role there, and the row's `team_id` matches | Allowed when that role may perform the action |
| The row belongs to another team, including a team the caller also belongs to | 404 for a single record. Lists omit the row. The working-team label stays the team in the session. The switcher may list the other team by name because the caller belongs to it |
| The caller does not belong to the team named by the URL | 404, and the body omits that team's name |
| No working team while any team exists | Empty reads. Writes store nothing. The page does not confirm another team's address or name |
| No teams exist | `team_scope` is `off` |
| Non-CRM host | No `team_id`, no team navigation, same empty reads and writes |
| Operator admin route for anyone except the operator email on the CRM host | 404. The body does not include the admin heading |
| Closed team, caller holds a live owner role, and the URL names that team | The owner may see the kept records. The team is not a working team and is absent from the switcher |
| Paused team | Absent from the switcher and cannot be the working team. Memberships and invitations stay |

404 is required where a 403 would confirm that another team's row exists (spec FR-004, FR-023, FR-026). Permission denial inside the working team returns 403. The primary team's close and pause return 403 with the reason, because the caller already works in that team.

## Session

| Key | Meaning |
| --- | --- |
| `current_team_id` | The open team the person is working in on the CRM host. |

Actions that remember or forget this choice take `TeamMemory`. The HTTP session implements it. Tests use `Memory` so the same actions can run outside a request. `Session` cannot be constructed outside a request.

## Commands

This feature adds no `tenancy:*` command and no resolution cache. Setup is the default seeder's `ensure_setup`, which seeds the catalog and the primary team. A later command that visits every open team sets `laravel::context` for each id and calls a plain function. The migration that creates a later team-owned table declares `team_id`.
