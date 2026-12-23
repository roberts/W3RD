# Implementation Plan: Admin

**Branch**: `003-admin` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/003-admin/spec.md`

**Note**: This template is filled in by the `/speckit-plan` command; its definition describes the execution workflow.

## Summary

`w3rd.io` stays the CRM host. A session there is limited to W3RD frens. The superadmin on that host can manage every team. `foid.farm` and `fee.farm` are the hosts for Foid Farm and Fee Farm, stored on the team rather than hardcoded. A farm host administers that farm and the child teams created when that farm approves a launch application. An unknown host, a team's CRM address, and a tenant's bare domain still select no team.

The team role is director. The directors of a team are its Bored of Directors. Every team has a required `chairman_id`. `cmo_id` is optional and empty means the chairman holds it. W3RD Smith is the CEO of every team and is not a user. Signed-in members and directors use `/admin` for the team they are working in. An intern of that working team uses `/account` and, on an open farm, `/apply`. An intern role on a farm does not block a child team where they are a director. Everyone can open `/`, which is the homepage, and the role redirect runs only when X sign-in finishes. Applications, tenants, projects, records, people, and invitations move under `/admin`. Account stays at `/account`. Working-team settings are `/admin/team`. The superadmin list stays `/admin/teams`. On `w3rd.io`, while the working team is W3RD frens, `/admin` is that team's dashboard. The superadmin and every director of W3RD frens see unfinished projects, approvals, and other human-in-the-loop items from every open team. A member who is not a director sees W3RD frens only. Opening one of those items assigns the director role on that team and does not change its chairman. Those directors are not superadmins. A guessed address does not grant the role, and the role remains after the item is finished. A farm's `/admin` stays that farm's own team admin. On the W3RD frens dashboard, unfinished items sort by `tenants.priority` descending, then oldest, then lower id. That integer is still the later agents' token weight. It is not an effort estimate and not a deadline.

Open enrollment is its own column. A launch form asks for a display name, a globally unique short name, and a pitch. Approval creates one founded, invite-only team, makes the applicant its chairman and a director, and sends no join message. A second team waits until that child team is closed. The source team is derived from `source_tenant_id` or, when that is empty, from W3RD frens. A project-type niche approval creates one project and no user, including when the starting project short name is taken. Shelve is a status and stays on `/admin`. The daily mail is only the still-submitted rows from the 24-hour window. A niche receipt names the tenant. A launch receipt names the farm. Both are sent as W3RD Smith at `smith@W3RD.io`. An admin host and a tenant domain cannot share a hostname. `tenants.priority` is 1 to 100, default 10, and only a director of W3RD frens edits it. `users.username` follows the X handle. When that handle is already stored for another user, the signing-in user takes it and the other user stores `{handle}-{their user id}` until their next X sign-in. A join for a team with no farm host, for a person who is not on W3RD frens, ends the CRM session and returns that team's `join_landing` page. Empty copy says "You joined {team display name}." External AHA sites keep the spec 002 public form on `w3rd.io`.

[spec.md](spec.md) is the behavior. Spec 001 and spec 002 stay in force where this spec does not name a change. This plan does not implement the feature. Spec 003 is still Draft.

## Technical Context

**Language/Version**: Rust edition 2024, Laravel for Rust 0.3

**Primary Dependencies**: `laravel-rust` 0.3 with `database-postgres`, the spec 001 team and role tables, Jinja, HTMX, Alpine.js, Tailwind CSS v4. X remains the only sign-in provider. Mail uses the framework from-address. The schedule clock uses `America/New_York`.

**Storage**: One Postgres database. New tables are projects, application summaries, and email verifications. Teams, applications, and team records gain columns. There is no second database and no GitHub table.

**Testing**: `#[laravel::test]` feature tests with `app.get` and `app.post`, `mail::fake`, and `app.travel_to`. The summary action is called directly. `schedule:run` is not the test.

**Target Platform**: Linux server. One Cloud Run service. Three public hosts are a load balancer in front of that service, described in `docs/deployment.md`. The application reads the `Host` header.

**Project Type**: Root web application. Product UI is server-rendered. Farm pages are ordinary CRM pages. The public niche fragment stays the spec 002 exception.

**Performance Goals**: An admin page for the working team renders within 2 seconds. The 1,000-row check from spec 002 stays a scoping test. This feature adds no load-test target.

**Constraints**: Interns never receive admin HTML. Another team's name is omitted from a refusal, except the unfinished items the W3RD frens dashboard is allowed to name. Public `/forms` answers only on the CRM host. Launch and verification routes answer only on an open farm. Pace for the verification email is the existing per-hour limiter pattern, inside the handler. Every outgoing message uses the configured from-address, which production sets to W3RD Smith `<smith@W3RD.io>`.

**Scale/Scope**: Two farm hosts at first, any later farm is the same columns. One launch tenant per farm. One waiting launch application per person per farm. One project per accepted niche application. One summary row per team per Eastern date.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Result |
| --- | --- |
| I. Spec Before Implementation | Pass for this plan. The plan cites `specs/003-admin/`. Implementation waits until the spec is no longer Draft and the repository owner has accepted it. |
| II. Owner Approval Gate | Pass. This command stops at design documents. The repository owner is not a team director. |
| III. Team Privacy | Pass with the exceptions in Complexity Tracking. A farm host lists only that farm and its child teams. A refusal omits a team the page is not allowed to name. On `w3rd.io`, a W3RD frens session manages the open teams that person belongs to. The W3RD frens dashboard names unfinished work from every open team for a director of W3RD frens and the superadmin, and opening one of those items assigns the director role. A member who is not a director does not see the other team's name. The superadmin can also open every team from `/admin/teams` without a role. |
| IV. Root-Anchored Application | Pass. Routes, handlers, models, migrations, and tests stay in the root application. |
| V. Contract Workspaces | Not touched. No chain code. |
| VI. Tests Prove Behavior | Pass. Quickstart names the feature tests. |
| VII. Small Surface | Pass. Host choice stays in `resolve_team`. One project model. No per-farm route file and no GitHub client. |
| VIII. Historical Data | Pass. Shelved applications, declined launches, closed projects, and consumed verifications stay stored. |
| IX. Closed Values | Pass. New names are Rust enums in text columns. No Postgres enum. |
| Server-rendered UI | Pass. New screens are Jinja under `resources/views/`, with HTMX for saves. No React, Vue, Svelte, or Inertia. |
| Secrets | Pass. The from-address, X credentials, and `APP_KEY` stay in the environment. |

Post-design re-check (2026-12-23, after the clarification session): the same results. The dashboard names other open teams' unfinished items and then assigns a director role. A guessed address grants no role. `join_landing` is a team column, not a second host. A username collision does not move the superadmin seat. The data model does not add a GitHub bot, a second database, a second priority column, or a tenant type for apex versus external repository.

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
src/http/handlers/admin.rs              # /admin home and the W3RD frens dashboard order
src/http/handlers/account.rs            # /account
src/http/handlers/farm.rs               # landing
src/http/handlers/apply.rs              # /apply and /apply/email
src/http/handlers/application_shelves.rs
src/http/handlers/projects.rs
src/http/handlers/current_team.rs       # switch stays; redirect respects the host
src/actions/applications.rs             # shelve, project approval, launch approval, receipt
src/actions/enrollment.rs               # open-farm sign-in, verification, join landing
src/actions/tenancy.rs                  # chairman, username collision, role grant from a dashboard item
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
database/migrations/0001_01_01_000000_create_users_table.rs   # username
database/migrations/0001_01_01_000003_create_teams_table.rs   # chairman_id, cmo_id, enrollment, admin_host, login_blurb, join_landing
database/migrations/0001_01_01_000008_create_tenants_table.rs # priority, primary_tenant_id, launch_tenant_id
database/migrations/0001_01_01_000009_add_team_source_tenant.rs # partial unique (chairman_id, source_tenant_id)
database/migrations/0001_01_01_000013_* through 000018_* # applications, projects, records, summaries, verifications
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

**Structure Decision**: Single root Laravel Rust application. CRM and farm screens extend `layouts.app`. The public niche fragment stays out of that layout. Farms are rows, not modules. `foid.farm` and `fee.farm` are not string literals in application code.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| Constitution III says any role on the working team can view that team's tenants. Spec 003 sends an intern away from `/admin`, so an intern does not see tenants, applications, projects, or records. | The repository owner decided intern work is `/account` and, on a farm, `/apply`. Open enrollment would otherwise show the farm's admin to every new X account. | A read-only intern admin was the spec 003 draft and was closed when the intern landing became `/account` only. Restoring it would put every open-enrollment account into the review screens. |
| Constitution III requires a role on a team before that team's information can be viewed. The superadmin on `w3rd.io` can open and manage any team without a role on it. The W3RD frens dashboard also names other open teams' unfinished items before the viewer has a role there. | One prepared account, recognized by the X account id that first verified as `drewroberts`, has to reach every team from the CRM. On a farm host that same user is limited to teams they belong to. Other directors of W3RD frens are not superadmins. Opening a dashboard item assigns them the director role on that team instead of a view without a role. | Requiring a membership on every team would put the superadmin onto farms and child teams they do not administer, and treating every W3RD frens director as a superadmin would widen the seat past the one linked X account. A view that cannot be opened would list work those directors cannot finish. |
