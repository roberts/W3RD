# Contract: Admin hosts and pages

Screens extend `layouts.app`. HTMX swaps the fragment a save changes. Guests on a signed-in route go to `/login` on that host.

## Hosts

| Host | Result |
| --- | --- |
| `CRM_HOST` | Session team, if the person still belongs to that open team. The switch lists every open team they belong to. |
| `teams.admin_host` | That farm. The switch lists the farm and its open child teams they belong to. No other team. |
| Anything else | No team. The body does not contain a team name. `teams.address` and `tenants.domain` do not select a team. |

A sign-in cookie is for that host only.

## Landing and login

| Request | Guest | Signed in |
| --- | --- | --- |
| `GET /` on the CRM host | `welcome`, including "CRM run by W3RD Smith" | Member or owner of the working team goes to `/admin`. An intern goes to `/account`. |
| `GET /` on a farm | That farm's name, its `login_blurb`, and a link to `/login` | Same role rule, using the teams that farm administers. |
| `GET /login` on the CRM host | Primary team's `login_blurb` and the X button. No password. | Same role rule. |
| `GET /login` on a farm | That farm's blurb and the X button. | Same role rule. |

After X, an invitation or a join already in progress finishes first. Otherwise an intern-only person on the teams that host administers goes to `/account`. A member or owner goes to `/admin` for the remembered allowed team, or for their only such team.

The owner of the primary team edits its blurb at `/admin/team` on the CRM host. The owner of a farm edits that farm's blurb and enrollment at `/admin/team`.

## Account

`GET` and the save on `/account`. The person changes `users.name` only. The page shows the email and the linked X account and does not save either. On an open farm the page links to `/apply` and shows that person's launch application for that farm.

## Admin home

`GET /admin`. Member or owner of the working team. Lists, for that team only: submitted applications, shelved applications, approved applications not yet joined, active projects, tenants with or without a domain, and for an owner the open invitations.

An intern under `/admin` is redirected to `/account`. The response body does not include those lists. A member who hits an owner action receives 403. Another team's id receives 404 and the body omits that name.

## Menu

Members and owners see Admin, Applications, Tenants, Projects, Records, People, and Account. Owners also see Invitations and team settings. Tenant approval appears only for an owner of the primary team on the CRM host. The platform list appears only for the operator on the CRM host.

## Paths

| Path | Who |
| --- | --- |
| `/admin/applications`, `/admin/applications/{application}` | Member or owner. Filters: all, waiting (`submitted`), shelved, decided (`approved`, `declined`, `accepted`, `joined`). |
| `/admin/application-approvals/{application}` | Owner. `submitted` or `shelved`. |
| `/admin/application-declines/{application}` | Owner. `submitted` or `shelved`. |
| `/admin/application-shelves/{application}` | Owner. `submitted` only. |
| `/admin/application-join-offers/{application}` | Owner. Niche `approved` and not joined. |
| `/admin/tenants`, `/admin/tenants/{tenant}` | Member or owner may view. Owner edits. The type select includes project. |
| `/admin/tenant-approvals/create` | Primary-team owner, CRM host only. The type select includes project. |
| `/admin/projects` and create, show, edit | Member or owner may view an open project. Owner creates, edits, pauses, delivers, and closes. |
| `/admin/team-records` | Member or owner. Create and update accept a tenant and a project of the working team. |
| `/admin/memberships` | Member or owner. |
| `/admin/invitations` | Owner. The mail link still opens `/invitations/{invitation}` so a person who is not yet a member can accept it. |
| `/admin/team` | Owner of the working team. |
| `/admin/teams` | Operator, CRM host. Unchanged platform list. |
| `/teams`, `/teams/{team}` | CRM host. Create a team, or open a team the person belongs to. Not the settings form. |

`/admin/team` on a farm edits enrollment and the login blurb, plus the spec 001 name, short name, and address. On a child team it edits name, short name, and address only. Enrollment, blurb, and admin host are not offered, and a posted value for them is refused. On any other team it edits the spec 001 name, short name, and address. The primary team also edits its login blurb.

The owner of a team may set `admin_host` and `launch_tenant_id` from `/admin/team` on the CRM host. That is how `foid.farm` and `tax.farm` are prepared. Application code does not contain those hostnames.
