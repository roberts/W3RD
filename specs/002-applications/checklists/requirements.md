# Specification Quality Checklist: Applications

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


**Purpose**: Validate specification completeness and quality before proceeding to planning
**Created**: 2026-12-10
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

- Validation iteration 1 (2026-12-10): all items pass.
- The project scope section records the PMP baseline: purpose, stakeholders, in and out of scope, dependencies, constraints, and the change rule. It does not add a second checklist inside the specification.
- Stories 1 through 3 are the critical path. Story 6 covers applying to a further team or tenant. Stories 4 and 5 close invitations, return visits, and the prepared operator.
- Amendment review (2026-12-10, multi-team): all items still pass. A person who already belongs to a clan can apply through another clan's site, finish with the same X account, and hold both memberships while still working in the first clan (Story 6, FR-015, FR-022, SC-008). Each clan is a gamification-based project-management team. Messages, task boards, gigs, scores, ranks, and badges stay out of scope.
- Amendment review (2026-12-10, clients): all items still pass. A site belongs to one client, and a clan may have many clients. One open application is per email per client. A clan-level approver sees every client in the working clan. A client-level approver sees that client (Story 2, Story 6, FR-001, FR-006, FR-008).
- Amendment review (2026-12-10, intern and founding): all items still pass. The client type saved at approval chooses the join (FR-014, FR-015, FR-023, Story 3, SC-005, SC-010). Intern adds the intern role on that clan. Founding creates one clan the applicant owns and adds no role on the source clan. A later edit of the client type does not change an outstanding join.
- Amendment review (2026-12-14, member join and owner approval): all items still pass. Signed-in and signed-out visitors can view a site's form. The usual approval adds a member of that tenant's team. A founding approval creates one team with no tenants and makes the applicant its owner. Approval belongs to the owner role. A later project type that requires no registration is reserved and out of scope.
- Amendment review (2026-12-14, teams and tenants): all items still pass. A site belongs to one tenant, and a team may have many tenants. Anyone on the working team can see every tenant's applications. Approval is team-wide (Story 2, Story 6, FR-008, FR-009, SC-007, SC-009). The tenant type saved at approval adds a member on that team or creates one founded team. The spec stays in product language.
- Amendment review (2026-12-14, public form and site registration): all items still pass. Story 7 lets an owner register and close a site. A public site may update only the open application for the email just submitted, and the page shows that submission rather than a stored application (FR-006). A registered site that is closed, whose tenant is closed, or whose team is closed or unavailable shows "Applications for this period have ended. Check back later." with no form (FR-003, FR-020, SC-011). Unknown sites, bad proofs, the invisible challenge, and the pace limit show "This form is unavailable." (FR-024, SC-003). Invitation joins add the offered member or intern role (Story 4, FR-017, SC-013). Finishing a live join marks the application joined even when the role stays in place (FR-012, SC-012). Decisions store the owner and the time, and applications stay stored (FR-023). No new tenant pause was added.
- Amendment review (2026-12-14, one bare domain): all items still pass. The site record is removed. A tenant belongs to one team, a team has many tenants, and each tenant has at most one bare domain (Story 7, FR-001, FR-022, Tenant). The public website redirects www to that bare name. A www request to this product shows "This form is unavailable." Closing the tenant, or closing or pausing its team, shows the period-ended sentence. There is no separate site close. The spec stays in product language.
- Amendment review (2026-12-14, empty team): all items still pass. A new team has no tenants. The admin team adds each tenant, and may add more than one to the same team, before the team owner sets the bare domain (FR-001, Story 7, Tenant). The team owner cannot add a tenant.
- Sign-in is described as X, which is the product decision, not an implementation choice. The form proof, the join offer, and the stored password are described by what the person and the approver experience. The two public sentences are the visitor-facing results, not a transport or framework choice.
- No [NEEDS CLARIFICATION] markers. Defaults are in Assumptions: two-hour form proof, seven-day join offer, ten submissions an hour, one bare domain per tenant with www redirected by the public website, and drewroberts.com as the first configured domain.
