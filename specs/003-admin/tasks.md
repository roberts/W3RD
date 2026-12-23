---
description: "Task list for the admin home, farm hosts, launch applications, and projects"
---

# Tasks: Admin

**Input**: Design documents from `/specs/003-admin/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md, `.specify/memory/constitution.md`

**Tests**: Requested by Constitution VI, [plan.md](plan.md), and [quickstart.md](quickstart.md). Write each story's `#[laravel::test]` feature tests first, run them, and see them fail. Then implement that story. Tests use `app.get` and `app.post`, `mail::fake`, and `app.travel_to`. Call the summary action directly. Do not call `schedule:run`. Do not test the router, the schema builder, or the permission package.

**Organization**: Foundation first. Then the P1 stories in the order User Story 1, 2, 3, 4, 5, and 8. Then the P2 stories 6, 7, and 9. User Story 8 stays P1. It follows User Story 5 so a launch approval and a project approval are implemented as two outcomes.

**Status gate**: [spec.md](spec.md) is still Draft. Do not start these tasks, and do not mark any checkbox done, until the repository owner accepts the spec. This command does not implement the feature, does not change application code, and does not change that status. Do not edit `.specify/memory/constitution.md`. Do not unmark tasks in `specs/001-single-db-tenancy/tasks.md` or `specs/002-applications/tasks.md`.

## Authority

Implement [spec.md](spec.md), [data-model.md](data-model.md), [contracts/](contracts/), and [research.md](research.md). The product noun is **team**. The stored team role is `director`. The directors of a team are its Bored of Directors. W3RD Smith is the CEO and is not a user. The primary team is W3RD frens, short name `w3rd-frens`.

Nothing in this feature is shipped. Edit the create migrations named below. Do not add `000018` or `000019`. `migrate:fresh` is not a step in these tasks. Tests already migrate through `refresh_database()`.

Load `.agents/skills/writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `server-rendered-frontend`, and `testing-laravel-rust-apps` before writing the matching code. Confirm each API in the installed Laravel for Rust 0.3 Markdown docs from `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`. Handlers stay resource-oriented (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). A decision that is not one of those verbs gets its own handler module. Policies and factories live in the model file. Inputs use `Valid<T>` as the last handler argument. Actions are plain async functions under `src/actions/`. There is no repository and no service trait.

Screens extend `layouts.app`, use the existing dark shell, and swap the fragment a save changes with HTMX. The public niche fragment stays out of that layout. Read the current time with `laravel::now()`. No mailable sets its own from-address. Application code does not contain `foid.farm` or `fee.farm`. Tests create a farm by inserting a team and setting `admin_host`. The GitHub slug helper keeps the literal `owner/name`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: User-story tasks only (`US1` through `US9`)
- Every task includes a file path

## Path Conventions

- Root application: `src/`, `database/migrations/`, `resources/views/`, `tests/`
- CRM screens follow `docs/frontend.md`
- Signed-in resources named in [contracts/admin.md](contracts/admin.md) live under `/admin`
- `/account`, `/login`, `/`, `/apply`, `/teams`, `/forms`, invitation accept, and join pages stay at the root

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Name the modules later stories fill, without story behavior

- [ ] T001 Declare the handler modules in `src/http/handlers/mod.rs` and add the matching files `src/http/handlers/admin.rs`, `src/http/handlers/account.rs`, `src/http/handlers/farm.rs`, `src/http/handlers/apply.rs`, `src/http/handlers/application_shelves.rs`, `src/http/handlers/email_verifications.rs`, and `src/http/handlers/projects.rs`. Leave each file as an empty module until its story. `email_verifications` is the signed-link resource. `application_shelves` is the shelve resource. The other files stay the plan's resource handlers.
- [ ] T002 [P] Declare `pub mod enrollment`, `pub mod projects`, and `pub mod summaries` in `src/actions/mod.rs`, and add `src/actions/enrollment.rs`, `src/actions/projects.rs`, and `src/actions/summaries.rs`. Export nothing until those tasks add functions.
- [ ] T003 [P] Add empty modules `src/models/project.rs`, `src/models/application_summary.rs`, `src/models/email_verification.rs`, `src/mail/application_received.rs`, `src/mail/application_summary.rs`, `src/mail/email_verification.rs`, and `src/console/summarize_applications.rs`. Declare them from `src/models/mod.rs`, `src/mail/mod.rs`, and `src/console/mod.rs`. Do not register a schedule entry in this task.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Columns, models, the director role, and host selection that every story uses

**Critical**: No user-story work begins until this phase is complete

- [ ] T004 Add nullable unique `User.username` to `database/migrations/0001_01_01_000000_create_users_table.rs`, per [data-model.md](data-model.md) `User.username`. Re-read the installed `migrations.md` while editing the existing `migrate` function. Do not add a second users migration.
- [ ] T005 In `database/migrations/0001_01_01_000003_create_teams_table.rs`, replace `founded_by_user_id` with required `Team.chairman_id` and add nullable `Team.cmo_id`, `Team.enrollment`, `Team.admin_host`, `Team.login_blurb`, and `Team.join_landing`, per [data-model.md](data-model.md). `Team.enrollment` is a string column. The migration does not list the stored names and does not add a Postgres enum. `Team.admin_host` is a unique nullable string. Both user foreign keys restrict on delete.
- [ ] T006 In `database/migrations/0001_01_01_000008_create_tenants_table.rs`, add required `Tenant.priority` with default 10, per [data-model.md](data-model.md) `Tenant.priority`. After the tenants table exists in that same migration, add nullable `Team.primary_tenant_id` and nullable unique `Team.launch_tenant_id` on `teams`. Both restrict on delete. They cannot be created in `000003` because tenants do not exist yet.
- [ ] T007 In `database/migrations/0001_01_01_000009_add_team_source_tenant.rs`, replace the unique pair with a partial unique index on `(Team.chairman_id, source_tenant_id)` where `deleted_at` is null. Re-read the installed `schema.md` and use the partial-index helper when it is present. There is no later migration for this index.
- [ ] T008 [P] Create `database/migrations/0001_01_01_000013_add_launch_columns_to_applications_table.rs` with `pub async fn migrate(tx: &mut Transaction<'_>)`. Add `Application.user_id`, `Application.team_name`, `Application.team_slug`, and `Application.submitted_at`, and make `Application.specialty` and `Application.objective` nullable, per [data-model.md](data-model.md). `Application.user_id` restricts on delete. Do not add a Postgres enum for status.
- [ ] T009 Create `database/migrations/0001_01_01_000014_create_projects_table.rs`, depending on T008. Columns match [data-model.md](data-model.md) `Project.team_id`, `Project.project_type`, `Project.name`, `Project.slug`, `Project.status`, `Project.tenant_id`, `Project.application_id`, `Project.contact_name`, `Project.contact_email`, `Project.github_repo`, `Project.description`, `Project.constitution`, `Project.mvp_requirements`, `Project.target_on`, `Project.opened_at`, `Project.delivered_at`, `Project.opened_by_user_id`, and `Project.deleted_at`. Foreign keys restrict on delete. `Project.application_id` is unique. `Project.slug` is unique with `Project.team_id`. `Project.opened_by_user_id` is `i64` with no foreign key. Status and project type are string columns.
- [ ] T010 Create `database/migrations/0001_01_01_000015_add_project_to_team_records_table.rs`, depending on T009. Add nullable `TeamRecord.project_id`, per [data-model.md](data-model.md), restricting on delete.
- [ ] T011 [P] Create `database/migrations/0001_01_01_000016_create_application_summaries_table.rs`. Columns match [data-model.md](data-model.md) `ApplicationSummary.team_id` and `ApplicationSummary.sent_on`, plus timestamps, with a unique pair on those two columns. `ApplicationSummary.team_id` restricts on delete.
- [ ] T012 [P] Create `database/migrations/0001_01_01_000017_create_email_verifications_table.rs`. Columns match [data-model.md](data-model.md) `EmailVerification.provider`, `EmailVerification.provider_id`, `EmailVerification.name`, `EmailVerification.email`, `EmailVerification.expires_at`, and `EmailVerification.consumed_at`, plus timestamps. The table has no user foreign key.
- [ ] T013 Add `User.username` to the `User` model and factory in `src/models/user.rs`, depending on T004. The factory leaves it empty. The person has no input struct for this column.
- [ ] T014 Update `Team`, `TeamRoleName`, `TeamFactory`, and `TeamPolicy` in `src/models/team.rs`, depending on T005 and T006. The role variant `Director` stores `director`. Map [data-model.md](data-model.md) `Team.chairman_id`, `Team.cmo_id`, `Team.enrollment`, `Team.admin_host`, `Team.login_blurb`, `Team.join_landing`, `Team.launch_tenant_id`, and `Team.primary_tenant_id`. Add a method that derives the source team from `source_tenant_id` and, when that is empty, from the primary team. The primary team has no source. Keep the factory and the policy in this file.
- [ ] T015 Add `Tenant.priority` to `src/models/tenant.rs` and add `Project` beside `Member` and `Founding` on `TenantType` in `src/support/tenancy.rs`, depending on T006. The new variant stores `project`. The factory default for `Tenant.priority` is 10.
- [ ] T016 Extend `Application`, `ApplicationStatus`, and the factory in `src/models/application.rs`, depending on T008. Map `Application.user_id`, `Application.team_name`, `Application.team_slug`, `Application.submitted_at`, `Application.specialty`, and `Application.objective`. `ApplicationStatus` gains `shelved` and `accepted`. `ApplicationForm` gains `launch` beside `niche`. Do not add a `BelongsTo` user for `decided_by_user_id`.
- [ ] T017 [P] Add `Project`, `ProjectStatus`, `ProjectPolicy`, and `ProjectFactory` in `src/models/project.rs`, depending on T009. `ProjectStatus` stores `active`, `paused`, and `delivered`. The policy denies another team's row with `Access::deny_as_not_found`. Factory states cover an active external project, a delivered project, and a closed project. `Project.opened_by_user_id` has no user relation.
- [ ] T018 [P] Add `ApplicationSummary`, its policy, and its factory in `src/models/application_summary.rs`, depending on T011. The factory sets `ApplicationSummary.team_id` and `ApplicationSummary.sent_on`.
- [ ] T019 [P] Add `EmailVerification` and its factory in `src/models/email_verification.rs`, depending on T012. The factory can build an open row and a consumed row.
- [ ] T020 Add optional `TeamRecord.project_id` to `src/models/team_record.rs`, depending on T010, with `belongs_to` Project. The policy still denies another team's row without confirming it exists.
- [ ] T021 Export the new models, factories, policies, and enums from `src/models/mod.rs`, depending on T013 through T020.
- [ ] T022 In `src/actions/tenancy.rs`, store the role string `director`, require `Team.chairman_id` on every team the action creates, and make the creating person a director in that same step. Setup sets `Team.name` and `Team.slug` for the primary team to W3RD frens and `w3rd-frens`, per [data-model.md](data-model.md), and makes the prepared operator its chairman and a director. The last director cannot be demoted or removed. The chairman cannot be demoted or removed until the chair moves. Recognize the superadmin by the linked X `provider_id`, not by `User.username` and not by the mutable handle. Keep `github_repo()` storing `owner/name`. Replace remaining `founded_by_user_id` reads in this file and in `src/actions/applications.rs` with `Team.chairman_id`.
- [ ] T023 Rename team-role checks from owner to director in `src/models/invitation.rs`, `src/models/team.rs`, `src/http/handlers/tenant_approvals.rs`, and the other handlers that call `is_working_owner` or `is_admin_owner`. Point the new names at the functions from T022. Do not edit `.specify/memory/constitution.md`. Do not change the `owner` binding inside `github_repo()` in `src/support/tenancy.rs`.
- [ ] T024 Teach `src/http/middleware/resolve_team.rs` the two host classes from [contracts/admin.md](contracts/admin.md). `CRM_HOST` selects the session team. `Team.admin_host` selects that farm. Any other host, `teams.address`, and `tenants.domain` select no team. In `src/http/handlers/forms.rs`, answer `/forms` only when the host equals `CRM_HOST`, because those routes skip `resolve_team`. A farm host receives the generic refusal and stores nothing.
- [ ] T025 Move the signed-in resource routes in `src/routes/web.rs` under `/admin`, per the path table in [contracts/admin.md](contracts/admin.md). Leave `/`, `/login`, `/account` unwired until its story, `/apply` unwired until its story, `/teams`, `/auth`, `/forms`, `/invitations/{invitation}`, and `/join-offers` at the root. `/admin/teams` stays the superadmin group that already uses `authorize_operator`. Working-team settings are `GET` and `PATCH /admin/team`, handled by the existing team settings actions.
- [ ] T026 Update the existing feature tests for the director role, the primary team name W3RD frens, `Team.chairman_id`, and the `/admin` paths from T025. The files that assert the old words or the old paths include `tests/primary_team.rs`, `tests/teams.rs`, `tests/tenants.rs`, `tests/applications.rs`, `tests/invitations.rs`, `tests/memberships.rs`, `tests/team_lifecycle.rs`, and `tests/team_address.rs`. Follow the Host header style already in `tests/team_address.rs`. Leave `specs/001-single-db-tenancy/` and `specs/002-applications/` unmarked.

**Checkpoint**: A test can create a director, a chairman, a farm host, and a tenant priority. Existing feature tests pass against the renamed role and the moved paths. No story behavior is required yet.

---

## Phase 3: User Story 1 - Open the admin home (Priority: P1) MVP

**Goal**: `/admin` is the working team's home. An intern of that team goes to `/account`. On `w3rd.io`, while the working team is W3RD frens, the superadmin and every director of W3RD frens see unfinished work from every open team. Opening one of those items grants the director role. `/` stays the homepage.

**Independent Test**: Sign in on the CRM host as a director of W3RD frens and open `/admin`. Confirm a priority-20 item from another open team appears before a priority-10 item. Sign in as a member who is not a director and confirm the other team's name is absent. As an intern of the working team, confirm `/admin` sends them to `/account`. Open `/` signed out and signed in. Both visits show the homepage.

### Tests for User Story 1

- [ ] T027 [P] [US1] Write the failing admin-home tests in `tests/admin.rs`. Cover the homepage, the intern redirect, the member and director lists, another team's omitted name, the W3RD frens dashboard order, the role grant, a guessed id, and `/admin/teams` opened by the superadmin without a new role. Use factories. Do not hardcode a farm hostname.

### Implementation for User Story 1

- [ ] T028 [US1] Add `src/http/middleware/redirect_intern.rs`, export it from `src/http/middleware/mod.rs`, and attach it to the `/admin` group in `src/routes/web.rs`. An intern of the working team is redirected to `/account` and receives none of the admin lists. An intern of a farm who is working in a child team as a member or director stays on that child's admin.
- [ ] T029 [US1] Implement `index` in `src/http/handlers/admin.rs` and `resources/views/admin/index.html`, and route `GET /admin` in `src/routes/web.rs`. For any working team other than W3RD frens, list only that team's submitted and shelved applications, approved applications not yet joined, active projects, and tenants. A director also sees open invitations. On the CRM host, while the working team is W3RD frens, the superadmin and every director of W3RD frens see those same unfinished items for every open team. Sort that dashboard by [data-model.md](data-model.md) `Tenant.priority` descending, then oldest, then lower id. An application uses its tenant's priority and `Application.submitted_at`. A project uses its tenant's priority, or 10 when `Project.tenant_id` is null, and `Project.opened_at`. An invitation uses 10 and the time it was created. This constant 10 for a row with no tenant is the task rule from [contracts/admin.md](contracts/admin.md). A member who is not a director sees W3RD frens only. A farm `/admin` and any other working team do not use this order. Counts lead the page. Completed work is not the focus.
- [ ] T030 [US1] Grant the director role from `src/actions/tenancy.rs` when a director of W3RD frens opens an unfinished item that T029 rendered for this session. The open item assigns `director` on that open team, replaces a member or intern role there, leaves `Team.chairman_id` and `Team.cmo_id` unchanged, stores the team in the session, and redirects to the item. The role remains after the item is finished. A guessed id was not rendered, is refused with 404, omits the name, and grants no role. A paused or closed team is not rendered and gains no director. A member who is not a director gains no role. Opening a team from `/admin/teams` still grants no role. Call the action from the application, project, and invitation show handlers only for an id that was rendered.
- [ ] T031 [US1] Update `resources/views/partials/header.html` so members and directors see Admin, Applications, Tenants, Projects, Records, People, and Account. Directors also see Invitations and team settings. Tenant approval is visible only to a director of W3RD frens on the CRM host. `/admin/teams` is visible only to the superadmin on the CRM host.
- [ ] T032 [US1] Show and save `Tenant.priority` on the tenant edit screen in `src/http/handlers/tenants.rs` and `resources/views/tenants/edit.html`. Only a director of W3RD frens can change it, including while the working team is another team. A posted value from anyone else is refused and is omitted from the page other teams see. Members of W3RD frens can see the number. The value stays the integer defined for `Tenant.priority`.
- [ ] T033 [US1] Keep `GET /` on `src/http/handlers/welcome.rs` for a guest and for a signed-in person, with no role redirect. On the CRM host the page includes `CRM run by W3RD Smith`. On a farm host, `src/http/handlers/farm.rs` and `resources/views/farms/home.html` render that farm's name and a link to `/login`. The role redirect stays out of this action.

**Checkpoint**: User Story 1 works on its own. A director of W3RD frens can see and open another open team's unfinished item. A member cannot. An intern reaches `/account`.

---

## Phase 4: User Story 2 - Sign in on each host (Priority: P1)

**Goal**: Each host has a login page and an X button. A session does not cross hosts. `w3rd.io` leaves a session only for W3RD frens, an invitation to W3RD frens, or the superadmin. A finished join for a team with no farm host ends the session on that team's landing page.

**Independent Test**: Open `/login` on the CRM host and see the primary team's blurb and the X button. Open `/login` on a farm and see that farm's blurb. Sign in as an intern and land on `/account`, then open `/` and see the homepage. Confirm a session on one farm host does not open another host.

### Tests for User Story 2

- [ ] T034 [P] [US2] Write the failing sign-in tests in `tests/auth.rs` for the blurb, the one-time role landing, a signed-in visit to `/login`, a session that stays on its host, no CRM session for a farm-only person, the username collision, and the join landing.
- [ ] T035 [P] [US2] Extend `tests/team_address.rs` so an unknown host, `teams.address`, and `tenants.domain` select no team and the body omits the team name. An admin host selects that farm.

### Implementation for User Story 2

- [ ] T036 [US2] Render `Team.login_blurb` from `src/http/handlers/login.rs` and `resources/views/auth/login.html`. The CRM host shows the primary team's blurb. A farm shows its own blurb on `/login` and on the farm homepage from T033. Remove `RedirectIfAuthenticated` from `GET /login` in `src/routes/web.rs` so a signed-in person sees the same page. The page has the X button and no password field.
- [ ] T037 [US2] After X returns in `src/http/handlers/social.rs`, finish an invitation or a join that is already in progress before any role landing. Otherwise land by the role table in [contracts/admin.md](contracts/admin.md): member or director of the remembered team to `/admin`, the only such team to `/admin`, the farm role to the farm's `/admin`, more than one child team to `/account`, and intern only to `/account`. A later `GET /` stays the homepage. On the CRM host, leave a session only for a director, member, or intern of W3RD frens, for an invitation to W3RD frens, or for the superadmin. Cookies stay host-only.
- [ ] T038 [US2] When X sign-in stores `provider_id`, set `User.username` in `src/actions/tenancy.rs` from the handle X returns. The person cannot type a different value. On the next sign-in, replace it with the handle X returns. When that handle is already another user's `User.username`, the signing-in user takes it and the other user stores the temporary value from [data-model.md](data-model.md) `User.username`. The change sends no mail, does not move the superadmin seat, and does not rewrite an application's stored `x_username`. `users.name` stays the display name.
- [ ] T039 [US2] Finish a join that is already in progress for a team with no `Team.admin_host` in `src/http/handlers/join_offer_completions.rs`. When that person is outside W3RD frens, end the session and render `Team.join_landing` in `resources/views/farms/joined.html`, including the team name and no admin records. Empty `Team.join_landing` renders `You joined {team display name}.` The next request is the public welcome. An invitation to W3RD frens still leaves a session. A join on a farm host still finishes on that farm.
- [ ] T040 [US2] Save working-team settings from `src/http/handlers/teams.rs` at `/admin/team` and `resources/views/teams/edit.html`. A director can edit the fields [contracts/admin.md](contracts/admin.md) allows for that team: `Team.login_blurb`, `Team.join_landing`, `Team.enrollment`, `Team.admin_host`, `Team.launch_tenant_id`, `Team.primary_tenant_id`, `Team.chairman_id`, and `Team.cmo_id`. Enforce the column rules in [data-model.md](data-model.md) by citing those fields in the input. A posted `Team.join_landing` on a team that has `Team.admin_host` is refused. Only the current chairman may name another director as chairman. Empty `Team.cmo_id` means the chairman holds the seat. Clearing the seat, or removing that person, sets `Team.cmo_id` null. The assignee is already a member or director. Deleting a user who is still a chairman is refused.

**Checkpoint**: User Stories 1 and 2 both work. A person signs in on one host, sees that host's blurb, and does not carry the session to another host.

---

## Phase 5: User Story 3 - Update a name and switch teams (Priority: P1)

**Goal**: `/account` edits the display name. The switcher lists the open teams that this host and this person may work in.

**Independent Test**: Change the display name and confirm later pages show it. Confirm the email is unchanged. On the CRM host, switch from W3RD frens to a second open team the person belongs to and confirm `/admin` shows only that second team. On a farm host, confirm the switch lists that farm and its child team and omits the other farm's child.

### Tests for User Story 3

- [ ] T041 [P] [US3] Write the failing account and switcher tests in `tests/account.rs`. Cover the display name, the unchanged email and X account, the CRM switcher, the superadmin's list of every open team, the farm switcher, paused and closed teams omitted from the menu, and the intern's link to `/apply`.

### Implementation for User Story 3

- [ ] T042 [US3] Implement `show` and `update` in `src/http/handlers/account.rs`, `resources/views/account/show.html`, and `GET` plus `PATCH /account` in `src/routes/web.rs`. The input updates `users.name` only. The page shows the email and the linked X account and does not save either.
- [ ] T043 [US3] Filter the team switcher in `src/http/handlers/current_team.rs` and `resources/views/teams/switcher.html` by the host. On the CRM host the list is the open teams the person belongs to, and for the superadmin every open team. On a farm host the list is that farm and the open child teams whose source tenant belongs to that farm, and only those the person belongs to. The superadmin on a farm host is limited to teams they belong to. Paused and closed teams are omitted. Store the chosen team in the session and redirect. Do not expect `resolve_team` to see the new team on the same request.
- [ ] T044 [US3] On an open farm, the account page from T042 links to `/apply` and shows that person's launch application for that farm. The launch form itself arrives in User Story 5. This task only renders the link and the application state when a row exists.

**Checkpoint**: User Stories 1 through 3 work. The account name saves, and each host offers only the teams it administers.

---

## Phase 6: User Story 4 - Enroll on an open team (Priority: P1)

**Goal**: An open farm adds the intern role when a person with an email has no role there. A missing email sends one verification message and creates no user until the link is opened. The CRM host does not enroll strangers.

**Independent Test**: On an open farm, sign in with an X account that has an email and no role. Confirm one user and one intern role, and a second sign-in adds nothing. On the CRM host, an unknown X account creates no user.

### Tests for User Story 4

- [ ] T045 [P] [US4] Write the failing enrollment tests in `tests/launch.rs`. Cover a new intern, no demotion of a member or director, a second sign-in, a paused or closed farm, a missing email, the verification link, an email already on another X account, an expired or consumed link, and `/apply` on the CRM host. Fake mail. Assert the configured from-address.

### Implementation for User Story 4

- [ ] T046 [US4] Implement open-farm enrollment in `src/actions/enrollment.rs` and call it from `src/http/handlers/social.rs`. `Team.enrollment` of `open` on an open farm adds the intern role only when the person has no role on that team. A member or director stays as they are. A paused or closed farm adds no intern. A person with no role there returns to `/`. A current member or director of that farm still reaches `/admin`. An existing intern still reaches `/account`. The CRM host does not enroll a stranger.
- [ ] T047 [US4] Implement `create` and `store` for `/apply/email` in `src/http/handlers/apply.rs` and `resources/views/apply/email.html`. When X returns no email, store an `EmailVerification` for `EmailVerification.provider`, `EmailVerification.provider_id`, `EmailVerification.name`, and `EmailVerification.email`, and set `EmailVerification.expires_at` 24 hours out. Queue `src/mail/email_verification.rs` to that address. The mailable does not set its own from-address. No user exists yet. Pace the send with `rate_limit::attempt` and `Limit::per_hour(10)` inside the handler. An email already stored for a different X account is refused.
- [ ] T048 [US4] Implement `show` in `src/http/handlers/email_verifications.rs` for the signed link, and register it in `src/routes/web.rs` with `ValidateSignature`. Opening a live link sets `EmailVerification.consumed_at`, creates the user with that email and that X account, and adds the intern role when they have no role. A second open does nothing. An expired or consumed link creates no user. A different X account does not receive the email. The same X account, after signing in again, receives the verified email.
- [ ] T049 [US4] On the CRM host, `GET` and `POST` of `/apply` and `/apply/email` in `src/routes/web.rs` are 404 and send no mail.

**Checkpoint**: User Story 4 works. An open farm can enroll an intern, and a missing email becomes a user only after the link is opened.

---

## Phase 7: User Story 5 - Apply to launch a team (Priority: P1)

**Goal**: A signed-in person on an open farm submits a launch application. Approval creates one founded invite-only team, with the applicant as chairman and a director, and sends no join message.

**Independent Test**: Submit a free short name and confirm one submitted launch application and the account's name and email. Submit a taken short name and confirm nothing is stored. Approve a free short name and confirm one invite-only team, the applicant as its chairman and a director, the farm role unchanged, and no join message.

### Tests for User Story 5

- [ ] T050 [US5] Extend `tests/launch.rs` with the failing launch tests. Cover the form fields, a guest redirected to `/login`, a stored application, a taken short name, one waiting application per farm, a second farm, approval, a director-changed short name, a refused taken short name, the child team's settings, a second launch while the child is open or paused, a new team after the child is closed, decline, and the public niche form hidden for the launch tenant.

### Implementation for User Story 5

- [ ] T051 [US5] Implement `create` and `store` for `/apply` in `src/http/handlers/apply.rs` and `resources/views/apply/form.html`. The form asks for the display name, the short name, and the pitch. It does not ask for the person's name or email. Store `Application.user_id`, `Application.team_name`, `Application.team_slug`, and the pitch on the farm's `Team.launch_tenant_id`. Copy the account name and email. Set `Application.submitted_at` only when the status first becomes `submitted`. `Application.specialty` and `Application.objective` stay null. A short name already in `teams.slug` stores nothing. A repeated display name is allowed. A second submitted or shelved launch for the same person and launch tenant stores nothing. The other farm is a different launch tenant and may store its own row.
- [ ] T052 [US5] Approve a launch application from `src/actions/applications.rs`, called by the existing approval handler. Create one founded invite-only team, set `source_tenant_id` and `Team.chairman_id` to the applicant, give the applicant the director role, keep the farm role, set the application joined, and send no join message. The director may replace `Application.team_slug` with another free short name before approval. A taken short name refuses approval, leaves the application submitted, and adds no suffix. Decline stores the director and the time, creates no team, and sends no message. The partial unique index from T007 allows another team after the child is closed. Spec 002 public founding still refuses a second team in its own action.
- [ ] T053 [US5] While that child team is open or paused, a later `/apply` or approval for the same person and launch tenant stores nothing. After the child is closed, a new approval may create another team and the closed row stays. In `src/http/handlers/teams.rs`, a child team's director may change `Team.name`, `Team.slug`, `teams.address`, and `Team.join_landing`. Posted `Team.enrollment`, `Team.login_blurb`, and `Team.admin_host` are refused. `Team.admin_host` also refuses the CRM host, another admin host, any `tenants.domain`, a `www` prefix, a scheme, and a path. Saving a tenant domain refuses an admin host and the CRM host.
- [ ] T054 [US5] In `src/http/handlers/forms.rs`, a launch tenant with no public domain does not render the niche form. The response stores nothing.

**Checkpoint**: User Story 5 works. A farm can approve one launched team, and a second launch waits until that child is closed.

---

## Phase 8: User Story 8 - Approve an application as a project (Priority: P1)

**Goal**: A niche application whose tenant type at approval is project becomes one project. The application is accepted. No user, role, join message, or team is created.

**Independent Test**: Set a tenant's type to project, approve a submitted niche application, and confirm one project, status accepted, no user, and no team. Approve a launch application on the same day and confirm that path creates a team and no project.

### Tests for User Story 8

- [ ] T055 [P] [US8] Write the failing project-approval tests in `tests/projects.rs`. Cover the project type, one project, no user and no mail, member and founding approval unchanged, a new niche application after `accepted`, the stored type after the tenant type changes, a member refused, and two directors with the first decision standing. Include a taken starting short name that still creates the project.

### Implementation for User Story 8

- [ ] T056 [US8] Add `project` to the tenant type select in `src/http/handlers/tenants.rs`, `src/http/handlers/tenant_approvals.rs`, `resources/views/tenants/edit.html`, and the tenant approval view. A later approval reads the type stored on the tenant at that moment. Changing the type afterward leaves `tenant_type_at_approval` as it was.
- [ ] T057 [US8] In `src/actions/applications.rs`, handle `TenantType::Project` before the member branch. Create one project through `src/actions/projects.rs` for `Project.team_id`, `Project.project_type` of `external`, `Project.name`, `Project.slug`, `Project.contact_name`, `Project.contact_email`, `Project.description`, `Project.tenant_id`, `Project.application_id`, and `Project.opened_at`. Copy the niche brief into `Project.description` only. Leave `Project.github_repo`, `Project.constitution`, and `Project.mvp_requirements` empty. `Project.opened_by_user_id` stores the director as `i64`. Start `Project.slug` from the applicant name, trimmed and lowercased. When that short name is taken, store `{slug}-{id}` after insert and still mark the application accepted. Set the application accepted and copy `tenant_type_at_approval`. Create no user, role, team, or mail. Member and founding approval stay spec 002. A second approval does not create a second project.

**Checkpoint**: User Story 8 works. Project approval and launch approval do not interfere.

---

## Phase 9: User Story 6 - Shelve an application (Priority: P2)

**Goal**: A director can shelve a submitted application. It stays on `/admin`, sends no mail, and still blocks a duplicate until it is approved or declined.

**Independent Test**: Shelve a submitted niche application and confirm no account and no mail. Confirm a second public submission for that email and tenant stores nothing. Approve a shelved member-type application and confirm spec 002's join message.

### Tests for User Story 6

- [ ] T058 [P] [US6] Write the failing shelve tests in `tests/applications.rs`. Cover a submitted row, a started row left unchanged, a member's 403, an intern sent to `/account`, another team's 404 without the application's details, a shelved niche form, a shelved launch, and approve or decline from shelved.

### Implementation for User Story 6

- [ ] T059 [US6] Implement `store` in `src/http/handlers/application_shelves.rs` and route `POST /admin/application-shelves/{application}` in `src/routes/web.rs`. A director of the working team shelves a `submitted` application, stores `decided_by_user_id` and `decided_at`, and sends no mail. Any other status stays as it is. A member receives 403 and can still open the application. Another team's id is 404 and the body omits the application's details, except the dashboard grant from T030.
- [ ] T060 [US6] In `src/http/handlers/forms.rs`, treat `shelved` like `submitted`: store nothing and show `This application has already been submitted and is in the approval process.` `accepted`, `declined`, and `joined` do not block a new niche application. In `src/actions/applications.rs`, approve and decline may start from `shelved` as well as `submitted`, and a later decision overwrites `decided_by_user_id` and `decided_at`. A shelved launch still follows User Story 5.

**Checkpoint**: User Story 6 works. A shelved application remains on `/admin` and is still one application.

---

## Phase 10: User Story 7 - Receive a receipt and a daily director summary (Priority: P2)

**Goal**: The first time an application becomes submitted, the applicant receives one receipt. At 4:20pm Eastern, each current director of an open team with a still-submitted row in that window receives one summary.

**Independent Test**: Submit one niche application and one launch application. Confirm the niche receipt names the tenant, the launch receipt names the farm, and both are from the configured from-address. Travel to 16:20 `America/New_York` and confirm each director receives one summary. A shelved row is absent. A farm link uses the farm origin.

### Tests for User Story 7

- [ ] T061 [P] [US7] Write the failing summary tests in `tests/application_summaries.rs`. Call the action with `app.travel_to`. Cover the time before 16:20 Eastern, the half-open window, directors only, a shelved row, an older submitted row, a farm origin, the CRM origin, a second run on the same Eastern date, a missed earlier date, and a paused team. Do not call `schedule:run`.
- [ ] T062 [P] [US7] Update `tests/forms.rs` so the niche submit expects the one receipt from [contracts/mail.md](contracts/mail.md). The current `mail.assert_nothing_sent()` assertion changes in this task.

### Implementation for User Story 7

- [ ] T063 [US7] Queue `src/mail/application_received.rs` from the transaction that first sets `submitted`, in `src/actions/applications.rs` for niche step 2 and for the launch store from T051. The sentence is `We received your application to {name}. It is in review.` A niche receipt uses the tenant display name. A launch receipt uses the farm display name and does not name the requested team. The body has no admin link. A later post, a shelve, a decline, a project acceptance, and a launch approval send no second receipt. The mailable does not set its own from-address.
- [ ] T064 [US7] Implement the summary action in `src/actions/summaries.rs`, the command `summarize_applications` in `src/console/summarize_applications.rs`, and an hourly schedule at minute 20 in `src/console/mod.rs`. The action returns immediately until 16:20 in `America/New_York`, including the summer hour and weekends. The window is half-open from yesterday 16:20 Eastern to today 16:20 Eastern, using `Application.submitted_at` and status `submitted`. Each current director of an open team with at least one such row receives `src/mail/application_summary.rs`. Insert `ApplicationSummary.team_id` and `ApplicationSummary.sent_on` only when that mail is queued. A team with nothing to send, a paused or closed team, and a run before 16:20 write no row. A missed earlier date is not backfilled. The mailable does not set its own from-address.
- [ ] T065 [US7] Build each summary link as `https://` plus the farm `Team.admin_host` for that farm or its child team, and `https://` plus `CRM_HOST` for every other team. The path is `/admin/applications/{id}`. In the application show handler, a signed-in director who belongs to the team and may administer it on this host stores that team in the session and redirects to the same path. A person with no role on the team is refused, and the body omits the application name and the team name. An invitation or a join already in progress still finishes first.

**Checkpoint**: User Story 7 works. Applicants receive one receipt. Directors receive one daily summary for the window, and the backlog stays on `/admin`.

---

## Phase 11: User Story 9 - Keep a project (Priority: P2)

**Goal**: A director can open a project by hand, edit it, pause it, mark it delivered, and close it. A member can read it. A working record can name it.

**Independent Test**: Open a project by hand with a pasted GitHub address and confirm the stored repository is `owner/name`. Edit the constitution and the MVP requirements. Mark it delivered, close it, and confirm it stays stored and leaves the ordinary list. A member can read it. An intern is sent to `/account`.

### Tests for User Story 9

- [ ] T066 [US9] Extend `tests/projects.rs` with the failing project-page tests. Cover a hand-opened project, the GitHub slug, a director edit, a taken short name on save, pause and deliver, close, a member's read and refused edit, an intern redirect, another team's 404, and a working record that names the project.

### Implementation for User Story 9

- [ ] T067 [US9] Implement `index`, `create`, `store`, `show`, `edit`, `update`, and `destroy` in `src/http/handlers/projects.rs`, the views under `resources/views/projects/`, and the `/admin/projects` routes in `src/routes/web.rs`. A hand-opened project sets `Project.team_id`, `Project.project_type` of `external`, and null `Project.application_id`. `Project.tenant_id` is optional and must belong to the team. `update` edits `Project.name`, `Project.slug`, `Project.contact_name`, `Project.contact_email`, `Project.github_repo`, `Project.description`, `Project.constitution`, `Project.mvp_requirements`, `Project.target_on`, and `Project.status`. A taken `Project.slug` on save is a field error and leaves the first project unchanged. `Project.github_repo` uses the existing `github_repo()` normalizer, and an empty value stays empty. The page shows the tenant repository and `Project.github_repo` as separate facts. `Project.delivered_at` is set when `Project.status` becomes `delivered` and cleared when it leaves `delivered`. `destroy` sets `Project.deleted_at`. Ordinary lists and the admin home omit closed projects. A member can read and cannot update or destroy. Another team's id is 404 and omits the contact, the constitution, and the repository, except the dashboard grant from T030.
- [ ] T068 [US9] Accept an optional `TeamRecord.project_id` on create and update in `src/http/handlers/team_records.rs`. Store it when the project belongs to the working team. A project from another team is refused. Create still stores the title and may store an empty body. An intern does not open the record screen.

**Checkpoint**: All nine stories work. A project can be opened by hand, edited, delivered, and closed without losing the row.

---

## Phase 12: Polish & Cross-Cutting Concerns

**Purpose**: Prove the quickstart and leave the spec Draft

- [ ] T069 [P] Search `src/` and confirm it contains no `foid.farm` or `fee.farm` string. Farm hosts in tests are values written on `Team.admin_host`.
- [ ] T070 Run the quickstart commands from `specs/003-admin/quickstart.md`: `cargo test --no-fail-fast --test admin --test account --test launch --test projects --test application_summaries --test forms --test applications --test team_address`, then `cargo clippy --all-targets -- -D warnings`, then `cargo fmt --check`. `--no-fail-fast` comes before `--`.
- [ ] T071 Confirm [spec.md](spec.md) still says Draft. Confirm no checkbox in `specs/001-single-db-tenancy/tasks.md` or `specs/002-applications/tasks.md` was changed by this feature. Do not commit and do not open a pull request unless the repository owner asks.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies.
- **Foundational (Phase 2)**: Depends on Setup. Blocks every user story.
- **User Stories (Phase 3+)**: Depend on Foundational. P1 stories follow User Story 1, 2, 3, 4, 5, then 8. P2 stories follow.
- **Polish (Phase 12)**: Depends on the stories being completed.

### User Story Dependencies

- **User Story 1 (P1)**: Starts after Foundational. No dependency on later stories. Its tests create shelved applications and projects through factories.
- **User Story 2 (P1)**: Starts after Foundational. Uses the admin home and the homepage from User Story 1.
- **User Story 3 (P1)**: Starts after User Story 2 so the session and the host switcher exist. The `/apply` link does not require the form.
- **User Story 4 (P1)**: Starts after User Story 2 so farm sign-in exists.
- **User Story 5 (P1)**: Starts after User Story 4 so the applicant can be an intern. Approval uses the chairman rule from Foundational.
- **User Story 8 (P1)**: Starts after Foundational. The launch comparison in its test is meaningful after User Story 5. Member and founding approval stay the existing actions.
- **User Story 6 (P2)**: Starts after Foundational. The shelved status already exists. Approve-from-shelved for a project is proven with User Story 8. Approve-from-shelved for a launch is proven with User Story 5.
- **User Story 7 (P2)**: The niche receipt starts after Foundational. The launch receipt depends on User Story 5. The summary's shelved omission is proven with User Story 6.
- **User Story 9 (P2)**: Starts after User Story 8 so a project created from an application can be edited. A hand-opened project does not need User Story 8.

### Within Each User Story

- Tests are written and fail before that story's implementation.
- Schema and models from Foundational come before actions.
- Actions come before the handlers that call them.
- A story is checked on its own before the next story begins.

### Parallel Opportunities

- T002 and T003 can run together.
- T008, T011, and T012 touch different migration files and can run together after T007.
- T017, T018, and T019 can run together after their migrations.
- T034 and T035 can run together.
- T061 and T062 can run together.
- T069 can run beside the documentation check in T071 after the code tasks are done.

---

## Parallel Example: User Story 1

```bash
# Write the failing story test first:
Task: "T027 [US1] Write the failing admin-home tests in tests/admin.rs"

# After it fails, the implementation tasks are sequential in one story:
Task: "T028 [US1] Add the intern redirect in src/http/middleware/redirect_intern.rs"
Task: "T029 [US1] Implement GET /admin in src/http/handlers/admin.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3.
3. Stop and run `cargo test --test admin`.
4. The admin home, the homepage, and the W3RD frens dashboard are then visible.

### Incremental Delivery

1. Foundation, then User Story 1, is the admin-home MVP.
2. User Stories 2, 3, 4, and 5 add hosts, account, enrollment, and launch.
3. User Story 8 adds the project outcome.
4. User Stories 6, 7, and 9 add shelve, mail, and project keeping.
5. Each story is checked on its own before the next one starts.

### Parallel Team Strategy

After Foundational:

- One developer can take User Story 1 and then User Story 2.
- Another can prepare User Story 8's project model use only after Foundational, and should wait to compare with launch until User Story 5 is done.
- User Story 7's summary file can be written beside User Story 6, then wired to launch after User Story 5.

---

## Notes

- [P] means a different file and no unfinished dependency.
- Story labels map to [spec.md](spec.md). User Story 8 is P1 and is implemented before the P2 stories.
- Field rules live in [data-model.md](data-model.md). A task cites `Entity.field` instead of copying those rules.
- Do not commit unless the repository owner asks.
- Leave [spec.md](spec.md) Draft until the repository owner accepts it.
