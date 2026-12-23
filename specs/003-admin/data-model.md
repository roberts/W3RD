# Data Model: Admin

One Postgres database. Nothing in this feature is shipped, so the create migrations are edited in place. Enums are Rust enums stored as text. Closures use the soft-delete column the parent already uses, or `projects.deleted_at`.

| Migration | Change |
| --- | --- |
| `000000` users | Add nullable unique `username`. |
| `000003` teams | Replace `founded_by_user_id` with required `chairman_id`. Add nullable `cmo_id`, `enrollment`, `admin_host`, `login_blurb`, and `join_landing`. |
| `000008` tenants | Add required `priority` integer, default 10. After the tenants table exists, add nullable `teams.primary_tenant_id` and nullable `teams.launch_tenant_id`. |
| `000009` | The unique pair is a partial unique index on `(chairman_id, source_tenant_id)` where `deleted_at` is null. There is no later `000019`. |

Application, project, summary, and verification columns stay forward migrations after `000012`.

## Users

| Column | Rule |
| --- | --- |
| `username` | Nullable, unique, lowercase, no `@`. Empty until `provider_id` is stored. Then it is the X handle. The person cannot type a different one. The next X sign-in replaces it. If that handle is already another user's username, the signing-in user takes it and the other user stores `{handle}-{their user id}` until their next X sign-in. If that temporary value is already taken, `{their user id}` is appended again until the value is free. The change sends no mail, does not move the superadmin seat, and does not rewrite an application's `x_username`. `name` stays the editable display name. |

The superadmin is the user whose `provider_id` is the X account that first signed in as `drewroberts`. A later handle change updates `username` and does not move that seat.

## Teams

The stored role name is `director`. Spec 001's `owner` role is that role.

| Column | Rule |
| --- | --- |
| `name`, `slug` | W3RD frens uses `w3rd-frens`. Foid Farm uses `foid-farm`. Fee Farm uses `fee-farm`. |
| `chairman_id` | Required foreign key to `users`. The user is a director of this team. Replaces `founded_by_user_id`. Deleting that user is refused. |
| `cmo_id` | Nullable foreign key to `users`. The user is a member or director of this team. Null means the chairman holds the seat. Removing the person sets null. |
| `enrollment` | `invite_only` or `open`. Default `invite_only`. Independent of `team_type`. |
| `admin_host` | Nullable bare hostname, unique. Not `CRM_HOST`, not any `tenants.domain`, not another team's host. A `www` prefix, scheme, or path is refused. A tenant domain that equals an admin host or `CRM_HOST` is refused too. Foid Farm is `foid.farm`. Fee Farm is `fee.farm`. |
| `login_blurb` | Nullable text. Shown for W3RD frens on CRM `/login`, and for a farm on `/` and `/login`. |
| `join_landing` | Nullable text. A team with no admin host may store it. A director edits it from `/admin/team`. The response that finishes a no-farm-host join for a person outside W3RD frens shows it, then ends the session. Empty shows "You joined {team display name}." A team with an admin host cannot store it. |
| `launch_tenant_id` | Nullable foreign key to `tenants`, unique. The tenant belongs to this team and has no public domain. Added in `000008` because it references tenants. |
| `primary_tenant_id` | Nullable foreign key to `tenants`. The tenant belongs to this team and has a public domain. Closing it clears the pointer. Added in `000008`. |

`team_type` stays `ordinary` or `founded`.

A farm is a team with `admin_host` set. A child team is a team whose `source_tenant_id` points at a tenant of a farm. A child team's `enrollment` stays `invite_only`, and its `admin_host` and `login_blurb` stay empty. Its director may change `name`, `slug`, `address`, and `join_landing`. `slug` stays unique across teams. `address` stays unique and still does not select a team.

There is no `source_team_id`. The source team is the team that owns `source_tenant_id` when that column is set. Otherwise it is W3RD frens, and W3RD frens itself has none. Foid Farm and Fee Farm therefore source to W3RD frens. A launched child sources to its farm.

## Tenants

`tenant_type` gains `project` beside `member` and `founding`. The launch tenant is `founding` and its `domain` is null. External AHA tenants keep `domain` and the optional `github_repo` slug. There is no column for apex versus external repository.

| Column | Rule |
| --- | --- |
| `priority` | Integer 1 through 100, required, default 10. Higher means later agents may spend more LLM tokens. It is not an effort estimate and not a deadline. Only a director of W3RD frens may change it. Members of W3RD frens may see it. Other teams do not. On the W3RD frens dashboard, unfinished items sort by this number descending, then oldest, then lower id. An application uses its tenant and `submitted_at`. A project with no tenant, and an invitation, sort as 10. Other admin homes do not use this order. A new tenant, including a launch tenant, starts at 10. |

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
- Approval inserts one team (`founded`, `invite_only`, no admin host), sets `source_tenant_id`, `chairman_id` to the applicant, the director role, `joined_at`, and status `joined`. `cmo_id` stays null.
- A second approval for the same user and launch tenant does not insert a second team while that child team is open or paused.
- After that child team is closed, a new approval may insert another team. The closed row stays. The partial unique index on `(chairman_id, source_tenant_id)` allows that insert. Public founding in spec 002 still refuses a second team in the action when one already exists, including a closed one. Launch approval is the path that may insert after close.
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
| `slug` | Required, unique on the team. The URL uses the id. Approval starts from the applicant name, trimmed and lowercased. A collision stores `{slug}-{id}` after insert and still marks the application accepted. A director save of a taken short name is a field error. |
| `status` | `active`, `paused`, or `delivered`. |
| `tenant_id` | Nullable, must belong to the team. |
| `application_id` | Nullable, unique. |
| `contact_name`, `contact_email` | Required for `external`. |
| `github_repo` | Nullable `owner/name`, through the existing normalizer. |
| `description`, `constitution`, `mvp_requirements` | Text. Empty until the director writes them. A niche brief copies into `description` only. |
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

No row is written when the team has nothing still `submitted` inside the window, when the team is paused or closed, or when the run is before 16:20 Eastern. Shelved rows and older `submitted` rows stay on `/admin` and do not create a ledger row by themselves.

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
