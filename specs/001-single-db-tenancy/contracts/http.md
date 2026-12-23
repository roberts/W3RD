# Contract: HTTP Resources

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


Jinja templates under `resources/views/`. The UI rules are `docs/frontend.md`. Handlers under `src/http/handlers/` return a full view or an HTMX fragment and call the functions in `src/actions/tenancy.rs`. Routes sit in the `web` group in `src/routes/web.rs`, behind `resolve_team`, except the welcome page, login, the X redirect and callback, and the public invitation link.

A request for another team's record returns 404. When the caller does not belong to that team, the body omits its name. Permission denial inside the working team returns 403. Guests on an authenticated route redirect to `/login`. A non-CRM host reaches these handlers with no working team. Team navigation is omitted. The teams index says to select a team before its information is shown.

On the CRM host, a signed-in page with a working team includes the switcher: the live role and team name (`owner · North Wind`), a form that patches `/current-team`, and links for Team, Tenants, and Records. People is shown for owner and member. Invitations and Settings are shown for an owner. Approve a tenant is shown for an owner of the primary team. Admin is shown for the operator. The switcher lists every open team the person belongs to. The working identity is the role line, not the option list.

Welcome copy stays `CRM run by W3RD Smith`. The welcome body says the product keeps every niche lead and every tenant in one place.

## Sign-in

| Action | Who | Result |
| --- | --- | --- |
| `GET /login` | Guest | Continue with X. No password field. |
| `GET /auth/x/redirect` and `GET /auth/x/callback` | Guest | X is the only provider. An existing provider user signs in. A callback with session `invitation_id` and no matching provider user creates the account from the invitation email and redirects to that invitation. Any other callback redirects to `/login` and creates no account. A denied provider response redirects to `/login`. |

## Teams

Resource `teams`. The route key is `slug`.

| Action | Who | Result |
| --- | --- | --- |
| `GET /teams` | Signed in | The working team, or the empty-state sentence when none is selected. |
| `GET /teams/create` and `POST /teams` | Signed in, after the role catalog exists | Inserts an ordinary team with `is_primary` false and no tenants, and assigns `owner`. Remembers it when the person was working in none. Duplicate slug is a validation error. Display names may repeat. |
| `GET /teams/{team}` | A live role on that team, and it is the working team | Team page. A closed team shows kept people, tenants, and records to an owner. |
| `GET /teams/{team}/edit` and `PATCH /teams/{team}` | Owner of the working team | Changes name, slug, and address. Slug and address stay unique. Memberships stay on the same id. Saving the address leaves `current_team_id` unchanged. |
| `DELETE /teams/{team}` | Owner of the working team | Sets `deleted_at` and soft-deletes pending invitations. Membership rows stay. The primary team returns 403: "The primary team stays open." |

`PATCH /current-team` stores `current_team_id` for an open team where the person holds a role. A closed or paused team is refused.

`POST /membership-departures` leaves the working team. The last owner receives a field error. Information they added stays with the team.

## Tenants

Resource `tenants`. The route key is `slug`, unique with `team_id`.

| Action | Who | Result |
| --- | --- | --- |
| `GET /tenants` and `GET /tenants/{tenant}` | Any live role on the working team | Every open tenant of that team. A closed tenant is omitted from ordinary work. |
| `GET /tenants/{tenant}/edit` and `PATCH /tenants/{tenant}` | Owner of the working team | Changes name, slug, type, one bare domain, and the two form-choice JSON values. A `www` name, a scheme, a path, or a port is a validation error and is not stored. A duplicate domain is a validation error. Several tenants may leave domain empty. |
| `DELETE /tenants/{tenant}` | Owner of the working team | Sets that tenant's `deleted_at`. The team, its memberships, and its other tenants stay. |
| `GET /tenant-approvals/create` and `POST /tenant-approvals` | Owner of the open primary team, on the CRM host | Inserts a tenant on the chosen team. The admin gains no role there. A team owner, member, or intern receives 403. |

`finish_member_join` and `finish_founding_join` are actions, not routes. Spec 002 calls them after approval.

## Working records

| Action | Who | Result |
| --- | --- | --- |
| `GET /team-records` and `GET /team-records/{record}` | Any live role on the working team | Records for that team. |
| `POST /team-records` | Owner or member | Dispatches `StoreWorkingNote`. The sync worker writes the row with the inherited `team_id`. With no working team the job is still dispatched and writes nothing, and the response asks the person to select a team. |
| `PATCH /team-records/{record}` | Owner or member of that working team | Updates title and body. An intern receives 403. |

## Memberships

A membership is one live `model_has_roles` row. The route parameter is `{user}` because `User` binds by that parameter name. The signed-in user comes from the session.

| Action | Who | Result |
| --- | --- | --- |
| `GET /memberships` | Owner or member of the working team | Names and emails, and each role. An intern receives 403. |
| `PATCH /memberships/{user}` | Owner | Changes the role along the allowed path. The last owner cannot be demoted. Other paths return a field error. |
| `DELETE /memberships/{user}` | Owner | Sets `deleted_at` on the live assignment. The row stays. The last owner is refused. The person's next view of that team is 404. |

The roster fragment is `#roster` and is replaced with `outerHTML`. An HTMX request receives the fragment. A normal request redirects back to the roster.

## Invitations

| Action | Who | Result |
| --- | --- | --- |
| `GET /invitations` | Owner of the working team | Pending invitations for that team. |
| `POST /invitations` | Owner | One pending invitation for the email and team. `role_name` is `member` or `intern`. `expires_at` is seven days. Mail is queued. The response is the same whether the email already has an account. A second invite while one is pending is refused. After revoke or expiry, a new row is created. |
| `DELETE /invitations/{invitation}` | Owner | Sets `deleted_at`. |
| `GET /invitations/{invitation}` | Holder of the link | Shows the offer. Does not require the working team. |
| `POST /invitation-acceptances/{invitation}` | Signed-in person | Assigns the offered role when the invitation is pending and the team is open. Leaves an existing owner or member in place. Keeps the working team when the person already has one. Otherwise remembers the joined team. A closed team, a revoked invitation, or an expired invitation returns a field error on `invitation`. |

The invitation list fragment swaps `#invitations`.

## Operator team records

These routes use `authorize_operator`. Everyone else receives 404, including a signed-in owner of another team. The body does not include the admin heading.

| Action | Result |
| --- | --- |
| `GET /admin/teams` and `GET /admin/teams/{team}` | Team records. Membership and tenant working records stay hidden unless the operator already belongs to that team. |
| `POST /admin/teams/{team}/suspension` | Sets `suspended_at`. The primary team is a field error. Memberships and invitations stay. |
| `DELETE /admin/teams/{team}/suspension` | Clears `suspended_at` and leaves `deleted_at` in place. |

## Outside this feature

Spec 002 owns the public form, the application approval screen, the join page, and the X round-trip that resumes a join offer. Those routes must not use `resolve_team` to choose a team. An invitation join uses the accept rules above. An application join uses `finish_member_join` or `finish_founding_join` and does not treat the invitation role as a tenant type.
