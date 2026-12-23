# Specification Quality Checklist: Admin

**Purpose**: Validate specification completeness and quality before proceeding to planning
**Created**: 2026-12-15
**Feature**: [spec.md](../spec.md)

## Content Quality

- [x] No implementation details (languages, frameworks, APIs)
- [x] Focused on user value and business needs
- [x] Written for non-technical stakeholders
- [x] All mandatory sections completed

## Requirement Completeness

- [x] No [NEEDS CLARIFICATION] markers remain
- [x] Requirements are testable and unambiguous
- [x] Success criteria are measurable
- [x] Success criteria are technology-agnostic (no implementation details)
- [x] All acceptance scenarios are defined
- [x] Edge cases are identified
- [x] Scope is clearly bounded
- [x] Dependencies and assumptions identified

## Feature Readiness

- [x] All functional requirements have clear acceptance criteria
- [x] User scenarios cover primary flows
- [x] Feature meets measurable outcomes defined in Success Criteria
- [x] No implementation details leak into specification

## Notes

- Validation iteration 1 (2026-12-15): two wording gaps were tightened, then all items pass.
- Amendment review (2026-12-22, hosts, enrollment, and launch forms): all items still pass. `foid.farm` and `fee.farm` each administer that farm and the child teams its approved launch applications created. Most people use a farm and do not sign in on `w3rd.io`. The role on the working team decides `/admin`. Everyone can open `/`, and the role redirect runs only when X sign-in finishes. Every message is from W3RD Smith at `smith@W3RD.io`. Tenant type stays the approval outcome and does not mark apex versus external repository. Agent, GitHub, and constitution-drafting work is described in `docs/gitbots.md` and is out of this feature. No [NEEDS CLARIFICATION] markers were added. The 2026-12-23 review below narrows a CRM session to W3RD frens and reserves every-team access for the superadmin.
- Amendment review (2026-12-22, homepage and the seven follow-ups): all items still pass. `/` stays the homepage after sign-in. A launch receipt names the farm. A paused or closed farm enrolls no one and still admits current members and directors. An admin host and a tenant domain cannot match. Project approval still creates the project when the short name is taken. A second launch waits until the child team is closed. The daily mail is the 24-hour submitted window, and `/admin` keeps the backlog.
- Amendment review (2026-12-23, seats and farms): all items still pass. The team role is director and the group is the Bored of Directors. Every team has `chairman_id`. `cmo_id` is optional. W3RD Smith is the CEO and is not a user. The primary team is W3RD frens. The farms are Foid Farm at `foid.farm` and Fee Farm at `fee.farm`. `w3rd.io` signs in only W3RD frens. The superadmin is the linked X account id for `drewroberts`. `username` follows the X handle. `tenants.priority` is 1 to 100. The source team is derived. No [NEEDS CLARIFICATION] markers were added.
- Amendment review (2026-12-23, W3RD frens dashboard): all items still pass. On `w3rd.io`, `/admin` for W3RD frens tracks KPIs and leads with the projects, approvals, and other human-in-the-loop items that team's directors and members still have to finish (FR-046, SC-017). A farm's `/admin` stays that farm's own team admin. `tenants.priority` stays the later agents' token weight. No new [NEEDS CLARIFICATION] markers were added.
- Clarification session (2026-12-23): all items still pass. Directors of W3RD frens see every open team's unfinished work and become a director of that team when they open an item (FR-047, SC-018). A no-farm-host join ends the session on a custom landing page (FR-048, SC-019). A taken username moves the other user to `{handle}-{id}` (FR-043, SC-015). The dashboard sorts by higher `tenants.priority`, then oldest (SC-020). No checkbox changed.
- The summary window is half-open. A submission at 4:19pm US Eastern is in that day's summary. A submission at 4:20pm or later waits for the next day (FR-010, Edge Cases). The clock is US Eastern local time for every team, including the summer hour.
- The admin home lists applications, tenants, and projects (FR-002). On `w3rd.io`, while the working team is W3RD frens, that home is the dashboard in FR-046. Records stay in the menu for every role and are not a separate list on the home (Story 1, scenario 6, FR-003).
- The project scope section records the baseline: purpose, stakeholders, in and out of scope, dependencies, constraints, and the change rule. It does not add a second checklist inside the specification.
- User Story 5 and the approval-outcomes table are the review point for the project model. Member and founding approval stay as spec 002. A project-type tenant creates one project and accepts the application. The applicant becomes a contact, with no user and no role.
- Addresses in FR-034 are the product places. `/admin` is the member and director home. `/admin/teams` stays the superadmin's platform list. `/admin/team` is the working team's own settings. `/account` stays at the root. Spec 001 calls the superadmin the operator.
- Sign-in is described as X, which is the product decision. The repository is described as `owner/name`, which is the value a person saves. No language, framework, or storage choice is specified.
- No [NEEDS CLARIFICATION] markers. Defaults are in Assumptions: the receipt sentence, one external project type, hand-opened projects, no message to the contact on acceptance, and separate tenant and project repositories.
