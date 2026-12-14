# Tasks: Single-Database Multi-Tenancy

**Input**: Design documents from `/specs/001-single-db-tenancy/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/, quickstart.md, `.specify/memory/constitution.md` (2.5.0)

**Tests**: Constitution principle VI and spec success criteria SC-003, SC-005, SC-006, and SC-009 through SC-013 require feature tests of this application's behavior. The spec does not request test-first development. Write each story's tests after its behavior, in the same story, and prove the story before its checkpoint.

**Organization**: Tasks are grouped by user story so each story can be implemented and tested on its own.

**Status gate**: `spec.md` is Draft. Constitution principle I forbids application code, migrations applied to a shared database, and a pull request for this feature until the status is no longer Draft and the owner has accepted the spec. This task list may be reviewed while the spec is Draft.

## Authority

Implement [spec.md](spec.md) (amended 2026-12-14) and constitution principles III and VIII. The product noun is **team**. A **tenant** is a customer inside exactly one team. A screen may label a tenant as a brand. Spatie's team is this product team: `model_has_roles.team_id` references `teams.id`. Enable Spatie teams in application config before the first permission migration. A fresh database does not use `permission:setup-teams`.

`plan.md`, `research.md`, `data-model.md`, `contracts/`, and `quickstart.md` still describe the earlier clan, client, host-selected tenancy, per-client role, and separate delete action. Where a task cites one of those fields, the citation is the trace to the earlier document. The behavior to build is the behavior named in that task and in `spec.md`.

Build these stored shapes:

- `teams` is the product team and the Spatie team. Hand-created teams and the primary team are `ordinary`. A founding result is `founded`. The primary team is the one row with the primary mark, created by setup, owned by the prepared operator.
- `tenants.team_id` is required. There is no `clients` table and no second Spatie team per tenant.
- Roles are the global roles `owner`, `member`, and `intern`. One person holds one role on a team. The permission grid belongs to the role and is the same on every team. This feature writes no per-person permission grants.
- The usual tenant type is `member`. The founding tenant type is `founding`. A later project type is reserved and adds no membership here.
- Unavailable is `suspended_at` on the team. Close of a team or a tenant, and the end of a membership or an invitation, are soft deletes (`deleted_at`). Making a team available clears `suspended_at` and leaves a close in place. The primary team cannot be closed.
- The signed-in CRM uses the remembered working team on the CRM host. A team's address is an admin field. An address that is not the CRM selects no team. Public application forms belong to `specs/002-applications`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: Which user story this task belongs to (US1 through US7)
- Every task includes a file path

## Path Conventions

- Root Laravel Rust application: `src/`, `database/`, `resources/views/`, `tests/`
- UI is Jinja, HTMX, and Alpine.js under `docs/frontend.md`. No Inertia, React, Vue, or Svelte pages.
- Resource handlers use `index`, `show`, `create`, `store`, `edit`, `update`, and `destroy`. `destroy` keeps the stored row.
- Confirm schema and auth APIs in the installed Laravel for Rust docs before writing them. Use `.agents/skills/writing-laravel-rust-apps`, `database-and-models`, `auth-and-authorization`, `validation-and-input`, `server-rendered-frontend`, and `testing-laravel-rust-apps`.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Add the permission crate and the tenancy settings the later migrations read

- [ ] T001 Add `spatie-laravel-permission = "0.1.4"` to `Cargo.toml`
- [ ] T002 [P] Add the tenancy settings struct in `src/config/tenancy.rs` and export it from `src/config/mod.rs`, covering the CRM host, the operator email setting, and the guard name `web`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The shared team store, global roles, working-team context, and X sign-in that every story uses

**⚠️ CRITICAL**: No user story work begins until this phase is complete

- [ ] T003 Register `spatie_permission::service_provider::<User, spatie_permission::TeamRole>()` in `src/app.rs` and set `PermissionConfig.teams = true` in that same configure path before any permission migration runs
- [ ] T004 Create the product `teams` table in `database/migrations/0001_01_01_000003_create_teams_table.rs` with `id`, `name`, unique `slug`, unique nullable `address`, `team_type`, `is_primary`, nullable `suspended_at`, `soft_deletes()` (`deleted_at`), nullable `founded_by_user_id`, and timestamps. `name` may repeat. `slug` is unique across the product. `team_type` allows `ordinary` and `founded`, default `ordinary`. `suspended_at` is the operator pause from `data-model.md` `tenants.suspended_at` and is a separate column from `deleted_at`. This table replaces `data-model.md` `tenants.id`, `tenants.name`, `tenants.slug`, `tenants.domain`, `tenants.is_primary`, `tenants.clan_type`, `tenants.founded_by_user_id`, `tenants.created_at`, and `tenants.updated_at` as the team record. Do not add `data-model.md` `teams.tenant_id` or `teams.client_id`. Timestamps follow `data-model.md` `teams.created_at` and `teams.updated_at`. `teams.id` remains the value stored in Spatie `team_id`. Leave `source_tenant_id` for T032
- [ ] T005 [P] Add the X identity columns in `database/migrations/0001_01_01_000004_add_x_identity_to_users_table.rs`: provider name and provider id, unique together, with the existing `users.password` column left in place
- [ ] T006 Create the Spatie tables by calling `spatie_permission::migrate` from `database/migrations/0001_01_01_000005_create_permission_tables.rs`. This migration depends on T003. Keep the crate columns cited in `data-model.md` for `permissions.id`, `permissions.name`, `permissions.guard_name`, `permissions.created_at`, `permissions.updated_at`, `roles.id`, `roles.name`, `roles.guard_name`, `roles.team_id`, `roles.created_at`, `roles.updated_at`, `role_has_permissions.permission_id`, `role_has_permissions.role_id`, `model_has_roles.team_id`, `model_has_roles.role_id`, `model_has_roles.model_id`, `model_has_roles.model_type`, `model_has_permissions.team_id`, and `model_has_permissions.permission_id`. Global roles keep `roles.team_id` null
- [ ] T007 Add foreign keys from `roles.team_id`, `model_has_roles.team_id`, and `model_has_permissions.team_id` to `teams.id` in `database/migrations/0001_01_01_000006_add_permission_team_foreign_keys.rs`, and add nullable `deleted_at` on `model_has_roles` so an ended membership stays stored. Application checks treat a `model_has_roles` row with `deleted_at` set as ended
- [ ] T008 Add the `Team` model, factory, and policy shell in `src/models/team.rs` and export it from `src/models/mod.rs`. The factory flag `is_primary` marks the primary team. Team-owned models added later expose `query_for_current()` beside their policy and factory and filter on the working `team_id`
- [ ] T009 [P] Set `#[model(table = "users", morph = "user")]` on `User` in `src/models/user.rs`, map the X identity columns from T005, and keep `password` and `remember_token` on `#[serde(skip)]`. `data-model.md` users have no `tenant_id`. This feature does not remove user rows
- [ ] T010 Seed the global roles `owner`, `member`, and `intern` and their shared permission grid in `database/seeders/mod.rs`. Permissions are `team.view`, `team.update`, `team.close`, `tenant.view`, `tenant.update`, `tenant.close`, `record.create`, `record.update`, `membership.view`, `membership.invite`, `membership.remove`, `membership.promote`, `invitation.view`, `invitation.revoke`, `application.view`, `application.approve`, `comment.view`, `comment.create`, and `team.manage`. Owner receives every permission except `team.manage`. Member receives `team.view`, `tenant.view`, `record.create`, `record.update`, `membership.view`, `application.view`, `comment.view`, and `comment.create`. Intern receives `team.view`, `tenant.view`, `application.view`, `comment.view`, and `comment.create`. This seed replaces the `data-model.md` `permissions.name` list and the `role_has_permissions` seed. `team.manage` replaces `tenant.manage` as the operator ability. Seed no `model_has_permissions` rows. The seeder is idempotent. Comment threads, scores, ranks, badges, boards, and gigs have no screens in this feature
- [ ] T011 Extend `database/seeders/mod.rs` so setup creates one `ordinary` primary team and assigns `owner` on that `teams.id` to the configured operator, in one transaction. The deployment operator is drew@drewroberts.com, X @drewroberts. The source reads the operator email from `src/config/tenancy.rs`. A team a person creates never receives the primary mark. The seed assigns no role on a customer team
- [ ] T012 Select the working team in `src/http/middleware/resolve_team.rs`, register that middleware from `src/app.rs`, and export it from `src/http/middleware/mod.rs`. On the CRM host, use the session's remembered team when the signed-in person holds a role on that open team. A person with one open team is placed there. A non-CRM host leaves the working team empty, including the primary team, and the response does not confirm that a customer exists. While `teams` has no rows, leave scoping off so setup can create the primary team. After a team exists, a request with no working team reads no customer rows and stores nothing. Context keys are `team_id` and `team_scope`. This replaces `data-model.md` context keys `tenant_id`, `client_id`, `tenant_host_primary`, and `tenant_scope`, and it replaces the host order in `contracts/tenant-resolution.md`. A queued job dispatched from the request inherits the context. Work that must keep the context uses `laravel::task::spawn`
- [ ] T013 Add X-only sign-in in `src/app.rs` and `src/routes/web.rs`, with the screen in `resources/views/auth/login.html`, following the installed `social-login.md`. X is a custom provider. The identity is the provider name plus the provider id from T005. A stored password is never accepted as a sign-in. `src/routes/web.rs` has no public registration route

**Checkpoint**: Primary team exists, roles exist, a person can sign in with X, and a request either has one working team or an empty customer scope

---

## Phase 3: User Story 1 - Create a team and keep its information private (Priority: P1) 🎯 MVP

**Goal**: A signed-in person creates an ordinary team, becomes its owner, works in it, and a person working in another team cannot see or change it

**Independent Test**: Create two teams owned by different people. From the second, open, list, and change the first. The response refuses access and does not confirm that the first team exists

### Implementation for User Story 1

- [ ] T014 [US1] Implement `create_team` in `src/actions/tenancy.rs` so one transaction inserts an `ordinary` team with `is_primary` false, assigns global role `owner` on that `teams.id`, and remembers that team when the person was working in none. A duplicate `slug` is refused. A duplicate `name` is allowed. Spec FR-001, FR-002, and FR-019
- [ ] T015 [P] [US1] Enforce the working-team boundary in `TeamPolicy` in `src/models/team.rs`. A request for a team other than the working team returns 404, and the body omits that team's name. Spec FR-003 and FR-004
- [ ] T016 [P] [US1] Add the team screens in `resources/views/teams/index.html`, `resources/views/teams/create.html`, and `resources/views/teams/show.html`, and show only the working team's identity in `resources/views/layouts/app.html`. Follow `docs/frontend.md`
- [ ] T017 [US1] Add `index`, `create`, `store`, and `show` in `src/http/handlers/teams.rs`, export the module from `src/http/handlers/mod.rs`, and register the routes in `src/routes/web.rs`. Lists and counts include only the working team. Spec FR-005
- [ ] T018 [US1] Cover create, duplicate short name, shared display name, and cross-team refusal in `tests/teams.rs`, including a queued job that inherits `team_id` and writes nothing when no team is selected

**Checkpoint**: User Story 1 works on its own. Two teams share one database and one route table, and neither owner can see the other team

---

## Phase 4: User Story 2 - Invite teammates into one team (Priority: P2)

**Goal**: An owner invites by email to member or intern. Acceptance adds that role on that team. Members and interns cannot administer membership. An owner can remove a member or an intern

**Independent Test**: Invite an email, accept as that person, confirm they see the team while working in it, remove them, and confirm the next view is refused

### Implementation for User Story 2

- [ ] T019 [US2] Create `database/migrations/0001_01_01_000007_create_invitations_table.rs` with `team_id`, `email`, `role_name`, `invited_by`, `expires_at`, nullable `accepted_at`, timestamps, and `soft_deletes()`. `role_name` allows `member` and `intern`. `expires_at` is `laravel::now()` plus seven days. Pending means `accepted_at` is null, `deleted_at` is null, and `expires_at` is in the future. One pending row per email and team is enforced in the invite transaction. Keep `data-model.md` `invitations.id`, `invitations.email`, `invitations.invited_by`, `invitations.expires_at`, `invitations.accepted_at`, `invitations.created_at`, and `invitations.updated_at`. This replaces `data-model.md` `invitations.tenant_id`, `invitations.client_id`, `invitations.role_name`, and `invitations.revoked_at`. Ending an invitation sets `deleted_at`
- [ ] T020 [P] [US2] Add the `Invitation` model, `query_for_current()`, policy, and factory in `src/models/invitation.rs`, and export it from `src/models/mod.rs`
- [ ] T021 [P] [US2] Add the queued invitation mail in `src/mail/team_invitation.rs`. The message names the inviting team and the inviter, and it names no other team
- [ ] T022 [US2] Implement invite, revoke, accept, and remove-membership in `src/actions/tenancy.rs`. Invite returns the same response whether the email already has an account. Revoke sets `deleted_at` on the invitation. Accept assigns the offered role and sets `accepted_at` in one transaction, leaves an existing `owner` or `member` role in place, and creates no second membership. A person who was working in a team stays there. A person who was working in none works in the joined team. A person without an account signs in with X from the invitation and then accepts. Accepting is refused when the invitation is ended, expired, already accepted, or the team is closed. Removal sets `deleted_at` on that person's `model_has_roles` row for this team. Spec FR-007 through FR-013 and FR-020
- [ ] T023 [US2] Add invitation `index`, `store`, and `destroy` in `src/http/handlers/invitations.rs`, acceptance `store` in `src/http/handlers/invitation_acceptances.rs`, and membership `index` and `destroy` in `src/http/handlers/memberships.rs`. Register the routes in `src/routes/web.rs` and the modules in `src/http/handlers/mod.rs`. Add `resources/views/invitations/index.html` and `resources/views/memberships/index.html`. The roster eager-loads the user, uses a stable order, and shows name and email for the working team only. Owner and member can open the roster. Intern cannot. Member and intern cannot invite, revoke, or remove. HTMX swaps the invitation list and the roster
- [ ] T024 [P] [US2] Cover invite, identical response, queued mail, accept, seven-day expiry with `app.travel`, revoke, duplicate pending invite, and already-a-member in `tests/invitations.rs` using `mail::fake` and `queue::fake`
- [ ] T025 [P] [US2] Cover the roster, intern roster refusal, member administration refusal, removal, and the next-view refusal in `tests/memberships.rs`

**Checkpoint**: Invitation and removal work without the switcher, the address field, or a second tenant

---

## Phase 5: User Story 3 - Work in more than one team (Priority: P2)

**Goal**: One account holds many memberships and works in one team at a time. Switching replaces the whole working view and is remembered on the CRM host

**Independent Test**: Belong to two teams, switch between them, and confirm each view shows only the team now being worked in. Join a second team while already working in the first, and confirm both memberships remain and the working team stays the first until a switch

### Implementation for User Story 3

- [ ] T026 [US3] Implement the working-team switch in `src/actions/tenancy.rs` and `update` in `src/http/handlers/current_team.rs`, registered from `src/routes/web.rs`. The target is an open team where the person holds a role. The session stores `current_team_id`. Switching replaces every region that showed the previous team. A closed or unavailable team is absent from the choices. Spec FR-014, FR-015, and FR-027
- [ ] T027 [US3] Add the switcher fragment in `resources/views/teams/switcher.html` and the no-team guidance in `resources/views/teams/none.html`, and swap them from `resources/views/layouts/app.html` with HTMX. A person in no team sees how to create a team and any invitations for their email, and cannot store team-owned information. Joining through an approved application uses the actions added in T035. This story does not add the public application form
- [ ] T028 [US3] Cover sign-in placement, the remembered switch, a cross-team URL while the person belongs to both teams, and a second membership that leaves the working team unchanged in `tests/current_team.rs`

**Checkpoint**: Stories 1 through 3 work. Membership in a second team reveals nothing until that team is the working team

---

## Phase 6: User Story 5 - Keep a team's address in the CRM admin (Priority: P2)

**Goal**: An owner edits the team's unique address in the CRM admin. The address does not choose the working team. A non-CRM host selects no team

**Independent Test**: Set a team's address in admin and open that address. The working team stays the same. Open an address that is not the CRM and confirm no team is selected and the response does not confirm a customer

### Implementation for User Story 5

- [ ] T029 [US5] Add owner `edit` and `update` for the team address in `src/http/handlers/teams.rs` and `resources/views/teams/edit.html`. The address stays unique. Saving it leaves `current_team_id` unchanged. Member and intern are refused. Spec FR-009 and FR-022
- [ ] T030 [US5] Cover the admin address save, an unchanged working team, and a non-CRM host that leaves the primary team unselected in `tests/team_address.rs`. Leave the public application form to `specs/002-applications`. `src/routes/web.rs` gains no public form route in this task

**Checkpoint**: Address is stored on the team and is not a way to enter that team

---

## Phase 7: User Story 7 - Keep many tenants inside one team (Priority: P2)

**Goal**: An owner adds tenants to the working team. Every role on that team can view every tenant. The usual join adds `member`. A founding join creates one empty founded team owned by the applicant

**Independent Test**: Create one team with two tenants. As owner, member, and intern, see both. From a second team, request either tenant and receive a refusal that omits its name. Finish one member join and one founding join, and repeat the founding join

### Implementation for User Story 7

- [ ] T031 [US7] Create `database/migrations/0001_01_01_000008_create_tenants_table.rs` with `team_id` required, `name`, `slug` unique together with `team_id`, `tenant_type`, timestamps, and `soft_deletes()`. `tenant_type` allows `member` and `founding`, default `member`. This replaces `data-model.md` `clients.id`, `clients.tenant_id`, `clients.name`, `clients.slug`, `clients.client_type`, `clients.created_at`, and `clients.updated_at`. `clients.suspended_at` is not a column on `tenants`. Closing a tenant sets `deleted_at`. Do not create a `clients` table
- [ ] T032 [US7] Add nullable `teams.source_tenant_id` in `database/migrations/0001_01_01_000009_add_team_source_tenant.rs`, referencing `tenants.id`, unique together with `founded_by_user_id`. This replaces `data-model.md` `tenants.source_client_id`. A database delete is restricted. Application close keeps the row
- [ ] T033 [P] [US7] Add the `Tenant` model, `query_for_current()`, policy, and factory in `src/models/tenant.rs`. Any role on the working team can view every tenant of that team. A tenant of another team returns 404 and the body omits the tenant name. Export the model from `src/models/mod.rs`
- [ ] T034 [P] [US7] Add the working-record model, `query_for_current()`, policy, and factory in `src/models/team_record.rs`, with required `team_id` and nullable `tenant_id`. Owner and member can add and update. Intern can view. This is the team-owned record from spec FR-029. `data-model.md` "Tenant-owned tables added later" requires `tenant_id`. This table allows `tenant_id` to be null when the record is kept for the team itself
- [ ] T035 [US7] Implement create, update, and close for a tenant, plus `finish_member_join` and `finish_founding_join`, in `src/actions/tenancy.rs`. Create stores the tenant on the working team. A duplicate short name inside the team is refused. Close sets that tenant's `deleted_at` and leaves the team, its memberships, and its other tenants in place. `finish_member_join` adds `member` on that tenant's team and leaves an existing `owner` or `member` in place. `finish_founding_join` creates one `founded` team with no tenants, assigns the applicant as `owner`, records `source_tenant_id` and `founded_by_user_id`, leaves the source tenant on its team, and adds no role on the source team. A second founding join for the same person and source tenant creates no team. The working-team rule matches spec FR-034. An unknown tenant type, including the reserved project type, adds no membership. These two functions are the hook `specs/002-applications` calls after approval. This story does not add the public form or the approval screen
- [ ] T036 [US7] Add tenant `index`, `show`, `create`, `store`, `edit`, `update`, and `destroy` in `src/http/handlers/tenants.rs`, and working-record `index`, `show`, `create`, `store`, `edit`, and `update` in `src/http/handlers/team_records.rs`. Register both modules and their routes. Add `resources/views/tenants/` and `resources/views/team_records/`. Owner administers tenants and tenant type. Member and intern are refused those actions. Every role on the working team can open every tenant
- [ ] T037 [US7] Cover two tenants visible to owner, member, and intern, the hidden roster for intern, a cross-team refusal that omits the tenant name, one member join, one founding join, a repeated founding join, and closing one tenant in `tests/tenants.rs`

**Checkpoint**: A team can hold many tenants, and the join outcomes in spec FR-034 are callable without spec 002's form

---

## Phase 8: User Story 6 - Recognize the primary team and limit the operator (Priority: P3)

**Goal**: Setup's primary team stays the application team. The operator administers team records from the CRM admin and gains no customer role by doing so

**Independent Test**: Confirm the primary team exists with the operator as owner. Add customer teams and confirm they lack the mark. As the operator, pause and resume a customer team. Try to view that team's membership without belonging to it

### Implementation for User Story 6

- [ ] T038 [US6] Grant `team.manage` only through `Registrar::before` for the configured operator email while the request host is the CRM host, in `src/app.rs`. The operator receives no owner, member, or intern role on a customer team from this task. Customer abilities still come from `model_has_roles`
- [ ] T039 [US6] Add operator team-record `index` and `show`, plus `store` and `destroy` for the pause, in `src/http/handlers/team_suspensions.rs`, with `src/http/middleware/authorize_operator.rs` returning 404 for everyone else and omitting any confirmation that the actions exist. `store` sets `teams.suspended_at`. `destroy` clears `suspended_at` and leaves `deleted_at` in place. Memberships and invitations stay during the pause. The team cannot be the working team while paused, and the same people can work in it again when the pause ends. The primary team cannot be paused or closed. Screens live in `resources/views/teams/admin/`. The admin list shows team records and withholds membership and tenant working records unless the operator already belongs to that team. Spec FR-024, FR-025, and FR-026
- [ ] T040 [US6] Cover the primary mark, operator pause and resume, a closed team staying closed, primary-team refusal, operator refusal inside a customer team they do not belong to, and a non-operator 404 in `tests/primary_team.rs`

**Checkpoint**: The operator can pause team records and cannot read a customer team by holding that access

---

## Phase 9: User Story 4 - Leave or close a team without stranding it (Priority: P4)

**Goal**: A member or intern can leave while an owner remains. The last owner cannot leave, be removed, or be demoted. An owner can rename, appoint another owner, or close an ordinary team. Closed records stay stored

**Independent Test**: Create a team with two owners and one member. The member leaves. Demoting an owner succeeds only while another owner remains. Closing the team leaves personal sign-in working, blocks former members, and lets the owner see the kept records

### Implementation for User Story 4

- [ ] T041 [US4] Implement leave, role change, rename, and close in `src/actions/tenancy.rs`. Leave and removal set `deleted_at` on that membership. Role change uses one role on that team and allows intern to member, member to owner, and owner to member only while another owner remains. The last owner cannot leave, be removed, or be demoted, and can still appoint another owner or close. Close sets the team's `deleted_at`, soft-deletes its pending invitations, and keeps the team, tenants, memberships, and submitted records stored. Former members no longer see it among working teams. The owner can still read the kept records. Making the team available does not clear `deleted_at`. Rename changes `name` and `slug`, refuses a taken `slug`, and keeps the same `teams.id` and memberships. The primary team cannot be closed. Each action runs in one transaction. Spec FR-016 through FR-018, FR-021, and FR-033
- [ ] T042 [US4] Add membership `update` in `src/http/handlers/memberships.rs`, leave in `src/http/handlers/membership_departures.rs`, and team `update` and `destroy` in `src/http/handlers/teams.rs`. `destroy` is the close and keeps the row. Register `membership_departures` and the routes in `src/routes/web.rs`. Add `resources/views/teams/closed.html` for the owner's kept-record view. Member and intern are refused rename, role change, and close
- [ ] T043 [US4] Cover leave, last-owner refusal through the action and through HTTP, demotion while another owner remains, close, owner history, former-member sign-in, unusable invitations, rename, and a refused primary close in `tests/team_lifecycle.rs`

**Checkpoint**: All seven stories work. Closing a team ends ordinary work and keeps the history

---

## Phase 10: Polish & Cross-Cutting Concerns

**Purpose**: Bring the surrounding docs into line with the spec these tasks implement, then run the review commands

- [ ] T044 [P] Update the membership and tenancy wording in `README.md` so it describes teams, tenants, the role grid, the CRM address, close, and unavailable as `spec.md` does
- [ ] T045 [P] Update `specs/001-single-db-tenancy/plan.md`, `specs/001-single-db-tenancy/research.md`, `specs/001-single-db-tenancy/data-model.md`, `specs/001-single-db-tenancy/contracts/http.md`, `specs/001-single-db-tenancy/contracts/permission-levels.md`, `specs/001-single-db-tenancy/contracts/tenant-resolution.md`, and `specs/001-single-db-tenancy/quickstart.md` so they describe the same behavior as `spec.md` and this task list. This task changes those documents only
- [ ] T046 Run `cargo fmt --check`, `cargo clippy --all-targets`, and `cargo test`, and run `npm run check` because the Jinja screens and layout changed. Record the commands in the pull request. The scenarios to satisfy are the story tests in this file and the rewritten `specs/001-single-db-tenancy/quickstart.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: Starts immediately
- **Foundational (Phase 2)**: Depends on Setup and blocks every user story
- **User stories**: Depend on Foundational. Then they proceed in the order below
- **Polish**: Depends on the stories being present

### User Story Dependencies

- **User Story 1 (P1)**: Starts after Foundational. No dependency on another story
- **User Story 2 (P2)**: Starts after User Story 1. Uses the team and the owner role
- **User Story 3 (P2)**: Starts after User Story 2. The switcher needs a second membership
- **User Story 5 (P2)**: Starts after User Story 1. The address column already exists from T004
- **User Story 7 (P2)**: Starts after User Story 1. `finish_member_join` and `finish_founding_join` are the spec 002 hook
- **User Story 6 (P3)**: Starts after User Story 1. The primary team and operator owner already exist from T011
- **User Story 4 (P4)**: Starts after User Story 2. Leave, removal, and close need memberships and invitations

### Within Each User Story

- Models and migrations before actions
- Actions before handlers
- Handlers and screens before that story's feature tests
- The story checkpoint passes before the next story begins

### Parallel Opportunities

- T002 can run with T001's review once the crate name is known
- T005 can run with T004
- T009 can run with T008
- T015 and T016 can run together after T014
- T020 and T021 can run together after T019
- T024 and T025 can run together after T023
- T033 and T034 can run together after T032
- T044 and T045 can run together after the story tests exist

---

## Parallel Example: User Story 1

```bash
Task: "Enforce the working-team boundary in TeamPolicy in src/models/team.rs"
Task: "Add the team screens in resources/views/teams/index.html, resources/views/teams/create.html, and resources/views/teams/show.html"
```

## Parallel Example: User Story 2

```bash
Task: "Add the Invitation model in src/models/invitation.rs"
Task: "Add the queued invitation mail in src/mail/team_invitation.rs"
```

## Parallel Example: User Story 7

```bash
Task: "Add the Tenant model in src/models/tenant.rs"
Task: "Add the working-record model in src/models/team_record.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Wait until `spec.md` is no longer Draft and the owner has accepted it
2. Complete Phase 1 and Phase 2
3. Complete Phase 3
4. Stop and validate User Story 1 with `tests/teams.rs`
5. Demo team creation and the private boundary before invitations

### Incremental Delivery

1. Setup and Foundational are the shared store and sign-in
2. User Story 1 is the private team
3. User Story 2 adds teammates
4. User Story 3 adds the working-team switch
5. User Story 5 stores the CRM address
6. User Story 7 adds tenants and the join hook for spec 002
7. User Story 6 limits the operator
8. User Story 4 adds leave, rename, and close
9. Polish updates the docs that still describe clans and clients

### Parallel Team Strategy

After Foundational and User Story 1:

- One person can take User Story 2 and then User Story 3
- Another can take User Story 5
- A third can take User Story 7 after the team create action exists

User Story 4 waits until invitations and memberships exist. User Story 6 can follow User Story 1 because the primary team is seeded in Foundational.

---

## Notes

- `[P]` tasks use different files and do not depend on an unfinished task
- `[USn]` maps the task to the user story in `spec.md`
- Each story checkpoint is independently testable
- Commit after each task or logical group
- Application code waits on owner acceptance of the Draft spec
- Spec 002 owns the public form, the approval screen, and the X round-trip used by that form. This feature supplies X sign-in for the CRM and the invitation, and the two join functions in `src/actions/tenancy.rs`
