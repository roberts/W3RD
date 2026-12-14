# Feature Specification: Applications

**Feature Branch**: `002-applications`

**Created**: 2026-12-10

**Amended**: 2026-12-14

**Status**: Draft

**Input**: User description: "HTMX application flow for niche sites, approval by a team member, then registration with X on a page for that team and tenant. Password sign-in and public registration stay off. Messaging, project management, and gigs come after this MVP. A person may apply to other teams and belong to more than one gamification-based project-management group."

## Project scope

This is the scope baseline for the applications project. Spec 001 is the predecessor. This specification does not reopen the team privacy rules.

### Purpose

A visitor on a niche site can apply to the tenant that owns that site, including when they already belong to other teams or to other tenants. A tenant belongs to one team, and a team may have many tenants. A team is the gamification-based project-management group. A person allowed to approve that team's applications can accept or decline the application. An accepted applicant receives a message and finishes on a page for that team and tenant by signing in with X. The tenant's saved type decides the result. The usual tenant adds the applicant as an intern of that tenant's team. A founding tenant creates a new team and makes the applicant its owner. A person who already has an account keeps every membership they already hold. They keep working in the team they were already working in until they switch.

### Stakeholders

- **Visitor**: a person on a niche site. They may have no account, or they may already belong to other teams or tenants.
- **Tenant**: a customer inside one team. The site, the application, and the applicant's membership belong to that tenant. A screen may label a tenant as a brand. Brand is a label, not a second record.
- **Approver**: a team owner, or a person granted approval for that team.
- **Applicant**: the visitor after an application exists, named by the email on that application.
- **Member**: a person who holds a team role. Any role can see every tenant in the team they are working in. An intern can see that team, see every tenant, see their own application, and comment, and cannot manage the team. The person works in one team at a time.
- **Operator**: the prepared platform account that administers team records under spec 001, and that approves applications only where a team role already allows it.

### In scope

- A niche site showing a form that this product supplies, in two steps.
- Saving a started application at step 1 and a submitted application at step 2.
- Review, approval, decline, and a join message.
- Creating or matching an account by signing in with X, then applying the tenant's saved type: intern on that team, or a new founded team owned by the applicant.
- A person who already belongs to one or more teams applying to another tenant and holding each membership. The team is the only project group. Tenants are customers inside that team.
- Completing a spec 001 invitation through the same join page.
- Preparing the operator account, and offering no public registration and no password sign-in.

### Out of scope

- Messages between members, task boards, gigs, scores, ranks, and badges. The team is the group a person joins here. The work of that team waits until this project and spec 001 are complete.
- Lead scores, calendars, and automatic follow-up of an unfinished application.
- Game opponents, chat, social feeds, billing, and sign-in with any provider other than X.
- A public directory of teams, and any group whose members come from more than one team.

### Dependencies

- Spec 001 teams, tenants, memberships, invitations, and the rule that a public site may add a record and cannot read existing records.
- Spec 001 sign-in with X, and the rule that a password is not a way to sign in.

### Constraints

- Niche sites live in other repositories. This product does not host those sites.
- The form a site shows is the form this product just sent, including the hidden proof that it issued that form for that site.
- The join page is on this product, shows the team's name and mark, and is where sign-in with X starts and finishes.
- One X sign-in serves every team. A niche site does not run its own sign-in.
- Many tenants may belong to one team. Many sites may belong to one tenant. A person on the team can see every tenant's applications. Approval for the team covers every tenant. A separate team is a separate privacy boundary.

### Baseline

This document is the baseline. A change to who may apply, who may approve, how an account is created, which tenant receives the application, or whether a person may belong to more than one team is a change to this specification before it is built.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Apply from a niche site (Priority: P1)

A visitor on a niche site sees an application form for that site's specialty and can complete it in two steps without leaving the site. Step 1 saves their contact details if they stop. Step 2 submits the application for review.

**Why this priority**: No later approval or membership exists until an application can be submitted. This story can be demonstrated with one site and one team.

**Independent Test**: From a registered site, request the form, submit step 1, leave, and confirm the team has a started application. Return and submit step 2, and confirm the same application is now submitted.

**Acceptance Scenarios**:

1. **Given** a registered site for an open team, **When** a visitor opens a page that asks this product for the application form, **Then** the form appears inside that page with the choices for that site, the visitor's page address, and a hidden proof that this product issued the form for that site.
2. **Given** a valid step 1 with a specialty, an objective, a name, and an email, **When** the visitor submits it, **Then** the site's tenant has one started application for that email, and the page shows step 2 without a full reload of the niche site.
3. **Given** a started application, **When** the visitor submits a valid timeline, stage, budget, and brief, **Then** the same application becomes submitted and keeps the step 1 details and the site it came from.
4. **Given** a missing or invalid specialty, **When** the form is requested, **Then** the form uses that site's general choices and the page still loads.
5. **Given** a step with a missing required answer or an unusable email, **When** the visitor submits it, **Then** the form returns with those answers preserved, the problem marked on the field, and no second application created.
6. **Given** the same email and the same tenant already have a started or submitted application, **When** that person submits step 1 again, **Then** the open application is updated and a second one is not created.

---

### User Story 2 - Approve or decline an application (Priority: P1)

An approver working in the team reviews submitted applications and accepts or declines each one. Acceptance sends one join message to the application email. Decline records the decision and does not create an account.

**Why this priority**: Membership is granted by a person, not by the act of applying. The story is demonstrable once Story 1 can produce a submitted application.

**Independent Test**: Submit an application, approve it as an owner, and confirm the join message goes only to that email and names only that team. Decline a second application and confirm no join message and no account.

**Acceptance Scenarios**:

1. **Given** a person who holds any role on the team and is working in it, **When** they open the review list, **Then** they see applications for every tenant in that team, including which tenant and site each came from, and they do not see applications from any other team.
2. **Given** a submitted application, **When** an approver accepts it, **Then** the applicant receives one message naming that team and the site, with a link to a join page on this product, and no account exists yet.
3. **Given** a submitted application, **When** an approver declines it, **Then** the decision is recorded, no join message is sent, and no account is created.
4. **Given** a started application that never reached step 2, **When** an approver views it, **Then** it is visibly incomplete and cannot be accepted.
5. **Given** a member or intern who has not been allowed to approve, **When** they try to accept or decline, **Then** the product refuses. They can still see the team's applications.
6. **Given** a team owner, **When** they allow a team member to approve applications, **Then** that member can decide for every tenant while working in that team. **When** the allowance is withdrawn, **Then** the person can no longer decide.

---

### User Story 3 - Join the team with X (Priority: P1)

The applicant opens the join message, lands on a page for that team and tenant, and signs in with X. The tenant's saved type decides the membership. The usual tenant makes a new person an intern of that team. A founding tenant creates a team and makes that person its owner. A person who already has an account keeps that account.

**Why this priority**: This is the point where an application becomes a person who can later use a team. Stories 1 and 2 have value as a review queue, and this story completes the membership outcome.

**Independent Test**: Approve an application for an intern tenant, open the join link, sign in with X as someone who has no account, and confirm one intern role on that team and that every tenant of the team is visible. Repeat with a founding tenant and confirm one new team owned by that person and no role added on the source team.

**Acceptance Scenarios**:

1. **Given** a fresh approval link, **When** the applicant opens it, **Then** they see a page on this product showing that team's name and mark, that tenant's name, and the site name when the tenant has more than one site.
2. **Given** that page for an intern tenant, **When** the applicant signs in with an X account that has no user yet, **Then** the product creates one account, stores the application email as the contact email, stores a password that is never shown or sent, adds the intern role on that tenant's team, makes that team the one they are working in, and marks the application joined.
3. **Given** an X account that already belongs to a user, **When** that person completes an intern join for a tenant in another team, **Then** they gain the intern role on that team, their existing email is left as it is, a second account is not created, and they continue working in the team they were already working in.
4. **Given** an X account that already holds owner or member on that team, **When** they complete an intern join for it, **Then** they are told they already belong and the higher role stays in place.
5. **Given** a founding tenant, **When** a new applicant finishes the join, **Then** one new team exists, that person is its owner, the new team is a founded team, and they have no role on the source team. **When** they already work in another team, **Then** that working team stays until they switch. **When** they already own a team founded from this same tenant, **Then** no second team is created.
6. **Given** an expired, replaced, or already used join link, **When** someone opens it, **Then** the page explains that a new approval is required and does not create an account.
7. **Given** the applicant stops on the X consent screen, **When** they return, **Then** no account is created and the approval can still be used until it expires.
8. **Given** an approved application, **When** the team owner changes that tenant's type before the join is finished, **Then** the join still follows the type saved when the application was approved.

---

### User Story 4 - Come back, and accept an invitation the same way (Priority: P2)

A member signs in again with the same X account. An invitation from spec 001 uses the same join page and the same X sign-in, whether or not that email already has an account.

**Why this priority**: The team is usable after the first join. Invitations must not grow a second way to create accounts. This story follows the first successful join.

**Independent Test**: Sign out and sign in again with the same X account, and confirm the same person and memberships. Send an invitation to a new email, finish it with X, and confirm one new member and no password form.

**Acceptance Scenarios**:

1. **Given** a member who joined with X, **When** they sign in again with that same X account, **Then** they enter as the same person even if their public handle on X has changed.
2. **Given** a valid invitation to an email that already has an account, **When** that person signs in with the X account already on that account, **Then** they become a member under the rules in spec 001.
3. **Given** a valid invitation to an email with no account, **When** that person opens the invitation and signs in with X, **Then** the product creates the account the same way as an approved application and adds the membership.
4. **Given** any sign-in or join page, **When** a person looks for a way to register with an email and a password, or to sign in with a password, **Then** no such form is offered.

---

### User Story 5 - Prepare the operator and keep registration closed (Priority: P2)

Before visitors apply, the product has one operator account for Drew, tied to his email and his X account. Nobody else can create an account except through an approval or an invitation.

**Why this priority**: The operator has to exist so the first team can be owned and the first applications can be approved. Closed registration is part of the same promise as Story 4 and can be checked on its own.

**Independent Test**: Confirm the prepared account can sign in with the X account @drewroberts and cannot sign in with a password. Attempt to open a public registration page and confirm it is absent.

**Acceptance Scenarios**:

1. **Given** a fresh installation, **When** setup finishes, **Then** an account exists for drew@drewroberts.com linked to the X account whose handle is @drewroberts, with a stored password that is never shown, and that account is the operator described in spec 001.
2. **Given** that prepared account, **When** Drew signs in with that X account, **Then** he enters as that operator. A later change to the public handle does not create a second account.
3. **Given** any visitor, **When** they try to create an account without an approval link or an invitation, **Then** the product refuses and no account is created.

---

### User Story 6 - Apply to another team or another tenant (Priority: P1)

A person who already belongs to a team applies through another tenant's site. That other tenant may be in the same team or in another team. After approval they sign in with the same X account. An intern tenant adds the intern role on that tenant's team. A founding tenant creates a team they own. They keep every membership they already had and continue working in the team they were already working in until they switch. Owner and member already cover the team, so an intern join does not replace those roles. Each team is one gamification-based project-management group.

**Why this priority**: People ask to join teams they were not invited to, and they keep the memberships they already hold. Stories 1 through 3 produce the application, the decision, and the join. This story is the outcome when the applicant already has an account.

**Independent Test**: Work in team A. Submit a finished application on an intern tenant of open team B. Approve it. Finish the join link with the same X account. Confirm one account, an intern role on team B, and that the working team is still A. Repeat with a founding tenant and confirm a new founded team, no role on team B, and the working team still A.

**Acceptance Scenarios**:

1. **Given** a person who belongs to a tenant of team A and is working in it, **When** they complete a valid two-step application on a registered site of a tenant of open team B, **Then** team B's tenant has that application, team A's records are unchanged, and the person is still working in team A.
2. **Given** that application is for an intern tenant and is approved, **When** the person finishes the join link with the X account they already use, **Then** they hold an intern role on team B, one account remains, and they are still working in team A.
3. **Given** they are an intern in team A, **When** they view applications, **Then** they see every tenant's applications in team A and none from another team.
4. **Given** the same email already has an open application with one tenant, **When** that person submits step 1 on another tenant's site, **Then** the other tenant has its own open application and the first tenant's open application is unchanged, whether or not both tenants belong to the same team.
5. **Given** the person already holds owner or member on that team, **When** they finish an intern join for it, **Then** they are told they already belong and the higher role stays in place.
6. **Given** an intern tenant in the same team, **When** a person who is already an intern there finishes the join, **Then** they still hold one intern role, and they can see this application and every tenant on that team.
7. **Given** a founding tenant, **When** a person who already works in a team finishes the join, **Then** they own one new founded team, they keep the role they already held, and they continue working in the earlier team until they switch.

---

### Edge Cases

- A site that is not registered asks for a form or submits one. The product refuses, names no team, and keeps nothing.
- The hidden proof is missing, altered, expired, or was issued for a different site. The submission is refused and nothing is kept.
- The challenge that accompanies the form is failed, or the same visitor submits faster than a person can. The submission is refused and nothing is kept.
- The team is closed or unavailable. The site no longer accepts applications, and people who already hold a join link cannot finish it.
- The applicant leaves step 2 open until the form proof expires. They can request a fresh form. Answers they already saved on the started application remain for the approver. Their typed brief is not discarded by the refusal page; the page asks them to request a fresh form and continue the open application.
- Two approvers decide the same submitted application. The first decision stands. The second sees that it was already decided.
- The join message is forwarded. The person who signs in with X on that link is the person who becomes the member.
- X returns no email address. A new account still uses the email from the application or the invitation.
- The application email matches a user who signs in with a different X account. The membership is added to the X account that completed the link. The other user is not attached by email alone.
- An approver sends the join message again. The new link works and the previous link stops working.
- A joined or declined application is not approved a second time. The person may submit a new application after a decline.
- The same email has an open application for one tenant and the visitor submits on another tenant's site. Each tenant keeps its own open application.
- A person who already holds a role on that team applies again. The application remains that tenant's record. Finishing the join does not add a second membership.
- An application to a second tenant is declined. Memberships the person already holds are unchanged, and they may apply to that tenant again.
- A person belongs to two teams and one of those teams is closed. That membership ends. The membership in the team that remains open continues, and they can work in the team that remains.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A registered site MUST be attached to exactly one tenant of an open team. A team MAY have many tenants. A tenant MAY have many sites. Each site has its own address. The address with `www` and the same address without it are different sites when both are used.
- **FR-002**: When a registered site asks for the application form, this product MUST return that form for display on the site, including the choices configured for that site, the page address, and a hidden proof that this product issued the form for that site.
- **FR-003**: A submission MUST be accepted only when it includes a current proof issued for that same site, the challenge succeeds, and the pace is within the limit of a human visitor. Otherwise the product MUST refuse the submission, keep nothing from it, and name no team.
- **FR-004**: Step 1 MUST record a started application for the tenant, its team, the site, the specialty, the objective, the name, the email, and the campaign details the site passed. The page MUST then show step 2.
- **FR-005**: Step 2 MUST record the timeline, stage, budget, and brief on that same application and mark it submitted. Only a submitted application MAY be approved.
- **FR-006**: The product MUST keep at most one open application for the same email and tenant. A later step 1 from that email updates the open application. An open application for the same email on another tenant stays as it is. Open means started or submitted and not yet approved, declined, or joined.
- **FR-007**: Validation problems MUST return the form with the visitor's answers and a clear mark on each problem field. The response MUST NOT be a generic failure page.
- **FR-008**: A team owner MUST be able to approve applications for every tenant while working in the team. A team owner MUST be able to grant and withdraw approval for a team member, which covers every tenant in the team. A person without approval MUST NOT approve or decline. Any role on the team MUST be able to view every tenant's applications while working in that team. The operator MUST NOT gain approval in a team they do not belong to.
- **FR-009**: A person working in a team MUST see every tenant's applications in that team, including incomplete ones and the tenant and site each came from, and MUST NOT see another team's applications.
- **FR-010**: Approving a submitted application MUST send one message to the application email. The message MUST name that team, that tenant, and the site, and MUST link to a join page on this product. The message MUST NOT name any other team or any other tenant. Approving MUST NOT create an account by itself.
- **FR-011**: Declining a submitted application MUST record the decision, MUST NOT send a join link, and MUST NOT create an account. A declined person MAY submit a new application.
- **FR-012**: The join link MUST expire seven days after it is sent. Sending it again MUST expire the previous link. An expired, replaced, or consumed link MUST NOT create an account.
- **FR-013**: The join page MUST show the team's name and mark, the tenant's name, and the site name when that tenant has more than one site. Sign-in with X MUST start and finish on this product.
- **FR-014**: Completing a valid join link with an X account that has no user MUST create one account, store the application email as its contact email, store a password that is never shown and never sent, and follow the tenant type saved at approval. An intern type MUST add the intern role on that tenant's team and MUST make that team the one they are working in. A founding type MUST create one founded team, make the new user its owner, and MUST add no role on the source team. The new team is the one they are working in. The application MUST be marked joined.
- **FR-015**: Completing a valid join link with an X account that already has a user MUST follow the tenant type saved at approval and MUST NOT create a second user. The user's existing contact email MUST stay as it is. Memberships they already hold MUST remain. If they were already working in a team, that team MUST stay the one they are working in. If they were working in none, the joined or founded team MUST become the one they are working in. An intern join for a team where they already hold owner or member MUST leave that role in place. A founding join for a person who already owns a team founded from that tenant MUST NOT create a second team.
- **FR-016**: The product MUST recognize a returning person by the same X account, including after the public handle changes. It MUST NOT treat the same email address, by itself, as the same person.
- **FR-017**: A spec 001 invitation MUST be completed on the same kind of join page and with the same X sign-in. An invitation MUST NOT offer a separate registration form.
- **FR-018**: The product MUST NOT offer public registration, password sign-in, or password reset. A stored password MUST NOT be accepted as a way to sign in.
- **FR-019**: Setup MUST prepare one operator account for drew@drewroberts.com linked to the X account @drewroberts, with a stored password that is never shown. That account is the operator in spec 001. A later change of the public handle MUST NOT create a second operator account.
- **FR-020**: A site that is not registered, or a team that is closed or unavailable, MUST NOT accept an application. An outstanding join link for a team that becomes closed or unavailable MUST stop working. The refusal MUST name no team.
- **FR-021**: This feature MUST NOT add comment threads, messages between members, task boards, gigs, scores, ranks, badges, calendars, or automatic follow-up of a started application. The intern role from spec 001 includes the permission to comment. The threads themselves are later work. The team from spec 001 is the gamification-based project-management group this feature adds a person to.
- **FR-022**: A person who already belongs to one or more teams MUST be able to apply to another tenant through that tenant's registered site, including a tenant in the same team and a tenant in another open team. The application MUST be kept only for the tenant that owns the site. Applying MUST leave existing memberships and the team they are working in unchanged. One open application for an email on one tenant MUST leave an open application for that same email on another tenant in place.
- **FR-023**: Approval MUST store the tenant's type with the application. The join MUST use that stored type. A later change to the tenant's type MUST affect only applications approved after the change. The usual type is intern. A team owner chooses founding for the tenants whose applicants receive a new team.

### Key Entities

- **Site**: A public address attached to one tenant, with the form choices for that site and the name visitors see. Many sites may share one tenant. The tenant belongs to one team.
- **Tenant**: A customer inside one team, as defined by spec 001. Applications and the membership an application grants are kept for that tenant and its team.
- **Application**: A request from one email through one site, kept for that site's tenant and for that tenant's team. It is started, submitted, approved, declined, or joined. It holds the contact details, the qualification answers, the campaign details, and, once approved, the tenant type that the join will follow.
- **Join offer**: The single live permission for one approved application, or one invitation, to be finished by signing in with X. It expires, and a newer offer replaces it.
- **Approval ability**: The right to review and decide applications. Every team owner holds it for every tenant in the team. It may be granted to a team member for the whole team. Viewing the applications does not require this ability. Any role on the working team can see them.
- **User**: The personal account from spec 001. This feature creates one only when a join offer is finished with X, or prepares the operator account. One user may hold a team role in many teams. Each team is one gamification-based project-management group.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A visitor on a registered site sees the application form within 2 seconds of the page asking for it, and each valid step confirms within 2 seconds.
- **SC-002**: In acceptance tests, 100% of valid step 1 submissions leave a started application that can be found after the visitor leaves, and 100% of valid step 2 submissions update that same application to submitted.
- **SC-003**: In acceptance tests, 100% of submissions that fail the proof, the challenge, or the site check create no application and name no team.
- **SC-004**: An approver can accept a submitted application and the applicant can finish the join page in under 5 minutes from opening the message, excluding time spent on X.
- **SC-005**: In acceptance tests, 100% of finished intern joins for a new person produce exactly one intern role on that team, and 100% of finished founding joins produce exactly one founded team owned by that person and no role on the source team. 0% produce a second account for an X account that already had one.
- **SC-006**: 100% of attempts to register in public, or to sign in with a password, are unavailable, including for the prepared operator.
- **SC-007**: With 1,000 sites attached across tenants and teams, a person working in one team still sees only that team's applications, and a person on that team sees every tenant's applications.
- **SC-008**: In acceptance tests, a person who already belongs to one team and finishes an intern join for a tenant in a second team holds the intern role there on the same account, remains working in the first team, and sees none of the second team's information until they switch.
- **SC-009**: In acceptance tests, a person who finishes an intern join for one tenant and then an intern join for a second tenant in the same team holds one intern role on that team and sees both tenants' applications.
- **SC-010**: In acceptance tests, changing a tenant's type after approval leaves the stored join type unchanged, and the next application approved after the change follows the new type.

## Assumptions

- Spec 001 is accepted as the predecessor for teams, tenants, memberships, invitations, and sign-in with X. This specification cites those rules and does not replace them.
- The first site is drewroberts.com, attached to a tenant in a team Drew owns. Its specialties and answer choices are configuration for that site, not a special case in the product. Other niche sites reuse the same two-step application with their own choices.
- Step 1 choices and step 2 choices are configured per site. A site without a matching specialty uses its general choices.
- The form proof lasts two hours. The join offer lasts seven days, matching an invitation.
- A human pace means no more than 10 submissions from the same visitor in an hour. Faster traffic is refused and nothing is kept.
- The person who completes X on a join link is the member, including when the message was forwarded.
- X may not provide an email address. The application or invitation email is the contact email for a new account.
- Anyone on the team can see every tenant's applications. A team owner approves every tenant, and may grant that same team-wide approval to a member. The usual tenant type adds an intern to the team. A team owner sets the founding type on the tenants whose applicants receive a new team. A separate team is a separate privacy boundary.
- Team owners already exist before the first application is approved, including the prepared operator for Drew's own teams. A site is attached to a tenant that owner has created.
- A team is the gamification-based project-management group. A person may belong to many and works in one at a time, under spec 001. Applying does not require the visitor to already be signed in. The X account that finishes the join link is the person who gains the membership.
- Scores, ranks, badges, task boards, comment threads, messaging, and gigs are later work on that team. They are not estimated inside this baseline. The intern role still records the permission to comment.
