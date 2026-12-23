# Implementation Plan: Admin

**Branch**: `003-admin` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/003-admin/spec.md`

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

`w3rd.io` stays the CRM host and can manage every team a person belongs to. `foid.farm` and `tax.farm` are the first farm admin hosts, stored on the team rather than hardcoded. A farm host administers that farm and the child teams created when that farm approves a launch application. An unknown host, a team's CRM address, and a tenant's bare domain still select no team.

Signed-in members and owners use `/admin`. Interns use `/account` and, on an open farm, `/apply`. Applications, tenants, projects, records, people, and invitations move under `/admin`. Account stays at `/account`. Working-team settings are `/admin/team`. The operator list stays `/admin/teams`.

Open enrollment is its own column. A launch form asks for a display name, a globally unique short name, and a pitch. Approval creates one founded, invite-only team and sends no join message. A project-type niche approval creates one project and no user. Shelve is a status. Receipts and the 4:20pm US Eastern owner summary are sent as W3RD Smith at `smith@W3RD.io`. External AHA sites keep the spec 002 public form on `w3rd.io`.

[spec.md](spec.md) is the behavior. Spec 001 and spec 002 stay in force where this spec does not name a change. This plan does not implement the feature. Spec 003 is still Draft.

## Technical Context

**Language/Version**: Rust edition 2024, Laravel for Rust 0.3

**Primary Dependencies**: `laravel-rust` 0.3 with `database-postgres`, the spec 001 team and role tables, Jinja, HTMX, Alpine.js, Tailwind CSS v4. X remains the only sign-in provider. Mail uses the framework from-address. The schedule clock uses `America/New_York`.

**Storage**: One Postgres database. New tables are projects, application summaries, and email verifications. Teams, applications, and team records gain columns. There is no second database and no GitHub table.

**Testing**: `#[laravel::test]` feature tests with `app.get` and `app.post`, `mail::fake`, and `app.travel_to`. The summary action is called directly. `schedule:run` is not the test.

**Target Platform**: Linux server. One Cloud Run service. Three public hosts are a load balancer in front of that service, described in `docs/deployment.md`. The application reads the `Host` header.

**Project Type**: Root web application. Product UI is server-rendered. Farm pages are ordinary CRM pages. The public niche fragment stays the spec 002 exception.

**Performance Goals**: An admin page for the working team renders within 2 seconds. The 1,000-row check from spec 002 stays a scoping test. This feature adds no load-test target.

**Constraints**: Interns never receive admin HTML. Another team's name is omitted from a refusal. Public `/forms` answers only on the CRM host. Launch and verification routes answer only on an open farm. Pace for the verification email is the existing per-hour limiter pattern, inside the handler. Every outgoing message uses the configured from-address, which production sets to W3RD Smith `<smith@W3RD.io>`.

**Scale/Scope**: Two farm hosts at first, any later farm is the same columns. One launch tenant per farm. One waiting launch application per person per farm. One project per accepted niche application. One summary row per team per Eastern date.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Result |
| --- | --- |
| I. Spec Before Implementation | Pass for this plan. The plan cites `specs/003-admin/`. Implementation waits until the spec is no longer Draft and the owner has accepted it. |
| II. Owner Approval Gate | Pass. This command stops at design documents. |
| III. Team Privacy | Pass with the exception in Complexity Tracking. A farm host lists only that farm and its child teams. A refusal omits the other team's name. `w3rd.io` still limits a person to teams they belong to. |
| IV. Root-Anchored Application | Pass. Routes, handlers, models, migrations, and tests stay in the root application. |
| V. Contract Workspaces | Not touched. No chain code. |
| VI. Tests Prove Behavior | Pass. Quickstart names the feature tests. |
| VII. Small Surface | Pass. Host choice stays in `resolve_team`. One project model. No per-farm route file and no GitHub client. |
| VIII. Historical Data | Pass. Shelved applications, declined launches, closed projects, and consumed verifications stay stored. |
| IX. Closed Values | Pass. New names are Rust enums in text columns. No Postgres enum. |
| Server-rendered UI | Pass. New screens are Jinja under `resources/views/`, with HTMX for saves. No React, Vue, Svelte, or Inertia. |
| Secrets | Pass. The from-address, X credentials, and `APP_KEY` stay in the environment. |

Post-design re-check: the same results. The data model does not add a GitHub bot, a second database, or a tenant type for apex versus external repository.

## Project Structure

### Documentation (this feature)

```text
specs/003-admin/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── admin.md
│   ├── launch.md
│   ├── projects.md
│   └── mail.md
├── spec.md
└── tasks.md             # /speckit-tasks, not this command
```

### Source Code (repository root)

```text
src/http/middleware/resolve_team.rs     # CRM host, farm host, or no team
src/http/handlers/admin.rs              # /admin home
src/http/handlers/account.rs            # /account
src/http/handlers/farm.rs               # landing
src/http/handlers/apply.rs              # /apply and /apply/email
src/http/handlers/application_shelves.rs
src/http/handlers/projects.rs
src/http/handlers/current_team.rs       # switch stays; redirect respects the host
src/actions/applications.rs             # shelve, project approval, launch approval, receipt
src/actions/enrollment.rs               # open-farm sign-in and verification
src/actions/projects.rs
src/actions/summaries.rs                # 4:20pm Eastern summary
src/models/project.rs
src/models/application_summary.rs
src/models/email_verification.rs
src/models/team.rs                      # enrollment
src/models/application.rs               # shelved, accepted, launch
src/support/tenancy.rs                  # TenantType::Project
src/mail/application_received.rs
src/mail/application_summary.rs
src/mail/email_verification.rs
src/console/summarize_applications.rs
src/routes/web.rs
database/migrations/0001_01_01_000013_* through 000018_*
resources/views/admin/
resources/views/account/
resources/views/farms/
resources/views/apply/
resources/views/projects/
resources/views/mail/
tests/admin.rs
tests/account.rs
tests/launch.rs
tests/projects.rs
tests/application_summaries.rs
```

Existing application, tenant, record, membership, and invitation handlers stay. Their routes move under `/admin`. Public form handlers stay on `/forms` and gain a CRM-host check.

**Structure Decision**: Single root Laravel Rust application. CRM and farm screens extend `layouts.app`. The public niche fragment stays out of that layout. Farms are rows, not modules. `foid.farm` and `tax.farm` are not string literals in application code.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| Constitution III says any role on the working team can view that team's tenants. Spec 003 sends an intern away from `/admin`, so an intern does not see tenants, applications, projects, or records. | The owner decided intern work is `/account` and, on a farm, `/apply`. Open enrollment would otherwise show the farm's admin to every new X account. | A read-only intern admin was the spec 003 draft and was closed when the intern landing became `/account` only. Restoring it would put every open-enrollment account into the review screens. |
