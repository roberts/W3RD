# Specification Quality Checklist: Single-Database Multi-Tenancy

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


**Purpose**: Validate specification completeness and quality before proceeding to planning
**Created**: 2026-12-07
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

- Validation iteration 1 (2026-12-07): all items pass.
- Amendment review (2026-12-09): all items still pass. The spec includes a web address per clan, the outcome of an address that matches no open clan, a marked primary clan, owner and member as the only membership levels, and a configured operator who administers clan records from the primary address. Stories 5 and 6 cover FR-022 through FR-026.
- Amendment review (2026-12-10): all items still pass. The customer boundary is a clan. Sign-in is with X, public registration is not offered, and a password is not a way to sign in. A public site may add a new record to its clan and cannot read existing records. The clan web address opens this product and is separate from those sites. The spec stays in product language.
- Amendment review (2026-12-10, multi-team): all items still pass. A clan is a gamification-based project-management team. A person may belong to many clans and works in one at a time. Joining another clan by invitation or by an approved application adds a membership and leaves the working clan unchanged (Story 3 scenarios 5 and 6, FR-027, SC-011). Scores, ranks, badges, task boards, and gigs stay outside this feature. The clan remains the only project team.
- Amendment review (2026-12-10, clients): all items still pass. A clan has many clients (Story 7, FR-028 through FR-032, SC-012). Clan owner and clan member cover every client. Client roles cover one client. Both are memberships of the same account. The spec stays in product language.
- Amendment review (2026-12-10, intern and founding): all items still pass. Clan type is team or founded. Client type is intern or founding (FR-033, FR-034, Story 7 scenarios 7 and 8, SC-013). The usual join adds intern. A founding client creates one clan the applicant owns. Intern can see the clan, their own application, and comment, and cannot see other clients. Comment threads stay later work.
- Amendment review (2026-12-14, lifecycle, roles, address, and founding): all items still pass. Unavailable pauses a team and close ends its ordinary work. Both keep the records, and endings are stored as soft deletes. A person holds one role. Owner, member, and intern share one permission grid on every team. The usual join adds a member. A founding join creates one team with no tenants. The team's address is a CRM admin setting on W3RD.io and does not choose the working team. Setup creates the primary team and makes the operator its owner.
- Amendment review (2026-12-14, soft delete): all items still pass. Removal is a soft delete. The stored record stays and is no longer available (FR-018, FR-026, Assumptions). Closing a team and making it unavailable are not deletes.
- Amendment review (2026-12-14, teams and tenants): all items still pass. The privacy boundary is a team. A tenant belongs to exactly one team. Any role on the working team can view every tenant (Story 7, FR-003, FR-028 through FR-032, SC-012). There is no role that hides one tenant of that team. The usual join still adds intern. A founding tenant creates one team the applicant owns. The spec stays in product language. Charter 2.4.0.
- Amendment review (2026-12-14, one bare domain): all items still pass. A team has many tenants, and each tenant has at most one bare domain, unique across the product (Story 7 scenario 6, FR-022, FR-028, Tenant). The public website redirects www to that bare name. A www name, a scheme, and a path are not stored. The team's CRM address stays a separate admin field. The choices for the two form steps live on the tenant. There is no separate site record. The applications specification defines how the form uses that domain.
- Amendment review (2026-12-14, empty team): all items still pass. A new team has no tenants (Story 1, FR-001, FR-028, FR-033, SC-001). The primary team is the admin team. An owner of the admin team later approves each tenant onto a team and may approve more than one for the same team (Story 7, FR-028, SC-012). A team owner cannot add a tenant. Approving a tenant does not give the admin a role on that team.
- No [NEEDS CLARIFICATION] markers. Unspecified choices are recorded as assumptions: shared product and shared information store, personal accounts that are not auto-assigned, owner, member, and intern roles, seven-day invitations, an explicit current team, the primary mark, and the limited operator.
- Reviewed FR-001 through FR-026 against the acceptance scenarios in User Stories 1–6. FR-020's membership-privacy rule is covered by Story 2 scenario 11. FR-002 is stated as the shared-product outcome and does not name a storage technology.
- The word "database" appears only where the requested feature name is explained in plain language in Assumptions.
