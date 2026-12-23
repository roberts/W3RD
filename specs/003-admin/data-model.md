# Data Model: Admin

One Postgres database. New columns are forward migrations starting at `0001_01_01_000013`. Shipped create-table migrations are not edited. Enums are Rust enums stored as text. Closures use the soft-delete column the parent already uses, or `projects.deleted_at`.

## Teams

Existing columns stay. Add:

| Column | Rule |
| --- | --- |
| `enrollment` | `invite_only` or `open`. Default `invite_only`. Independent of `team_type`. |
| `admin_host` | Nullable bare hostname, unique. Not `CRM_HOST`, not any `tenants.domain`, not another team's host. A `www` prefix, scheme, or path is refused. |
| `login_blurb` | Nullable text. Shown for the primary team on CRM `/login`, and for a farm on `/` and `/login`. |
| `launch_tenant_id` | Nullable foreign key to `tenants`, unique. The tenant belongs to this team and has no public domain. |

`team_type` stays `ordinary` or `founded`.

A farm is a team with `admin_host` set. A child team is a team whose `source_tenant_id` points at a tenant of a farm. A child team's `enrollment` stays `invite_only`, and its `admin_host` and `login_blurb` stay empty. Its owner may change `name`, `slug`, and `address` under the spec 001 rules. `slug` stays unique across teams. `address` stays unique and still does not select a team.

## Tenants

`tenant_type` gains `project` beside `member` and `founding`. The launch tenant is `founding` and its `domain` is null. External AHA tenants keep `domain` and the optional `github_repo` slug. There is no column for apex versus external repository.

## Applications

Existing niche columns stay. Changes:

| Column | Rule |
| --- | --- |
| `user_id` | Nullable foreign key to `users`. Set for a launch application. Remains null for a public niche application. |
| `team_name` | Nullable. The requested display name. Names may repeat. |
| `team_slug` | Nullable. The requested short name. On save and on approval it must be free in `teams.slug`, ignoring no row because the team does not exist yet. |
| `submitted_at` | Nullable timestamp. Set only when status first becomes `submitted`. Later decisions do not move it. |
| `specialty`, `objective` | Become nullable. Niche validation still requires both. Launch writes null. |

`form` gains `launch` beside `niche`.

`status` gains `shelved` and `accepted`. The set is `started`, `submitted`, `shelved`, `approved`, `declined`, `accepted`, `joined`.

`brief` holds the launch pitch. Niche briefs stay the spec 002 brief.

`decided_by_user_id` stays an `i64` column with no user relation. Shelve, decline, and approve write it. A later approve overwrites it.

### Launch rules

- One `submitted` or `shelved` launch row per `user_id` and launch tenant.
- The other farm is a different tenant, so it may have its own waiting row.
- Approval inserts one team (`founded`, `invite_only`, no admin host), sets `source_tenant_id`, `founded_by_user_id`, `joined_at`, and status `joined`.
- A second approval for the same user and launch tenant does not insert a second team.
- Decline sets `declined` and does not insert a team.

### Niche rules

- Public gate: `approved` still means the join is waiting. `submitted` or `shelved` still shows the already-submitted sentence. `accepted`, `declined`, and `joined` do not block a new application. `started` is still updated in place.
- Project approval sets `accepted`, copies `tenant_type_at_approval = project`, and inserts one project.
- Member and founding approval stay spec 002, including the join offer, and may start from `shelved` as well as `submitted`.

## Projects

| Column | Rule |
| --- | --- |
| `team_id` | Required. |
| `project_type` | `external` in this feature. |
| `name` | Required. |
| `slug` | Required, unique on the team. The URL uses the id. |
| `status` | `active`, `paused`, or `delivered`. |
| `tenant_id` | Nullable, must belong to the team. |
| `application_id` | Nullable, unique. |
| `contact_name`, `contact_email` | Required for `external`. |
| `github_repo` | Nullable `owner/name`, through the existing normalizer. |
| `description`, `constitution`, `mvp_requirements` | Text. Empty until the owner writes them. A niche brief copies into `description` only. |
| `target_on` | Nullable date. |
| `opened_at`, `delivered_at` | `delivered_at` is set when status becomes `delivered` and cleared when it leaves `delivered`. |
| `opened_by_user_id` | `i64`, no user relation. |
| `deleted_at` | Close. Ordinary lists omit the row. |

A hand-opened project has null `tenant_id` and null `application_id`.

## Team records

Add nullable `project_id`, foreign key to `projects`, restricted on delete. The project must belong to the record's team. `tenant_id` stays as spec 001 defined it. Update writes both optional ids. Create still writes the title and an empty body, and now also writes the ids.

## Application summaries

| Column | Rule |
| --- | --- |
| `team_id` | Required. |
| `sent_on` | The Eastern date of the summary. |
| Unique `(team_id, sent_on)` | A second send for that date does not insert. |

No row is written when the team has nothing waiting, when the team is paused or closed, or when the run is before 16:20 Eastern.

## Email verifications

| Column | Rule |
| --- | --- |
| `provider`, `provider_id` | The X account from the sign-in that returned no email. |
| `name` | Display name from that sign-in. |
| `email` | The address the person typed. |
| `expires_at` | 24 hours after insert. |
| `consumed_at` | Set when the link creates the user. A second open does nothing. |

The signed URL carries the row id. The row is the proof. No user and no intern role exist before `consumed_at` is set.

## State

```text
niche:    started -> submitted -> shelved -> approved -> joined
                          \-> declined
                          \-> approved -> joined
                          \-> accepted          (project type)
launch:   submitted -> shelved -> joined
                  \-> declined
                  \-> joined
```

A refused approval because the short name is taken does not change status.
