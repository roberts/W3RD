# Implementation Plan: Applications

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


**Branch**: `002-applications` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/002-applications/spec.md`

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

Niche sites in other repositories ask W3RD for an application form for one specialty on one tenant. Each tenant has at most one bare domain. The owner sets that specialty list on the tenant's form in the CRM. The AHA site (Astro, HTMX, and Alpine) redirects `www` to that bare domain and asks from a page for one listed specialty. W3RD returns an HTML fragment for that specialty's choices. A missing or unlisted specialty gets "This form is unavailable." and stores nothing. A tenant that is closed, or whose team is closed or unavailable, gets "Applications for this period have ended. Check back later." and no form. A later step on an application that is already submitted gets "This application has already been submitted and is in the approval process." and leaves the stored answers in place. A submission while an approved application is still waiting to join gets "A join message was already sent." and leaves that application and its join link in place. Every other public refusal, including a `www` name, gets "This form is unavailable." An owner of the admin team adds the tenant first. A new team has none, and one team may receive many. An owner working in the team then sets that domain, the specialty list, and the niche form's choices. Each application stores the form `niche` when it is created. Step 2 answers keep the question key, the label the visitor was shown, and the value they picked. X username and GitHub username stay empty on this form. The owner approves or declines a submitted application. Approval queues one join message. The applicant finishes on the CRM host by signing in with X. The join calls spec 001's `finish_member_join` or `finish_founding_join`. An intern on that team becomes a member. An owner or member keeps that role. An invitation finishes on the same page as the role spec 001 offered.

[spec.md](spec.md) is the behavior. Spec 001's specification and [tasks.md](../001-single-db-tenancy/tasks.md) are the predecessor for teams, tenants, roles, close, unavailable, and the two join functions. Spec 001's plan, research, contracts, and quickstart still describe the earlier host-selected tenancy. Spec 001's data model matches the current teams and tenants. This plan does not follow the older documents.

Spec 002 is Accepted. The owner accepted the spec and asked for the application code in this plan.

## Technical Context

**Language/Version**: Rust 1.99, edition 2024, Laravel for Rust 0.3

**Primary Dependencies**: `laravel-rust` 0.3 with `database-postgres`, `spatie-laravel-permission` 0.1.5 as spec 001 configures it, `spatie-laravel-honeypot` 0.1.5 (`spatie_honeypot`) for the public form's invisible challenge, Jinja, HTMX, Alpine.js, Tailwind CSS v4. X is the custom social provider from spec 001. Google, GitHub, and Microsoft stay unused.

**Storage**: One Postgres database. Applications and join offers are new tables. `tenants.domain`, `tenants.step_one_choices`, and `tenants.step_two_choices` are columns spec 001 adds. There is no `sites` table. Teams, roles, and invitations stay the spec 001 tables.

**Testing**: `#[laravel::test]` feature tests with `app.get` and `app.post`, `mail::fake`, `queue::fake`, `app.travel`, and `with_ip`. Direct tests call the join and decision actions.

**Target Platform**: Linux server. The signed-in CRM is the configured CRM host. Public forms are called by Astro, HTMX, and Alpine sites in other repositories.

**Project Type**: Root web application. Product UI is server-rendered. The public form is the cross-origin HTML fragment this specification introduces.

**Performance Goals**: An open tenant with its bare domain set receives the form, and a valid step confirms, within 2 seconds. Lookup is by unique `tenants.domain`. The 1,000-tenant success criterion is a scoping test, not a load test.

**Constraints**: Public form responses are HTTP 200 HTML for the form, the period-ended sentence, the already-submitted sentence, the join-message sentence, the generic refusal, and field errors. The response carries no CRM session and no stored application. Pace uses `laravel::rate_limit` inside the handler so a limit does not become the framework's 429 page. The form proof is `laravel::crypt` and lasts two hours. The join link is `url::temporary_signed_route` for seven days and is also a stored offer so a resend can retire the previous link.

**Scale/Scope**: Many tenants per team, one bare domain per tenant, one open application per email per tenant, one live join offer per approved application and one live offer per invitation.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Result |
| --- | --- |
| I. Spec Before Implementation | Pass for this plan. The plan cites `specs/002-applications/`. Implementation waits until the spec is no longer Draft and the owner has accepted it. |
| II. Owner Approval Gate | Pass. This command stops at design documents. |
| III. Team Privacy | Pass with the exception recorded below. Review runs only for the working team. Setting a tenant's domain is the spec 001 tenant screen, limited to an owner of the working team. A public request for another address, including `www`, receives "This form is unavailable." and names no team. The period-ended sentence is returned only for that tenant's own bare-domain request. |
| IV. Root-Anchored Application | Pass. Routes, handlers, models, migrations, and tests stay in the root application. |
| V. Contract Workspaces | Not touched. No chain code. |
| VI. Tests Prove Behavior | Pass. Quickstart names the feature tests. Framework router and Spatie cache tests are out of scope. |
| VII. Small Surface | Pass. Application actions live in `src/actions/applications.rs` and call the two join functions spec 001 owns. No second membership store and no per-tenant route file. The domain is a column on the tenant, not a new resource. |
| VIII. Historical Data | Pass. Applications, decisions, and join offers stay stored. A step 2 answer keeps the label the visitor was shown, so a later edit to the tenant's choices leaves that application unchanged. Closing a tenant is spec 001's `deleted_at` on that tenant. This feature does not add a site row or `closed_at`. |
| IX. Closed Values | Pass. `ApplicationStatus` and `ApplicationForm` are Rust enums in `src/models/application.rs`. This feature stores `niche` and does not add a second form. Every form variant requires specialty and objective, and the variant names the rest of that form's required information. `TenantType` stays the spec 001 enum. Step 2 answers are JSON because each answer carries a key, a label, and a value. There is no Postgres enum. |
| Server-rendered UI | Pass. CRM screens are Jinja, HTMX, and Tailwind under `docs/frontend.md`. The public fragment does not use the CRM layout, React, Vue, Svelte, or Inertia. |
| Cross-origin fragment | Pass. This specification is the one that introduces that surface. |
| Untrusted public sites | Pass. Form routes do not accept a CRM session, do not use session CSRF, and credentials stay off. |
| Secrets | Pass. `APP_KEY`, the X client secret, and mail credentials stay in the environment. |

Post-design re-check: the same results. The data model, contracts, and quickstart do not add a channel read of stored applications, a second team table, or a delete of an application.

## Project Structure

### Documentation (this feature)

```text
specs/002-applications/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── public-form.md
│   ├── review.md
│   └── join.md
├── spec.md
└── tasks.md             # /speckit-tasks, not this command
```

### Source Code (repository root)

```text
src/actions/applications.rs          # submit, approve, decline, finish offer
src/http/handlers/tenants.rs         # spec 001; domain and choices are fields on that form
src/http/handlers/applications.rs    # review list and show
src/http/handlers/application_approvals.rs
src/http/handlers/application_declines.rs
src/http/handlers/application_join_offers.rs
src/http/handlers/forms.rs           # public fragment, no CRM layout
src/http/handlers/join_offers.rs     # CRM join page
src/http/middleware/form_origin.rs   # origin match and dynamic CORS for forms
src/models/application.rs
src/models/join_offer.rs
src/mail/application_approved.rs
src/routes/web.rs                    # CRM routes and form routes
database/migrations/                 # applications, join_offers; domain columns are spec 001
resources/views/applications/
resources/views/joins/
resources/views/forms/               # fragments only
resources/views/mail/application-approved.html
tests/forms.rs
tests/applications.rs
tests/joins.rs
```

**Structure Decision**: Single root Laravel Rust application. CRM screens extend `layouts.app`. Public form templates under `resources/views/forms/` are fragments and are styled with class hooks the niche page can read, because the niche site does not load W3RD's Tailwind build. Setting a domain updates the tenant row spec 001 already owns. It is not a new route file. Form routes are registered in `src/routes/web.rs` and are excluded from `resolve_team` and from `PreventRequestForgery`.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| Constitution III says a channel must not change records already kept. Spec FR-006 allows one update: a later step 1 for the same email and tenant replaces the `started` application. | The visitor continues one application that is not yet submitted. The response contains only the answers just submitted. A submitted application, an approved application, and its join offer are not updated. The page never receives a stored application, a roster, or another tenant. | Inserting a second open row would break the one-open-application rule. Updating a submitted application would replace the brief the owner is reviewing. Returning the stored row so the visitor can edit it would let the channel read a kept record. |
