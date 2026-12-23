---
description: "Task list for niche-site applications, owner decisions, and X join"
---

# Tasks: Applications

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


**Input**: Design documents from `/specs/002-applications/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md, `.specify/memory/constitution.md`

**Tests**: Requested. Write each story's `#[laravel::test]` feature tests first, run them, and see them fail. Then implement that story. Tests call `app.get` and `app.post`, fake `mail` and `queue`, and move time with `app.travel` and the address with `with_ip`. Direct calls are only for a transaction the HTTP path already covers, such as `finish_member_join`. Do not test the router, the schema builder, or Spatie's cache.

**Organization**: Stories stay independently testable. P1 stories follow the spec's narrative order, then P2.

**Status gate**: `spec.md` is Accepted. The owner accepted the spec and asked for this implementation. Do not open a pull request unless the owner asks.

## Authority

Implement [spec.md](spec.md), [data-model.md](data-model.md), [contracts/](contracts/), and [research.md](research.md). The product noun is **team**. A **tenant** is one record inside one team. A screen may label a tenant as a brand. There is no sites table, no `form_key`, and no `closed_at`. Closing a tenant is spec 001's `tenants.deleted_at`.

`spatie-laravel-honeypot` 0.1.5 is already a dependency and `spatie_honeypot::service_provider()` is already registered in `src/app.rs`. Leave that registration. Leave the permission provider and `Registrar::before` returning `None`.

Spec 001 already provides teams, tenants, roles, X sign-in, closed registration, `finish_member_join`, and `finish_founding_join`. Call those two functions. Rebuild them only where a task below names the stored tenant type.

`examples/drewroberts-forms.md` is an example of four later forms. `ApplicationForm` stores `niche` only.

Load `.agents/skills/writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `server-rendered-frontend`, and `testing-laravel-rust-apps` before writing the matching code. Confirm each API in the installed Laravel for Rust 0.3 Markdown docs. Handlers stay resource-oriented (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). A finish or a decision that is not one of those verbs gets its own handler module. Policies and factories live in the model file. Inputs use `Valid<T>`. There is no repository and no service trait.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: User-story tasks only (`US1` through `US7`)
- Every task includes a file path

## Path Conventions

- Root application: `src/`, `database/migrations/`, `resources/views/`, `tests/`
- CRM screens extend `layouts.app` and follow `docs/frontend.md`
- Public fragments live in `resources/views/forms/` and do not extend `layouts.app`
- The next migrations are `0001_01_01_000011_create_applications_table.rs` and `0001_01_01_000012_create_join_offers_table.rs`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Name the modules later stories fill, without story behavior

- [X] T001 Add `src/actions/applications.rs` and declare `pub mod applications` in `src/actions/mod.rs`. This module is the home for step 1, step 2, approve, decline, resend, and finish. Export nothing until those tasks add functions.
- [X] T002 [P] Declare handler modules in `src/http/handlers/mod.rs` and add the matching files: `forms.rs`, `applications.rs`, `application_approvals.rs`, `application_declines.rs`, `application_join_offers.rs`, `join_offers.rs`, and `join_offer_completions.rs`. Leave each file as an empty module until its story.
- [X] T003 [P] Add `src/http/middleware/form_origin.rs` and `src/http/middleware/form_spam.rs`, and export both from `src/http/middleware/mod.rs`. Leave the behavior for Phase 2.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Tables, models, and the public-form gate every story uses

**Critical**: No user-story work begins until this phase is complete

- [X] T004 Create `database/migrations/0001_01_01_000011_create_applications_table.rs` with `pub async fn migrate(tx: &mut Transaction<'_>)`. Columns match `data-model.md` applications: `Application.id`, `Application.team_id`, `Application.tenant_id`, `Application.email`, `Application.applicant_name`, `Application.specialty`, `Application.objective`, `Application.x_username`, `Application.github_username`, `Application.campaign`, `Application.form`, `Application.step_two_answers`, `Application.brief`, `Application.status`, `Application.tenant_type_at_approval`, `Application.decided_by_user_id`, `Application.decided_at`, `Application.joined_at`, `Application.created_at`, and `Application.updated_at`. Foreign keys use `restrict_on_delete`. `Application.form`, `Application.status`, and `Application.tenant_type_at_approval` are `string` columns. The migration does not list the stored names and does not add a Postgres enum. `Application.campaign` and `Application.step_two_answers` are `json`. `Application.brief` is `text`. Nullable columns stay nullable. The table has no `deleted_at`. The installed `schema.md` has no partial unique index. Add `table.index(["tenant_id", "email", "status"])`. Re-read `schema.md` while writing this migration and use a partial unique index on `(tenant_id, email)` for open rows only when that helper is present.
- [X] T005 Create `database/migrations/0001_01_01_000012_create_join_offers_table.rs` with `pub async fn migrate(tx: &mut Transaction<'_>)`, depending on T004. Columns match `data-model.md` join_offers: `JoinOffer.id`, `JoinOffer.application_id`, `JoinOffer.invitation_id`, `JoinOffer.expires_at`, `JoinOffer.replaced_at`, `JoinOffer.consumed_at`, `JoinOffer.created_at`, and `JoinOffer.updated_at`. Both foreign keys are nullable and `restrict_on_delete`. Add a `table.check` so exactly one of `JoinOffer.application_id` and `JoinOffer.invitation_id` is set, using the check form in the installed `schema.md`. The table has no `deleted_at`.
- [X] T006 Add `Application`, `ApplicationStatus`, and `ApplicationForm` in `src/models/application.rs`, with the factory and the policy in that same file, depending on T004. Both enums derive `Enum`, use `#[serde(rename_all = "snake_case")]`, and map to the string columns. `ApplicationStatus` stores `started`, `submitted`, `approved`, `declined`, and `joined`. `ApplicationForm` has one variant, `niche`. `TenantType` stays `src/support/tenancy.rs`. Declare `belongs_to` Team, Tenant, and optional deciding User, and `has_many` JoinOffer, following `model-relationships.md`. `query_for_current()` filters `Application.team_id` to the working team and follows `Tenant::query_for_current` when the scope is off. The policy shell denies another team's row with `Access::deny_as_not_found`. Factory states cover each status, a niche form, and empty usernames. Export the types from `src/models/mod.rs` in T008.
- [X] T007 Add `JoinOffer`, its factory, and its policy shell in `src/models/join_offer.rs`, depending on T005 and T006. Declare optional `belongs_to` Application and Invitation. The factory can build an application offer and an invitation offer. A row sets exactly one parent, matching `data-model.md` `JoinOffer.application_id` and `JoinOffer.invitation_id`.
- [X] T008 Export `Application`, `ApplicationFactory`, `ApplicationPolicy`, `ApplicationStatus`, `ApplicationForm`, `JoinOffer`, `JoinOfferFactory`, and `JoinOfferPolicy` from `src/models/mod.rs`, depending on T006 and T007.
- [X] T009 [P] Implement the form-origin middleware in `src/http/middleware/form_origin.rs`. On `OPTIONS` and on the form response, set `Access-Control-Allow-Origin` to the request `Origin` only when that origin is `https://` plus the bare domain in the first path segment. Leave `Access-Control-Allow-Credentials` unset. A missing origin, a different origin, and `https://www.{domain}` receive the generic fragment and no allow-origin header. The specialty segment is not part of the origin check. Confirm the middleware attribute in the installed `middleware.md`.
- [X] T010 [P] Implement `FormUnavailable` in `src/http/middleware/form_spam.rs` as a `spatie_honeypot::SpamResponder`. It returns HTTP 200 `text/html` whose body is `This form is unavailable.` It runs no handler and stores nothing. It is the response for `Spam::Filled`, `Spam::Token`, `Spam::TooFast`, `Spam::Expired`, and `Spam::Fields`. Leave `BlankPageResponder`, `RedirectBackResponder`, and `RejectSpam` unused on these routes.

**Checkpoint**: Applications and join offers can be stored, and the public-form gate returns the generic sentence for a bad origin or a failed challenge

---

## Phase 3: User Story 1 - Apply from a niche site (Priority: P1) MVP

**Goal**: A listed specialty on an accepting tenant accepts step 1 into a started niche application and the first step 2 into that same submitted application. The page shows the answers just posted.

**Independent Test**: From an open tenant whose bare domain is set, request the form for a specialty on that tenant's list, submit step 1, leave, and confirm the team has a started application. Return and submit step 2, and confirm the same application is now submitted. Confirm the page showed the answers from that submission and no earlier stored application.

### Tests for User Story 1

> Write these tests first and see them fail before T012–T014.

- [X] T011 [US1] Write failing feature tests in `tests/forms.rs`. Factories may set `Tenant.domain` and the choice documents so this story does not wait on the owner screen. Cover `contracts/public-form.md` and quickstart scenarios 2 through 5: `GET` and `POST /forms/{domain}/{specialty}` return HTTP 200 `text/html`; a listed specialty shows that specialty's objectives, `{{ honeypot_fields() }}`, and a hidden proof; step 1 inserts one `started` row with `Application.form` `niche`, `Application.x_username` and `Application.github_username` null, and `Application.step_two_answers` null; a later step 1 on that started row updates `Application.applicant_name`, `Application.email`, `Application.specialty`, and `Application.objective`; the first step 2 writes `Application.step_two_answers` as a list of `{key, label, value}` for `timeline`, `stage`, and `budget`, writes `Application.brief`, and sets `submitted`; the HTML contains the posted answers and omits a value that exists only on the stored row; a later step 1 or step 2 on a submitted row stores nothing and shows `This application has already been submitted and is in the approval process.`; an approved row that is not joined stores nothing and shows `A join message was already sent.`; after `joined` or `declined`, the same email may start a new row; the same email on another tenant keeps its own open row; missing specialty, unlisted specialty, `GET /forms/{domain}`, unknown domain, `www`, missing origin, `https://www.{domain}`, tampered proof, proof for another specialty, filled honeypot, too-fast honeypot, and the 11th post from one IP in an hour each show `This form is unavailable.` and add no row; a bad specialty does not show the submitted sentence or the join-message sentence; a closed tenant, a closed team, and an unavailable team each show `Applications for this period have ended. Check back later.` with no form and no new row, and a different origin does not receive that sentence; an open sibling tenant still returns a form; a missing required field on a genuine form returns the same form, the posted answers, and `error('field')` at HTTP 200; a proof older than two hours stores nothing, redisplays the posted answers, and asks for a fresh form; `Application.campaign` stores the posted JSON and is not interpreted; a signed-in CRM user is not written onto the application; the response sets no CRM session cookie. Use `mail::fake` only to assert that no mail is queued. Set the honeypot minimum age to 0, or travel past it, for valid posts. Use `app.travel` and `with_ip` for the clock and the address.

### Implementation for User Story 1

- [X] T012 [P] [US1] Add the public fragments in `resources/views/forms/`, depending on T011. They do not extend `layouts.app` and do not load the CRM session or a new Vite entry. Step 1 renders the specialty from the path, that specialty's objectives, name, email, the page address, the hidden proof, and `{{ honeypot_fields() }}`. Step 2 renders timeline, stage, and budget from `Tenant.step_two_choices`, plus brief. The four sentences are the exact strings in `contracts/public-form.md`. Field errors use `error('field')` and `old('field', '')`. Class names mark the fields so the niche page can read them. The fragment shows the answers from the current request.
- [X] T013 [P] [US1] Implement step 1 and step 2 in `src/actions/applications.rs`, depending on T011 and T006. Public writes set `Application.team_id` from `data-model.md` `Tenant.team_id` on the matched tenant and do not call `query_for_current()`. One transaction locks the open row with `lock_for_update`. Open means `Application.status` is `started` or `submitted`. A started row is updated. A submitted row is left unchanged, including `Application.step_two_answers` and `Application.brief`. An approved row that is not `joined` is left unchanged and no new row is inserted. Otherwise step 1 inserts one `started` row. `Application.form` is `ApplicationForm::Niche` at insert and is not changed. `Application.specialty` must be the path specialty and one name in `Tenant.step_one_choices`. `Application.objective` must be one of that specialty's objectives. The niche form requires `Application.specialty`, `Application.objective`, `Application.applicant_name`, and `Application.email` before a row exists, and `timeline`, `stage`, and `budget` plus `Application.brief` before `submitted`. `Application.x_username` and `Application.github_username` stay null. `Application.campaign` stores the posted object. Step 2 copies the label shown at that moment into each `Application.step_two_answers` entry. Match an existing row on the stored `Application.email`. Add no rule that treats a differently spelled email as the same address. The proof is `crypt::encrypt` of the tenant id, the bare domain, the specialty, and an expiry two hours from `laravel::now()`.
- [X] T014 [US1] Implement `GET` and `POST` in `src/http/handlers/forms.rs` and register them in `src/routes/web.rs`, depending on T009, T010, T012, and T013. Routes are `GET /forms/{domain}`, `GET /forms/{domain}/{specialty}`, and `POST /forms/{domain}/{specialty}`. The group uses `without_middleware` for `resolve_team`, `PreventRequestForgery`, and `StartSession`, and attaches `form_origin`. Confirm those type paths in the installed `middleware.md` and `session.md`. Attach `ProtectAgainstSpam` with `FormUnavailable` on the POST only. Pace uses `rate_limit::attempt` with `Limit::per_hour(10)` keyed by tenant id and client IP inside the handler. Catch `TooManyAttempts` and return the generic fragment at HTTP 200. Do not put `Throttle` on the route. Do not add these paths to `src/config/cors.rs`. Input structs live beside the handler. A genuine form with a missing required answer returns the fragment at HTTP 200, which is the visitor result this contract requires from the usual `Valid` redirect. Follow the check order in `contracts/public-form.md`: origin, domain, proof, specialty mismatch, honeypot, and pace; then the period-ended sentence when the path and origin match a closed tenant, a closed team, or an unavailable team; then a missing or unlisted specialty; then the join-message sentence; then the already-submitted sentence; then field errors; then a valid step. A tenant is accepting only under the `data-model.md` rule: `Tenant.domain` is set, `Tenant.deleted_at` is null, `Team.deleted_at` is null, and `Team.suspended_at` is null.

**Checkpoint**: User Story 1 is complete. A listed specialty can be started and submitted, and every public refusal returns one of the four sentences at HTTP 200.

---

## Phase 4: User Story 2 - Approve or decline an application (Priority: P1)

**Goal**: An owner of the working team approves or declines a submitted application. Approval queues one join message and stores the tenant type. Decline stores the owner and the time.

**Independent Test**: Submit an application, approve it as an owner, and confirm the join message goes only to that email and names only that team and that tenant. Decline a second application and confirm no join message, no account, and a stored decision that names that owner and the time.

### Tests for User Story 2

> Write these tests first and see them fail before T016–T019.

- [X] T015 [US2] Write failing feature tests in `tests/applications.rs`. Create submitted rows with the factory so this story does not require the public form. Cover `contracts/review.md` and quickstart scenario 6: any role on the working team can list and open every tenant's applications, including `started`, ordered by `Application.id`, eager-loaded with tenant and deciding user; another team's id is 404 and the body omits that name; a member and an intern receive 403 on approve, decline, and resend; an operator who is not on the team receives 404; a guest is redirected to login; the owner approves a `submitted` row, one `ApplicationApproved` mail is queued to `Application.email`, one live `JoinOffer` exists, and the row stores `Application.decided_by_user_id`, `Application.decided_at`, and `Application.tenant_type_at_approval`; the mail names that team and that tenant and links to the join page; a second owner leaves the first decision and queues no second mail; decline stores the owner and the time, queues no mail, and creates no user; a `started` row cannot be approved or declined; resend sets `JoinOffer.replaced_at` on the live offer, inserts a new offer, and queues one new message. Use `mail::fake` and `queue::fake`.

### Implementation for User Story 2

- [X] T016 [P] [US2] Add `ApplicationApproved` in `src/mail/application_approved.rs`, export it from `src/mail/mod.rs`, and add `resources/views/mail/application-approved.html`, depending on T015. Follow the `Mailable` shape in `src/mail/team_invitation.rs`. The message names one team and one tenant and includes the signed join URL. Queue it with `mail::to(...).queue(...)` after the decision transaction commits.
- [X] T017 [P] [US2] Add the review screens in `resources/views/applications/`, depending on T015. They extend `layouts.app`. The list shows tenant, email, status, deciding owner, and `Application.decided_at`. The show page includes the form name, each step 2 label and value, and `Application.brief`. It shows `Application.x_username` or `Application.github_username` only when that value is present. A started application has no approve or decline control. HTMX swaps the row the decision changed. Follow `docs/frontend.md`.
- [X] T018 [US2] Implement approve, decline, and resend in `src/actions/applications.rs`, depending on T015 and T013. Each decision runs in one transaction. The row must be `submitted`. The first writer to set `approved` or `declined` wins. Approval sets `Application.status`, `Application.decided_by_user_id`, `Application.decided_at`, and `Application.tenant_type_at_approval` from the tenant's type at that moment, and inserts one live `JoinOffer` whose `JoinOffer.application_id` is set, `JoinOffer.invitation_id` is null, and `JoinOffer.expires_at` is `laravel::now()` plus seven days. The signed URL uses that same instant. Decline sets `Application.status`, `Application.decided_by_user_id`, and `Application.decided_at`, and creates no user and no offer. Resend sets `JoinOffer.replaced_at` on the live offer and inserts the new offer in the same transaction. A row that is no longer `submitted` stays as the first decision.
- [X] T019 [US2] Add the CRM handlers and routes, depending on T016, T017, and T018. `src/http/handlers/applications.rs` has `index` and `show` for any role on the working team, using `Application::query_for_current()` and `.with(...)`. `src/http/handlers/application_approvals.rs` `store`, `src/http/handlers/application_declines.rs` `store`, and `src/http/handlers/application_join_offers.rs` `store` are owner actions. The policy allows an owner of the working team and returns 403 for a member or intern of that team. Another team's id stays 404. Register the routes inside the existing `Authenticate` group in `src/routes/web.rs`. A started application has no approve or decline route that changes it. Approval is the owner role on the working team. It is not `team.manage` and it is not a grant to one person. The spec 001 permission `application.approve` stays on the owner role. The policy still checks the working-team owner.

**Checkpoint**: User Stories 1 and 2 both work. An owner can decide a submitted application, and a member can read it.

---

## Phase 5: User Story 3 - Join the team with X (Priority: P1)

**Goal**: The applicant finishes a live offer on the CRM host with X. A member approval adds member. A founding approval creates one founded team. An intern on that team becomes a member.

**Independent Test**: Approve an application for a member tenant, open the join link, sign in with X as someone who has no account, and confirm one member role on that team, that every tenant of the team is visible, and that the roster is visible. Repeat with a founding tenant and confirm one new team with no tenants, owned by that person, and no role added on the source team. Finish a member join for someone who already holds member and confirm the application is joined, the offer is spent, and the role is unchanged. Finish a member join for someone who holds intern on that team and confirm they hold member, the page says the member role was added, the application is joined, and the offer is spent.

### Tests for User Story 3

> Write these tests first and see them fail before T021–T023.

- [X] T020 [US3] Write failing feature tests in `tests/joins.rs`. Stub X the way the installed `social-login.md` describes, and assert the account fields this feature stores. Cover `contracts/join.md` and quickstart scenarios 7 through 9 for application offers: a new X account becomes one user whose contact email is `Application.email` when X returns another email or none, with a password hash no route accepts; `member` calls `finish_member_join`, adds one member role, marks `Application.status` `joined`, sets `Application.joined_at` and `JoinOffer.consumed_at`, and that team becomes the working team; `founding` calls `finish_founding_join` and creates one tenant-less team the person owns, with no role on the source team; a second finish of that founding offer creates no second team and still marks the application joined; an existing owner or member keeps that role, sees that they already belong, and the offer is spent; an intern becomes member, holds one role on that team, and the page says the member role was added; an existing user's contact email stays; memberships on other teams stay; a second member offer in the same team leaves one member role and marks both applications joined; a later edit to `Tenant.tenant_type` does not change `Application.tenant_type_at_approval` or the join that follows it; a closed team, an unavailable team, and a closed tenant show the period-ended sentence, do not finish, and leave `JoinOffer.consumed_at` null; clearing `Team.suspended_at` lets an unexpired offer finish; a bad signature, a missing offer, `JoinOffer.replaced_at`, `JoinOffer.consumed_at`, and `JoinOffer.expires_at` in the past create no account; leaving the provider consent screen leaves `JoinOffer.consumed_at` null. The page shows the team's name and short name and `Tenant.name`.

### Implementation for User Story 3

- [X] T021 [US3] Finish an application offer in `src/actions/applications.rs`, depending on T020 and T018. Read the live role before calling `finish_member_join` so the page can say the member role was added or that the person already belongs. Call `finish_member_join` when `Application.tenant_type_at_approval` is `member`, and `finish_founding_join` when it is `founding`. Those functions in `src/actions/tenancy.rs` currently return without a membership when the live `Tenant.tenant_type` differs. Add the type to apply as a parameter, and keep the existing calls in `tests/tenants.rs` passing the tenant's current type so those tests keep their meaning. Before either call, stop when the team is closed, the team is unavailable, or the tenant is closed. Leave the offer unconsumed in that case. On a live finish, set `Application.status` to `joined`, set `Application.joined_at`, and set `JoinOffer.consumed_at`, including when the role stays in place and when a repeated founding join creates no second team. A new user's contact email is `Application.email`. An existing user keeps their contact email. The X account that finishes the link is the person. `Application.x_username` does not choose that account and is not copied onto the user.
- [X] T022 [US3] Implement the join page in `src/http/handlers/join_offers.rs` and the finish action in `src/http/handlers/join_offer_completions.rs`, depending on T021. `show` validates `url::temporary_signed_route` with `ValidateSignature` and renders the offer. `store` writes session key `join_offer_id` and redirects to the spec 001 X provider. Extend `src/http/handlers/social.rs` so a successful callback that finds `join_offer_id` redirects to the completion route. Keep the existing invitation branch. Register the routes in `src/routes/web.rs` on the CRM host. The completion route is the resource that finishes the offer. `join_offers` keeps `show` and `store`.
- [X] T023 [P] [US3] Add the join screens in `resources/views/joins/`, depending on T020. They extend `layouts.app`. An application offer shows the team's name and short name and the tenant's name. The page tells the person that the member role was added, the founded team was created, the role they hold stayed in place, or no second founded team was created. A stopped application join shows `Applications for this period have ended. Check back later.` A replaced, consumed, or expired link says a new approval is required. The page has no email registration, no password field, and no password reset.

**Checkpoint**: A live application offer can be finished with X, and a paused team can still be finished after it is available again until the offer expires.

---

## Phase 6: User Story 6 - Apply to another team or another tenant (Priority: P1)

**Goal**: A person who already works in a team can apply to another tenant. Finishing that join keeps the working team they already had.

**Independent Test**: Work in team A. Submit a finished application on a member tenant of open team B. Approve it. Finish the join link with the same X account. Confirm one account, a member role on team B, and that the working team is still A. Repeat with a founding tenant and confirm a new founded team with no tenants, no role on team B, and the working team still A.

### Tests for User Story 6

> Write these tests first and see them fail before T026.

- [X] T024 [P] [US6] Add failing feature tests in `tests/forms.rs`, depending on T014. The same email can hold one open application on two tenants, including two tenants of one team. Submitting on the second tenant leaves the first open row unchanged. `Application.team_id` on each row is that tenant's team.
- [X] T025 [P] [US6] Add failing feature tests in `tests/joins.rs`, depending on T022. A person working in team A who finishes a member offer for team B keeps one account, gains member on team B, and stays working in team A. A founding offer for a tenant of team B creates one founded team with no tenants, adds no role on team B, and leaves the working team as A. A person working in no team takes the joined or founded team as the working team.

### Implementation for User Story 6

- [X] T026 [US6] Make the tests in T024 and T025 pass from `src/actions/applications.rs` and `src/actions/tenancy.rs`. Step 1 scopes the open row by `Application.tenant_id` and `Application.email`. Finish leaves the remembered working team in place when `finish_member_join` or `finish_founding_join` finds one. The new membership is still stored on the offer's team. Change those functions only where the new tests show the remembered team being replaced.

**Checkpoint**: Applying and joining another team leaves the current working team in place.

---

## Phase 7: User Story 7 - Set a tenant's bare domain (Priority: P1)

**Goal**: The owner of the working team sets one bare domain, the specialty list, and the niche step 2 questions on a tenant the admin team already added.

**Independent Test**: As an owner, set drewroberts.com on an open tenant, open that name, and see the form. Open www.drewroberts.com against this product and see "This form is unavailable." Close the tenant and see "Applications for this period have ended. Check back later." As a member, try to set a domain and be refused. Add a second tenant on the same open team with a different bare domain and see its form while the first tenant is closed.

### Tests for User Story 7

> Write these tests first and see them fail before T029. The public-form assertions need the routes from T014.

- [X] T027 [P] [US7] Extend `tests/tenants.rs`. Keep the existing bare-domain assertions. Add the choice-document cases from `contracts/review.md` and quickstart scenario 1: the owner stores a specialty list whose entries are `{specialty, objectives}` and step 2 entries `{key, label, choices}` limited to `timeline`, `stage`, and `budget`; another key is refused and nothing is saved; a member, an intern, and an operator who is not on the team cannot set the domain or the documents; a team owner cannot add a tenant; a duplicate domain is refused; an empty domain stays null on `Tenant.domain`; changing `Tenant.domain` leaves existing applications on the same `Application.tenant_id`.
- [X] T028 [P] [US7] Extend `tests/forms.rs`, depending on T014. Closing the tenant, closing the team, and marking the team unavailable each return the period-ended sentence for that tenant's own bare domain. An open sibling tenant with its own domain still returns its form. `www` and a different origin receive `This form is unavailable.`

### Implementation for User Story 7

- [X] T029 [US7] Validate the choice documents when a tenant is saved, depending on T027. The work belongs in `src/actions/tenancy.rs` and the existing `TenantChanges` input in `src/http/handlers/tenants.rs`. Follow `data-model.md`: `Tenant.step_one_choices` is a list of `{specialty, objectives}`. `Tenant.step_two_choices` for this feature allows only the keys `timeline`, `stage`, and `budget`. A JSON document that is not that shape, and a step 2 key outside that set, is a field error and leaves the stored documents unchanged. `Tenant.domain` stays the bare hostname `src/support/tenancy.rs` already normalizes. `Tenant.name` remains the visitor-facing name. Show the stored documents in `resources/views/tenants/edit.html`. Do not add a sites handler or a second domain column. `Tenant.deleted_at` remains the close spec 001 already stores.

**Checkpoint**: The owner can configure the public form, and a closed tenant stops applications while a sibling tenant stays open.

---

## Phase 8: User Story 4 - Come back, and accept an invitation the same way (Priority: P2)

**Goal**: The same X account returns as the same person. An invitation finishes on the join page as the offered member or intern role and does not create a founded team.

**Independent Test**: Sign out and sign in again with the same X account, and confirm the same person and memberships. Send an invitation for intern to a new email, finish it with X, and confirm one intern and no password form. Send an invitation for member and confirm one member. Confirm neither invitation creates a founded team.

### Tests for User Story 4

> Write these tests first and see them fail before T031–T032.

- [X] T030 [US4] Extend `tests/joins.rs` and `tests/auth.rs` where the return visit is not already covered. A later sign-in with the same X provider id is the same user after the public handle changes. An intern invitation and a member invitation each finish on the join page as that role, create no founded team, and do not read `Tenant.tenant_type`. A new account's contact email is the invitation email when X returns another email or none. An unavailable team still finishes the invitation. A closed team shows the period-ended sentence and adds no role. The page has no password form. Quickstart scenario 10 is the list.

### Implementation for User Story 4

- [X] T031 [US4] Create the invitation's join offer in `src/actions/tenancy.rs` inside the same transaction as `invite`, depending on T030 and T007. Set `JoinOffer.invitation_id`, leave `JoinOffer.application_id` null, and set `JoinOffer.expires_at` from the invitation's existing seven-day expiry. Put the signed join URL on `TeamInvitation` in `src/mail/team_invitation.rs` and `resources/views/mail/team-invitation.html`. An application offer and an invitation offer do not replace each other.
- [X] T032 [US4] Finish an invitation offer from `src/http/handlers/join_offer_completions.rs` and `src/actions/applications.rs`, depending on T031. Call spec 001 `accept_invitation` for `Invitation.role_name`. Do not call `finish_member_join` or `finish_founding_join`. An unavailable team still finishes. A closed team stops and leaves `JoinOffer.consumed_at` null. The page in `resources/views/joins/` shows the team name and the offered role. An existing owner or member stays in place under spec 001.

**Checkpoint**: Invitations and applications share the join page, and an invitation never founds a team.

---

## Phase 9: User Story 5 - Prepare the operator and keep registration closed (Priority: P2)

**Goal**: The prepared operator signs in with X. Public registration and password sign-in stay absent.

**Independent Test**: Confirm the prepared account can sign in with the X account @drewroberts and cannot sign in with a password. Attempt to open a public registration page and confirm it is absent.

### Tests for User Story 5

> Write these tests first. A test that already passes in `tests/auth.rs` stays as it is.

- [X] T033 [US5] Extend `tests/auth.rs` for any success criterion in quickstart scenario 11 that is not already asserted. The seeded operator drew@drewroberts.com signs in through the X account @drewroberts. A posted password is not a sign-in. `GET` of a public registration path is absent. A later change of the public handle does not create a second operator.

### Implementation for User Story 5

- [X] T034 [US5] Keep public registration, password sign-in, and password reset absent in `src/routes/web.rs`, `src/http/handlers/login.rs`, and `src/http/handlers/social.rs`, depending on T033. The operator remains the spec 001 seed in `database/seeders/mod.rs`. Add a route or a password check only when T033 shows the existing sign-in failing. A stored password remains unused.

**Checkpoint**: Spec 001's closed registration still holds after the join flow.

---

## Phase 10: Polish & Cross-Cutting Concerns

**Purpose**: Prove the stories together and leave the spec Draft

- [X] T035 [P] Add one scoping test in `tests/applications.rs` for SC-007. Create 1,000 tenants across more than one team and assert that a person working in one team sees only that team's applications. This is a scope assertion, not a load test.
- [X] T036 Run `cargo fmt --check`, `cargo clippy --all-targets`, and `cargo test` from the repository root and fix every failure these tasks introduced. `ApplicationForm` in `src/models/application.rs` still has only the `niche` variant.
- [X] T037 [P] Run `npm run check` after the CRM templates in `resources/views/applications/`, `resources/views/joins/`, and `resources/views/tenants/edit.html` change. The public fragment adds no JavaScript entry.
- [X] T038 Walk `specs/002-applications/quickstart.md` against the finished tests. The owner moved `spec.md` to Accepted. Leave `.specify/memory/constitution.md` unchanged. Leave `examples/drewroberts-forms.md` as an example. Do not commit and do not open a pull request unless the owner asks.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies.
- **Foundational (Phase 2)**: Depends on Setup. It blocks every story.
- **User stories**: Depend on Foundational. P1 order is US1, US2, US3, US6, US7. P2 order is US4, then US5.
- **Polish**: Depends on the stories that the owner wants in this increment.

### User Story Dependencies

- **US1 (P1)**: Starts after Foundational. No other story. MVP.
- **US2 (P1)**: Starts after Foundational. Tests build submitted rows with the factory. The live product path also needs US1.
- **US3 (P1)**: Starts after US2's offer row exists. Tests may build an approved application and a live offer with the factory once T006 and T007 exist, and the finish action needs T018's offer shape.
- **US6 (P1)**: Starts after US1 and US3. It proves the working team stays put.
- **US7 (P1)**: The CRM validation in T027 and T029 starts after Foundational. The public assertions in T028 need US1's routes.
- **US4 (P2)**: Starts after US3's join page. It adds the invitation offer.
- **US5 (P2)**: Starts after Foundational. It checks the spec 001 sign-in after the join work.

### Within Each User Story

- Tests fail before implementation.
- Models and actions land before the handlers that call them.
- A shared file is edited by one story at a time: `src/actions/applications.rs` runs US1, then US2, then US3, then US6, then US4.

### Parallel Opportunities

- T002 and T003.
- T009 and T010, alongside T004 once Setup is done.
- T006 alongside T009 and T010 after T004. T007 waits on T006.
- After T011: T012 and T013.
- After T015: T016 and T017.
- After T020: T023 alongside T021.
- T024 and T025.
- T027 and T028.
- T035 and T037 after the stories they cover.

---

## Parallel Example: User Story 1

```bash
# After T011 has failing tests:
Task: "Add the public fragments in resources/views/forms/"
Task: "Implement step 1 and step 2 in src/actions/applications.rs"
```

## Parallel Example: User Story 2

```bash
# After T015 has failing tests:
Task: "Add ApplicationApproved in src/mail/application_approved.rs"
Task: "Add the review screens in resources/views/applications/"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Finish Phase 1 and Phase 2.
2. Finish Phase 3.
3. Stop and run `cargo test forms`.
4. Continue only when the owner wants the next story.

### Incremental Delivery

1. Setup and Foundational.
2. US1, the public form.
3. US2, owner decisions.
4. US3, X join.
5. US6, another team.
6. US7, the owner configuration screen.
7. US4, invitations on the same page.
8. US5, confirm registration stays closed.
9. Polish.

### Parallel Team Strategy

1. Everyone finishes Setup and Foundational.
2. One person takes US1. Another takes the US7 CRM validation (T027 and T029) and the US2 factory-backed review once US1's action file is free, or after US1 merges.
3. US3 starts when the offer shape from US2 is in place.
4. US6 and US4 follow the join page.

---

## Notes

- `[P]` tasks use different files and do not wait on each other.
- `[USn]` maps the task to one spec story.
- See a story's tests fail before writing its handlers.
- Leave the spec Draft, and do not commit, unless the owner asks.
- The welcome headline stays `CRM run by W3RD Smith`.
