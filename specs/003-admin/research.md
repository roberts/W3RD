# Research: Admin

## Host selection

- **Decision**: `resolve_team` classifies the request host before it chooses a team. The CRM host (`CRM_HOST`, production `w3rd.io`) leaves a session only for a director, member, or intern of W3RD frens, for an invitation to W3RD frens, or for the superadmin. That session may list every open team the person belongs to. The superadmin on that host may list every open team. A host that equals `teams.admin_host` is that farm. Its allowed teams are the farm plus child teams whose `source_tenant_id` points at a tenant of that farm, and only those the person belongs to. Every other host, including `teams.address` and `tenants.domain`, sets no team and renders no team name.
- **Rationale**: Spec 003 amends the spec 001 rule that a host never selects a team. The privacy boundary stays the team. Farms are data, so a third farm does not need a new route file.
- **Alternatives considered**: One route module per farm. Rejected because the routes are the same and the host is a column. Using `teams.address` as the farm host. Rejected because that column is already a CRM label and the spec keeps it from selecting a team.

## Where a child team is administered

- **Decision**: A launched team stores `source_tenant_id` of the farm's launch tenant and `chairman_id` of the applicant. There is no `source_team_id`. The source team is the team that owns that tenant. A team with no source tenant, other than W3RD frens, sources to W3RD frens. It has no `admin_host`. On the parent farm, the switcher offers it to people who belong to it. On `w3rd.io` it is offered to a W3RD frens person who belongs to it, and to the superadmin. A farm-only chairman does not receive a CRM session. The other farm never offers it. Summary, invitation, and join links for that team use the parent farm's origin. Teams founded from a public niche tenant have a source tenant too, but that tenant's team has no admin host, so their links stay on `w3rd.io`.
- **Rationale**: The same `source_tenant_id` column spec 001 already writes can name the parent without a new parent-id column.
- **Alternatives considered**: A `parent_team_id` column. Rejected because the launch tenant already records which farm approved the application. Giving every child its own admin host. Rejected by the spec.

## Homepage

- **Decision**: `GET /` renders the host homepage for a guest and for a signed-in person. On the CRM host that is the public welcome, including "CRM run by W3RD Smith". On a farm it is the farm name, `login_blurb`, and a link to `/login`. The role redirect runs only in the X callback, after an in-progress invitation or join. A member or director of the remembered eligible team lands on `/admin` for that team. Otherwise the only such team is used. Otherwise the farm is used when they are a member or director of it. Otherwise they land on `/account`. An intern of the working team who opens `/admin` still goes to `/account`. An intern role on the farm does not block `/admin` while they are working in a child team where they are a director. `/login` for someone already signed in shows the blurb and the X button. On a paused or closed farm, a person with no role returns to `/` with no new user and no intern role. A current member or director still reaches `/admin`. An existing intern still reaches `/account`.
- **Rationale**: The repository owner asked that everyone be able to return to the apex homepage, and that the redirect be the initial sign-in only. The working team's role is what decides `/admin`, which removes the contradiction between an intern on the farm and a director of its child team.
- **Alternatives considered**: Keep redirecting every visit to `/`. Rejected by the repository owner.

## Admin paths

- **Decision**: Move the signed-in resource routes under `/admin`: applications and their approve, decline, shelve, and join-offer actions; tenants; tenant approvals; team records; memberships; invitation management. Add `/admin` and `/admin/team`. Leave `/account`, `/login`, `/apply`, `/teams`, the invitation accept page, and the join pages at the root. `/admin/teams` stays the superadmin list. An intern request under `/admin` redirects to `/account` and does not render the admin body. The superadmin on the CRM host can still open `/admin/teams`. A normal `w3rd.io` session exists only for a director, member, or intern of W3RD frens.
- **Rationale**: The spec's address table is the route table. Old root paths stop answering so tests cannot pass against both.
- **Alternatives considered**: Keep the root paths and add `/admin` as a second copy. Rejected because two URLs would drift.

## Enrollment and the missing X email

- **Decision**: `teams.enrollment` is `invite_only` or `open`, default `invite_only`. On an open farm that is not paused or closed, an X sign-in that includes an email creates the user when needed and adds the intern role when the person has no role on that farm. It does not demote a member or director. `w3rd.io` does not create a user for an unknown X account. When X returns no email, the callback stores no user and redirects to `/apply/email`. Submitting an email inserts one `email_verifications` row bound to that X account and queues one message. The link is a signed URL that expires 24 hours after it is sent and is single-use. Opening it creates the user with that email and that X account, then adds the intern role. If the sign-in is gone, the link starts X and creates the account only when the same X account returns. An email already held by a different X account is refused. `/apply` and `/apply/email` on the CRM host respond 404 and send no mail.
- **Rationale**: The user row is global. The membership is per team. The verification row is what makes the link work after the session is gone.
- **Alternatives considered**: Refuse X accounts that have no email. Rejected by the spec. Create the user before the link is opened. Rejected because the spec says no user exists until the link is opened.

## Launch approval

- **Decision**: The launch form is signed in, uses the layout, and posts to the farm. It stores `applications.form = launch`, the account's name and email, the requested display name, the requested short name, and the pitch in `brief`. Specialty and objective stay null. The short name uses the same trim, lowercase, and uniqueness rules as `create_team`. A taken short name is a field error and stores nothing. A duplicate display name is allowed. While a launch application is `submitted` or `shelved`, that person cannot start another on that farm. The director may replace the short name on that application before approving. The applicant cannot. Approval, in one transaction, creates one `founded` `invite_only` team with that name and short name, sets `source_tenant_id` and `chairman_id`, gives the applicant the director role, marks the application `joined`, and sends no join mail. If the short name is taken at approval time, the transaction refuses and the application stays as it was. The same person and the same launch tenant do not create a second team while that child team is open or paused. After it is closed, a new approval may create another team and the closed row stays. The unique pair becomes a partial unique index on `(chairman_id, source_tenant_id)` where `deleted_at` is null. There is no later migration `000019`. Spec 002 founding still refuses a second team in the action. Decline stores the director and the time and sends no mail.
- **Rationale**: Spec 001 already treats the short name as the unique team key. The director is the person who can repair a collision. Creating the team inside the decision transaction matches `approve` today.
- **Alternatives considered**: Derive the short name from the display name and suffix it. Rejected by the clarification. Let the applicant edit the short name after submit. Rejected by the clarification.

## Project approval and shelve

- **Decision**: `TenantType` gains `project`. Niche approval of a `submitted` or `shelved` application follows the tenant type stored at that moment. Project approval inserts one `projects` row, sets the application `accepted`, and sends no mail and no join offer. Member and founding niche approvals stay spec 002. `finish_application` returns before the member branch when the stored type is `project`. Shelve is allowed only from `submitted`, stores the director and the time, and sends no mail. A later approve overwrites those decision columns. The public gate treats `shelved` like `submitted`. `accepted` does not block a new niche application.
- **Rationale**: One `approve` action keeps the three niche outcomes and the launch outcome from diverging. The public sentences stay the ones spec 002 fixed.
- **Alternatives considered**: A separate approve button per outcome. Rejected because the tenant type at approval is the outcome.

## Projects and records

- **Decision**: A project belongs to one team. The first type is `external`. Status is `active`, `paused`, or `delivered`. `deleted_at` closes it and list queries omit it. `application_id` is unique and nullable. Contact name and email are required for `external`. The address is the project id. Approval stores a short name from the applicant name, trimmed and lowercased. When that short name is taken on the team, the insert still completes and the stored short name becomes `{slug}-{id}`. A director save of a taken short name is a field error. `github_repo` uses the existing `github_repo()` normalizer and is not copied from the tenant. `opened_by_user_id` is an `i64` column, the same shape as `applications.decided_by_user_id`, with no `BelongsTo` user. `team_records.project_id` is a nullable foreign key. Create and update of a record persist `tenant_id` and `project_id` when each id belongs to the working team. The create job may still write an empty body. This feature does not change that. A tenant domain that equals an admin host or `CRM_HOST` is refused, and the reverse save is refused too.
- **Rationale**: The spec separates the tenant repository from the project repository. The user id types in this codebase do not match a `BelongsTo` user on an `i64` column.
- **Alternatives considered**: A second repository table and a GitHub client. Rejected by the spec. Fixing the empty body on create. Rejected because it is outside the requested behavior.

## Mail and the daily summary

- **Decision**: No mailable sets its own from-address. The process from-address is `MAIL_FROM_NAME` and `MAIL_FROM_ADDRESS`. Production and `.env.example` use W3RD Smith and `smith@W3RD.io`. The receipt is queued after the transaction that first sets `submitted`, to the application email, with the locked sentence, and with no admin link. A niche receipt names the tenant. A launch receipt names the farm. The summary lists only rows still `submitted` inside the window. Shelved rows and older submitted rows stay on `/admin` and are not mailed again. The summary command is scheduled every hour at minute 20 and no-ops until 16:20 in `America/New_York`. The window is the half-open range from yesterday 16:20 Eastern to today 16:20 Eastern. It includes rows with `submitted_at` in that window whose status is still `submitted`. Directors of each open team with at least one such row receive one message. A row is inserted into `application_summaries` only when that mail is queued. The unique pair `(team_id, sent_on)` stops a second send for that Eastern date. A run before 16:20 writes nothing. A missed earlier date is not backfilled. Links for a farm or its child use that farm's `https` origin. Other links use `https://` plus `CRM_HOST`. The link target is `/admin/applications/{id}`. The opener signs in with X when needed, stores the team in the session, and redirects. The handler does not rely on the same request seeing the new team.
- **Rationale**: The framework schedule is UTC. Checking the Eastern clock inside the command keeps 16:20 through daylight-saving time. The ledger is the race backstop. A same-request team switch does not update `resolve_team`, which already ran.
- **Alternatives considered**: A fixed `EDT` or `EST` offset. Rejected because the spec includes the summer hour. One-click approve in the mail. Rejected by the spec. Backfilling a missed day. Rejected by the spec.

## Login blurb

- **Decision**: `teams.login_blurb` is optional text. `/login` on the CRM host shows the primary team's blurb. A farm's `/` and `/login` show that farm's blurb. The director edits the blurb on `/admin/team` for the primary team and for a farm. A child team has no blurb field on that screen.
- **Rationale**: The clarification assigned the CRM blurb to the one team setup already marks primary.
- **Alternatives considered**: A fixed headline on `/login`. Rejected by the clarification.

## W3RD frens dashboard

- **Decision**: On `w3rd.io`, `/admin` for the working team W3RD frens is that team's dashboard. It leads with the counts of unfinished human work and with the items themselves: waiting and shelved applications, approvals still waiting to join, active projects, and open invitations. Completed work is not the focus. The same page for any other working team, and `/admin` on a farm host, stays that team's own admin. No new table and no second priority column are added. `tenants.priority` remains the later agents' token weight and is not the order of this human queue.
- **Rationale**: The repository owner asked that the W3RD.io dashboard serve the directors and members of W3RD frens by showing what they still have to finish.
- **Alternatives considered**: A separate analytics product. Rejected because the records already on `/admin` are the KPIs and the queue. Using `tenants.priority` as the human sort. Rejected because that integer is later LLM attention, not a deadline for a person.

## Seats, username, and priority

- **Decision**: The stored role is `director`. `chairman_id` replaces `founded_by_user_id` and is required. `cmo_id` is nullable and empty means the chairman holds the marketing seat. `users.username` is the X handle and updates on the next sign-in. The superadmin is the `provider_id` that first verified as `drewroberts`. `tenants.priority` is 1 to 100, default 10, editable only by a director of W3RD frens. `primary_tenant_id` is optional and cannot be a domain-less launch tenant. Create migrations `000000`, `000003`, `000008`, and `000009` are edited because this feature is not shipped.
- **Rationale**: The repository owner separated the human chair from the CEO, kept members plural, and asked for one integer the later agents can sort.
- **Alternatives considered**: A `source_team_id` column. Rejected because the parent team is the team that owns `source_tenant_id`, or W3RD frens when that column is empty. A `founder_id` column. Rejected because W3RD Smith is the CEO of every team.

## What this plan does not research

GitHub bots, the Grok API, SwampAgent, and repository constitutions are described in `docs/gitbots.md`. They are not part of this feature.
