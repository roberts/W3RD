# Contract: Admin hosts and pages

Screens extend `layouts.app`. HTMX swaps the fragment a save changes. Guests on a signed-in route go to `/login` on that host.

## Hosts

| Host | Result |
| --- | --- |
| `CRM_HOST` | Session team, if the person still belongs to that open team. The switch lists every open team they belong to. The superadmin's switch lists every open team. |
| `teams.admin_host` | That farm. The switch lists the farm and its open child teams they belong to. No other team. |
| Anything else | No team. The body does not contain a team name. `teams.address` and `tenants.domain` do not select a team. |

A sign-in cookie is for that host only.

## Landing and login

`GET /` renders the homepage for a guest and for a signed-in person. It does not redirect.

| Request | Result |
| --- | --- |
| `GET /` on the CRM host | `welcome`, including "CRM run by W3RD Smith". |
| `GET /` on a farm | That farm's name, its `login_blurb`, and a link to `/login`. |
| `GET /login` on the CRM host | Primary team's `login_blurb` and the X button. No password. A signed-in person sees the same page. |
| `GET /login` on a farm | That farm's blurb and the X button. A signed-in person sees the same page. |

The role redirect runs only when X sign-in finishes. An invitation or a join already in progress finishes first. Otherwise:

| Roles on the teams this host administers | Landing |
| --- | --- |
| Member or director of the remembered team | `/admin` for that team. |
| Otherwise, member or director of exactly one such team | `/admin` for that team. |
| Otherwise, member or director of the farm | `/admin` for the farm. |
| Otherwise, member or director of more than one child team | `/account`. The menu lists those teams. |
| Only intern | `/account`. |

An intern on the farm who is working in a child team where they are a director or a member opens that child's `/admin`. Switching to the farm and opening `/admin` sends them to `/account`. A later request for `/` shows the homepage.

On a paused or closed farm, a person with no role returns to `/` and gains no user and no intern role. A current member or director still lands on `/admin` for that farm. An existing intern still lands on `/account`. The switcher on any other host still omits paused and closed teams.

The director of the primary team edits its blurb at `/admin/team` on the CRM host. The director of a farm edits that farm's blurb and enrollment at `/admin/team`.

## Account

`GET` and the save on `/account`. The person changes `users.name` only. The page shows the email and the linked X account and does not save either. On an open farm the page links to `/apply` and shows that person's launch application for that farm.

## Admin home

`GET /admin`. Member or director of the working team. Lists, for that team only: submitted applications, shelved applications, approved applications not yet joined, active projects, tenants with or without a domain, and for a director the open invitations.

On the CRM host, when the working team is W3RD frens, that page is the dashboard. For the superadmin and every director of W3RD frens it leads with the counts and the unfinished items from every open team: projects, approvals, and the other human-in-the-loop items in the list above. A member of W3RD frens who is not a director sees only W3RD frens, and the response omits every other team's name. Those directors are not superadmins. `/admin/teams` stays the superadmin's list. Completed work is not the focus. Another working team on the same host, and `/admin` on a farm host, stays that team's own admin. The dashboard adds no table and no second priority column. Its unfinished items are ordered by `tenants.priority` descending, then oldest first, then lower id. An application uses its tenant and `submitted_at`. A project uses its tenant, or 10 when it has none, and the time it was opened. An invitation uses 10 and the time it was created. Other admin homes do not use this order.

Opening one of those unfinished items assigns the director role on that open team, replaces an existing member or intern role there, leaves the chairman and the CMO unchanged, switches the working team, and shows the item. The role remains after the item is finished. A guessed address grants no role. A member who is not a director receives a refusal and gains no role. The superadmin may still open a team from `/admin/teams` without gaining a role.

An intern under `/admin` is redirected to `/account`. The response body does not include those lists. A member who hits a director action receives 403. A request for another team's id that is not an unfinished item the W3RD frens dashboard listed receives 404, omits that name, and grants no role. Opening a listed item follows the role grant above.

## Menu

Members and directors see Admin, Applications, Tenants, Projects, Records, People, and Account. Directors also see Invitations and team settings. Tenant approval appears only for a director of W3RD frens on the CRM host. The platform list appears only for the superadmin on the CRM host. A session on the CRM host exists only for a director, member, or intern of W3RD frens. The superadmin can open any team on that host.

## Paths

| Path | Who |
| --- | --- |
| `/admin/applications`, `/admin/applications/{application}` | Member or director. Filters: all, waiting (`submitted`), shelved, decided (`approved`, `declined`, `accepted`, `joined`). |
| `/admin/application-approvals/{application}` | Director. `submitted` or `shelved`. |
| `/admin/application-declines/{application}` | Director. `submitted` or `shelved`. |
| `/admin/application-shelves/{application}` | Director. `submitted` only. |
| `/admin/application-join-offers/{application}` | Director. Niche `approved` and not joined. |
| `/admin/tenants`, `/admin/tenants/{tenant}` | Member or director may view. Director edits. The type select includes project. |
| `/admin/tenant-approvals/create` | Primary-team director, CRM host only. The type select includes project. |
| `/admin/projects` and create, show, edit | Member or director may view an open project. Director creates, edits, pauses, delivers, and closes. |
| `/admin/team-records` | Member or director. Create and update accept a tenant and a project of the working team. |
| `/admin/memberships` | Member or director. |
| `/admin/invitations` | Director. The mail link still opens `/invitations/{invitation}` so a person who is not yet a member can accept it. |
| `/admin/team` | Director of the working team. |
| `/admin/teams` | Superadmin, CRM host. The platform list. |
| `/teams`, `/teams/{team}` | CRM host. Create a team, or open a team the person belongs to. Not the settings form. |

`/admin/team` on a farm edits enrollment and the login blurb, plus the spec 001 name, short name, and address. It does not edit `join_landing`, and a posted value is refused. On a child team it edits name, short name, address, and `join_landing`. Enrollment, blurb, and admin host are not offered, and a posted value for them is refused. On any other team with no admin host it edits the spec 001 name, short name, address, and `join_landing`. The primary team also edits its login blurb.

The director of a team may set `admin_host` and `launch_tenant_id` from `/admin/team` on the CRM host. That is how Foid Farm at `foid.farm` and Fee Farm at `fee.farm` are prepared. Application code does not contain those hostnames. Saving `admin_host` refuses the CRM host, another admin host, and any `tenants.domain`. Saving a tenant domain refuses an admin host and the CRM host.

`/admin/team` also shows the chairman and the CMO. The chairman may name another director as chairman. A director may set or clear `cmo_id` for a member or director of the team. Empty `cmo_id` means the chairman holds the seat. A director may set `primary_tenant_id` to a tenant of the team that has a public domain.

On a tenant edit, `priority` is shown to a member or director of W3RD frens. Only a director of W3RD frens can change it, including while the working team is another team. The value is an integer from 1 to 100. A posted value from anyone else is refused and is omitted from the page other teams see.
