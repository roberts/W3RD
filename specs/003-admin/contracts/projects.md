# Contract: Projects and shelve

Screens extend `layouts.app`. Another team's id returns 404, and the body omits that project's contact, constitution, repository, and the application's details. A director of W3RD frens who opens an unfinished item the W3RD frens dashboard listed is the exception in [admin.md](admin.md): that open assigns the director role, then this page is shown. A guessed id is not that item. A member who posts a director action on the working team receives 403. An intern under `/admin` is redirected to `/account` and receives no admin HTML. Guests go to `/login` on that host.

Launch approval is [launch.md](launch.md). A launch application follows that contract even though its tenant type is founding.

## Tenant type

The type select on tenant edit and on `/admin/tenant-approvals/create` includes `project` beside `member` and `founding`. A later approval of a niche application uses the type stored on the tenant at that moment and copies it to `tenant_type_at_approval`. Changing the type afterward leaves applications already decided as they are.

## Shelve

`POST /admin/application-shelves/{application}` is director-only.

| Row | Result |
| --- | --- |
| `submitted` | Status `shelved`. `decided_by_user_id` and `decided_at` stored. No mail, no user, no role, no team, and no project. |
| `started`, or any later status | Status unchanged. |
| Member of the working team | 403. The member can still open the application. |
| Director of another team | 404. The body omits the application's details. |

A later approve or decline of a `shelved` row is allowed and overwrites `decided_by_user_id` and `decided_at`.

The public niche form treats `shelved` like `submitted`: nothing is stored, and the fragment is `This application has already been submitted and is in the approval process.` `accepted`, `declined`, and `joined` do not block a new niche application. A shelved launch application still blocks a second launch application for that person on that farm, as [launch.md](launch.md) states.

## Niche approval

The director posts `/admin/application-approvals/{application}` for a `submitted` or `shelved` niche application. `finish_application` handles `project` before the member branch.

| Type at that moment | Result |
| --- | --- |
| `project` | One project on the application's team. Application status `accepted`. `tenant_type_at_approval` is `project`. The approving director and the time are stored. No mail, no join offer, no user, no role, and no team. |
| `member` or `founding` | Spec 002, including a row that was shelved. One join offer and one `ApplicationApproved` message. No project. |
| Already decided | The first decision stands. A second project is not inserted. |
| `started` | Stays `started`. |

The project inserted for `project` starts as follows.

| Field | Starting value |
| --- | --- |
| `team_id` | The application's team. |
| `project_type` | `external`. |
| `name` | The applicant's name. |
| `slug` | The applicant's name, trimmed and lowercased with the same rules `create_team` uses for a short name. The address is `/admin/projects/{id}`. When that short name is already a project on the team, approval still inserts the project and then stores `{slug}-{id}`. The director can replace it. |
| `status` | `active`. `opened_at` is set. `delivered_at` is empty. |
| `tenant_id`, `application_id` | That tenant and that application. `application_id` is unique. |
| `contact_name`, `contact_email` | The application's name and email. These values do not create a user or a role. |
| `description` | The niche brief. |
| `github_repo`, `constitution`, `mvp_requirements` | Empty. The tenant's `github_repo` is left as it is. |
| `opened_by_user_id` | The approving director's id as `i64`. There is no user relation on this column. |

Decline of a shelved or submitted row stores the director and the time, sends no mail, and creates no project. A public email may apply again. A launch applicant may apply again.

## Project pages

`/admin/projects` lists open projects of the working team. A closed project is omitted here and on `/admin`. The row stays, and a member or director of that team can still open its address. Working records that name it stay.

| Action | Who | Result |
| --- | --- | --- |
| Show an open or closed project of the working team | Member or director | Contact, repository, description, constitution, MVP requirements, target date, and status. When the project and its tenant both have a repository, both slugs are shown as separate facts. |
| Create by hand | Director | One `external` project on the working team. `tenant_id` and `application_id` stay null unless the director names a tenant of this team. Contact name and contact email are required. Status starts `active`. |
| Edit | Director | Name, short name, contact name, contact email, repository, description, constitution, MVP requirements, the one target date, and status. |
| Pause an `active` project | Director | Status `paused`. It is not delivered. |
| Mark delivered | Director | Status `delivered`. `delivered_at` is set. |
| Return to `active` | Director | Status `active`. `delivered_at` is cleared. |
| Close | Director | `deleted_at` is set. Ordinary lists omit the row. |

A short name already used by another project on that team is a field error on the director form. The earlier project is unchanged. That check does not run as a reason to refuse approval. `github_repo` is optional and goes through `github_repo()` in `src/support/tenancy.rs`. A value that is not `owner/name` is refused and is not stored. `https://github.com/drewroberts/website` is stored as `drewroberts/website`.

A member's create, edit, pause, deliver, or close receives 403. This feature sends no message to the contact when a project is accepted, paused, delivered, or closed. It does not read issues, pull requests, or deployments, and it does not copy either repository onto the other.

## Team records

Create and update of a working record accept an optional `tenant_id` and an optional `project_id`. Each id is stored when it belongs to the working team. An id from another team is refused. Create still stores the title and may store an empty body. This feature does not change that empty body. An intern does not open the record.
