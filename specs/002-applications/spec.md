# Feature Specification: Applications

**Feature Branch**: `002-applications`

**Created**: 2026-12-10

**Amended**: 2026-12-10

**Status**: Draft

**Input**: User description: "HTMX application flow for niche sites, approval by a clan member, then registration with X on a clan-branded page of this product. Password sign-in and public registration stay off. Messaging, project management, and gigs come after this MVP. A person may apply to other clans and belong to more than one gamification-based project-management team."

## Project scope

This is the scope baseline for the applications project. Spec 001 is the predecessor. This specification does not reopen the clan privacy rules.

### Purpose

A visitor on a niche site can apply to the client that owns that site, including when they already belong to other clans or to other clients. A client belongs to one clan, and a clan may have many clients. A clan is a gamification-based project-management team. A person allowed to approve that client's applications can accept or decline the application. An accepted applicant receives a message and finishes on a page branded for that clan and client by signing in with X. The client's saved type decides the result. The usual client adds the applicant as an intern of that client's clan. A founding client creates a new clan and makes the applicant its owner. A person who already has an account keeps every membership they already hold. They keep working in the clan they were already working in until they switch.

### Stakeholders

- **Visitor**: a person on a niche site. They may have no account, or they may already belong to other clans or clients.
- **Client**: a customer inside one clan. The site, the application, and the applicant's membership belong to that client.
- **Approver**: a clan owner, a client owner of that client, or a person granted approval for the clan or for that client.
- **Applicant**: the visitor after an application exists, named by the email on that application.
- **Member**: a person who holds a clan role, a client role, or both. A clan owner or clan member covers every client in that clan. An intern can see that clan, see their own application, and comment, and cannot see other clients. A client role covers that client. The person works in one clan at a time.
- **Operator**: the prepared platform account that administers clan records under spec 001, and that approves applications only where a clan role or a client role already allows it.

### In scope

- A niche site showing a form that this product supplies, in two steps.
- Saving a started application at step 1 and a submitted application at step 2.
- Review, approval, decline, and a join message.
- Creating or matching an account by signing in with X, then applying the client's saved type: intern on that clan, or a new founded clan owned by the applicant.
- A person who already belongs to one or more clans or clients applying to another and holding each membership. The clan is the only project team. Clients are customers inside that team.
- Completing a spec 001 invitation through the same join page.
- Preparing the operator account, and offering no public registration and no password sign-in.

### Out of scope

- Messages between members, task boards, gigs, scores, ranks, and badges. The clan is the team a person joins here. The work of that team waits until this project and spec 001 are complete.
- Lead scores, calendars, and automatic follow-up of an unfinished application.
- Game opponents, chat, social feeds, billing, and sign-in with any provider other than X.
- A public directory of clans, and any group whose members come from more than one clan.

### Dependencies

- Spec 001 clans, memberships, invitations, and the rule that a public site may add a record and cannot read existing records.
- Spec 001 sign-in with X, and the rule that a password is not a way to sign in.

### Constraints

- Niche sites live in other repositories. This product does not host those sites.
- The form a site shows is the form this product just sent, including the hidden proof that it issued that form for that site.
- The join page is on this product, shows the clan's name and mark, and is where sign-in with X starts and finishes.
- One X sign-in serves every clan. A niche site does not run its own sign-in.
- Many clients may belong to one clan. Many sites may belong to one client. Clan-level approvers are shared by every client in the clan. A client owner approves that client. People who hold only a client role do not see another client's applications. A separate team is a separate clan.

### Baseline

This document is the baseline. A change to who may apply, who may approve, how an account is created, which client receives the membership, or whether a person may belong to more than one clan is a change to this specification before it is built.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Apply from a niche site (Priority: P1)

A visitor on a niche site sees an application form for that site's specialty and can complete it in two steps without leaving the site. Step 1 saves their contact details if they stop. Step 2 submits the application for review.

**Why this priority**: No later approval or membership exists until an application can be submitted. This story can be demonstrated with one site and one clan.

**Independent Test**: From a registered site, request the form, submit step 1, leave, and confirm the clan has a started application. Return and submit step 2, and confirm the same application is now submitted.

**Acceptance Scenarios**:

1. **Given** a registered site for an open clan, **When** a visitor opens a page that asks this product for the application form, **Then** the form appears inside that page with the choices for that site, the visitor's page address, and a hidden proof that this product issued the form for that site.
2. **Given** a valid step 1 with a specialty, an objective, a name, and an email, **When** the visitor submits it, **Then** the site's client has one started application for that email, and the page shows step 2 without a full reload of the niche site.
3. **Given** a started application, **When** the visitor submits a valid timeline, stage, budget, and brief, **Then** the same application becomes submitted and keeps the step 1 details and the site it came from.
4. **Given** a missing or invalid specialty, **When** the form is requested, **Then** the form uses that site's general choices and the page still loads.
5. **Given** a step with a missing required answer or an unusable email, **When** the visitor submits it, **Then** the form returns with those answers preserved, the problem marked on the field, and no second application created.
6. **Given** the same email and the same client already have a started or submitted application, **When** that person submits step 1 again, **Then** the open application is updated and a second one is not created.

---

### User Story 2 - Approve or decline an application (Priority: P1)

An approver working in the clan reviews submitted applications and accepts or declines each one. Acceptance sends one join message to the application email. Decline records the decision and does not create an account.

**Why this priority**: Membership is granted by a person, not by the act of applying. The story is demonstrable once Story 1 can produce a submitted application.

**Independent Test**: Submit an application, approve it as an owner, and confirm the join message goes only to that email and names only that clan. Decline a second application and confirm no join message and no account.

**Acceptance Scenarios**:

1. **Given** a clan owner working in the clan, **When** they open the review list, **Then** they see submitted applications for every client in that clan, including which client and site each came from, and they do not see applications from any other clan. **Given** a client owner working in that client, **When** they open the review list, **Then** they see that client's applications and no other client's.
2. **Given** a submitted application, **When** an approver accepts it, **Then** the applicant receives one message naming that clan and the site, with a link to a join page on this product, and no account exists yet.
3. **Given** a submitted application, **When** an approver declines it, **Then** the decision is recorded, no join message is sent, and no account is created.
4. **Given** a started application that never reached step 2, **When** an approver views it, **Then** it is visibly incomplete and cannot be accepted.
5. **Given** a member who has not been allowed to approve, **When** they try to review, accept, or decline, **Then** the product refuses and does not confirm another clan's applications.
6. **Given** a clan owner, **When** they allow a clan member to approve applications, **Then** that member can review and decide for every client while working in that clan. **When** a clan owner or that client's client owner allows a client member to approve, **Then** that person can decide for that client only. **When** the allowance is withdrawn, **Then** the person can no longer decide at that level.

---

### User Story 3 - Join the clan with X (Priority: P1)

The applicant opens the join message, lands on a page branded for that clan and client, and signs in with X. The client's saved type decides the membership. The usual client makes a new person an intern of that clan. A founding client creates a clan and makes that person its owner. A person who already has an account keeps that account.

**Why this priority**: This is the point where an application becomes a person who can later use a clan. Stories 1 and 2 have value as a review queue, and this story completes the membership outcome.

**Independent Test**: Approve an application for an intern client, open the join link, sign in with X as someone who has no account, and confirm one intern role on that clan and no other client visible. Repeat with a founding client and confirm one new clan owned by that person and no role added on the source clan.

**Acceptance Scenarios**:

1. **Given** a fresh approval link, **When** the applicant opens it, **Then** they see a page on this product showing that clan's name and mark, that client's name, and the site name when the client has more than one site.
2. **Given** that page for an intern client, **When** the applicant signs in with an X account that has no user yet, **Then** the product creates one account, stores the application email as the contact email, stores a password that is never shown or sent, adds the intern role on that client's clan, makes that clan the one they are working in, and marks the application joined.
3. **Given** an X account that already belongs to a user, **When** that person completes an intern join for a client in another clan, **Then** they gain the intern role on that clan, their existing email is left as it is, a second account is not created, and they continue working in the clan they were already working in.
4. **Given** an X account that already holds owner or member on that clan, **When** they complete an intern join for it, **Then** they are told they already belong and the higher role stays in place.
5. **Given** a founding client, **When** a new applicant finishes the join, **Then** one new clan exists, that person is its owner, the new clan's type is founded, and they have no role on the source clan. **When** they already work in another clan, **Then** that working clan stays until they switch. **When** they already own a clan founded from this same client, **Then** no second clan is created.
6. **Given** an expired, replaced, or already used join link, **When** someone opens it, **Then** the page explains that a new approval is required and does not create an account.
7. **Given** the applicant stops on the X consent screen, **When** they return, **Then** no account is created and the approval can still be used until it expires.
8. **Given** an approved application, **When** the clan owner changes that client's type before the join is finished, **Then** the join still follows the type saved when the application was approved.

---

### User Story 4 - Come back, and accept an invitation the same way (Priority: P2)

A member signs in again with the same X account. An invitation from spec 001 uses the same branded join page and the same X sign-in, whether or not that email already has an account.

**Why this priority**: The clan is usable after the first join. Invitations must not grow a second way to create accounts. This story follows the first successful join.

**Independent Test**: Sign out and sign in again with the same X account, and confirm the same person and memberships. Send an invitation to a new email, finish it with X, and confirm one new member and no password form.

**Acceptance Scenarios**:

1. **Given** a member who joined with X, **When** they sign in again with that same X account, **Then** they enter as the same person even if their public handle on X has changed.
2. **Given** a valid invitation to an email that already has an account, **When** that person signs in with the X account already on that account, **Then** they become a member under the rules in spec 001.
3. **Given** a valid invitation to an email with no account, **When** that person opens the invitation and signs in with X, **Then** the product creates the account the same way as an approved application and adds the membership.
4. **Given** any sign-in or join page, **When** a person looks for a way to register with an email and a password, or to sign in with a password, **Then** no such form is offered.

---

### User Story 5 - Prepare the operator and keep registration closed (Priority: P2)

Before visitors apply, the product has one operator account for Drew, tied to his email and his X account. Nobody else can create an account except through an approval or an invitation.

**Why this priority**: The operator has to exist so the first clan can be owned and the first applications can be approved. Closed registration is part of the same promise as Story 4 and can be checked on its own.

**Independent Test**: Confirm the prepared account can sign in with the X account @drewroberts and cannot sign in with a password. Attempt to open a public registration page and confirm it is absent.

**Acceptance Scenarios**:

1. **Given** a fresh installation, **When** setup finishes, **Then** an account exists for drew@drewroberts.com linked to the X account whose handle is @drewroberts, with a stored password that is never shown, and that account is the operator described in spec 001.
2. **Given** that prepared account, **When** Drew signs in with that X account, **Then** he enters as that operator. A later change to the public handle does not create a second account.
3. **Given** any visitor, **When** they try to create an account without an approval link or an invitation, **Then** the product refuses and no account is created.

---

### User Story 6 - Apply to another clan or another client (Priority: P1)

A person who already belongs to a clan applies through another client's site. That other client may be in the same clan or in another clan. After approval they sign in with the same X account. An intern client adds the intern role on that client's clan. A founding client creates a clan they own. They keep every membership they already had and continue working in the clan they were already working in until they switch. Owner and member already cover every client, so an intern join does not replace those roles. Each clan is one gamification-based project-management team.

**Why this priority**: People ask to join teams they were not invited to, and they keep the memberships they already hold. Stories 1 through 3 produce the application, the decision, and the join. This story is the outcome when the applicant already has an account.

**Independent Test**: Work in clan A. Submit a finished application on an intern client of open clan B. Approve it. Finish the join link with the same X account. Confirm one account, an intern role on clan B, and that the working clan is still A. Repeat with a founding client and confirm a new founded clan, no role on clan B, and the working clan still A.

**Acceptance Scenarios**:

1. **Given** a person who belongs to a client of clan A and is working in it, **When** they complete a valid two-step application on a registered site of a client of open clan B, **Then** clan B's client has that application, clan A's records are unchanged, and the person is still working in clan A.
2. **Given** that application is for an intern client and is approved, **When** the person finishes the join link with the X account they already use, **Then** they hold an intern role on clan B, one account remains, and they are still working in clan A.
3. **Given** they are an intern in clan A, **When** they view applications, **Then** they see their own application and none of another client's.
4. **Given** the same email already has an open application with one client, **When** that person submits step 1 on another client's site, **Then** the other client has its own open application and the first client's open application is unchanged, whether or not both clients belong to the same clan.
5. **Given** the person already holds owner or member on that clan, **When** they finish an intern join for it, **Then** they are told they already belong and the higher role stays in place.
6. **Given** an intern client B in the same clan, **When** a person who is already an intern there finishes the join, **Then** they still hold one intern role, and they can see this application as their own.
7. **Given** a founding client, **When** a person who already works in a clan finishes the join, **Then** they own one new founded clan, they keep the role they already held, and they continue working in the earlier clan until they switch.

---

### Edge Cases

- A site that is not registered asks for a form or submits one. The product refuses, names no clan, and keeps nothing.
- The hidden proof is missing, altered, expired, or was issued for a different site. The submission is refused and nothing is kept.
- The challenge that accompanies the form is failed, or the same visitor submits faster than a person can. The submission is refused and nothing is kept.
- The clan is closed or unavailable. The site no longer accepts applications, and people who already hold a join link cannot finish it.
- The applicant leaves step 2 open until the form proof expires. They can request a fresh form. Answers they already saved on the started application remain for the approver. Their typed brief is not discarded by the refusal page; the page asks them to request a fresh form and continue the open application.
- Two approvers decide the same submitted application. The first decision stands. The second sees that it was already decided.
- The join message is forwarded. The person who signs in with X on that link is the person who becomes the member.
- X returns no email address. A new account still uses the email from the application or the invitation.
- The application email matches a user who signs in with a different X account. The membership is added to the X account that completed the link. The other user is not attached by email alone.
- An approver sends the join message again. The new link works and the previous link stops working.
- A joined or declined application is not approved a second time. The person may submit a new application after a decline.
- The same email has an open application for one client and the visitor submits on another client's site. Each client keeps its own open application.
- A person who already holds a clan role, or a role on that client, applies again. The application remains that client's record. Finishing the join does not add a second membership.
- An application to a second client is declined. Memberships the person already holds are unchanged, and they may apply to that client again.
- A person belongs to two clans and one of those clans is closed. That membership ends. The membership in the clan that remains open continues, and they can work in the clan that remains.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A registered site MUST be attached to exactly one client of an open clan. A clan MAY have many clients. A client MAY have many sites. Each site has its own address. The address with `www` and the same address without it are different sites when both are used.
- **FR-002**: When a registered site asks for the application form, this product MUST return that form for display on the site, including the choices configured for that site, the page address, and a hidden proof that this product issued the form for that site.
- **FR-003**: A submission MUST be accepted only when it includes a current proof issued for that same site, the challenge succeeds, and the pace is within the limit of a human visitor. Otherwise the product MUST refuse the submission, keep nothing from it, and name no clan.
- **FR-004**: Step 1 MUST record a started application for the client, its clan, the site, the specialty, the objective, the name, the email, and the campaign details the site passed. The page MUST then show step 2.
- **FR-005**: Step 2 MUST record the timeline, stage, budget, and brief on that same application and mark it submitted. Only a submitted application MAY be approved.
- **FR-006**: The product MUST keep at most one open application for the same email and client. A later step 1 from that email updates the open application. An open application for the same email on another client stays as it is. Open means started or submitted and not yet approved, declined, or joined.
- **FR-007**: Validation problems MUST return the form with the visitor's answers and a clear mark on each problem field. The response MUST NOT be a generic failure page.
- **FR-008**: A clan owner MUST be able to approve applications for every client while working in the clan. A client owner MUST be able to approve applications for that client. A clan owner MUST be able to grant and withdraw approval for a clan member, which covers every client in the clan. A clan owner or that client's client owner MUST be able to grant and withdraw approval for a client member, which covers that client only. A person without approval MUST NOT review, approve, or decline. The operator MUST NOT gain approval in a clan they do not belong to, and a client role MUST NOT grant approval for another client.
- **FR-009**: A clan-level approver working in a clan MUST see every client's applications in that clan, including incomplete ones and the client and site each came from, and MUST NOT see another clan's applications. A client-level approver MUST see that client's applications and MUST NOT see another client's.
- **FR-010**: Approving a submitted application MUST send one message to the application email. The message MUST name that clan, that client, and the site, and MUST link to a join page on this product. The message MUST NOT name any other clan or any other client. Approving MUST NOT create an account by itself.
- **FR-011**: Declining a submitted application MUST record the decision, MUST NOT send a join link, and MUST NOT create an account. A declined person MAY submit a new application.
- **FR-012**: The join link MUST expire seven days after it is sent. Sending it again MUST expire the previous link. An expired, replaced, or consumed link MUST NOT create an account.
- **FR-013**: The join page MUST show the clan's name and mark, the client's name, and the site name when that client has more than one site. Sign-in with X MUST start and finish on this product.
- **FR-014**: Completing a valid join link with an X account that has no user MUST create one account, store the application email as its contact email, store a password that is never shown and never sent, and follow the client type saved at approval. An intern type MUST add the intern role on that client's clan and MUST make that clan the one they are working in. A founding type MUST create one founded clan, make the new user its owner, and MUST add no role on the source clan. The new clan is the one they are working in. The application MUST be marked joined.
- **FR-015**: Completing a valid join link with an X account that already has a user MUST follow the client type saved at approval and MUST NOT create a second user. The user's existing contact email MUST stay as it is. Memberships they already hold MUST remain. If they were already working in a clan, that clan MUST stay the one they are working in. If they were working in none, the joined or founded clan MUST become the one they are working in. An intern join for a clan where they already hold owner or member MUST leave that role in place. A founding join for a person who already owns a clan founded from that client MUST NOT create a second clan.
- **FR-016**: The product MUST recognize a returning person by the same X account, including after the public handle changes. It MUST NOT treat the same email address, by itself, as the same person.
- **FR-017**: A spec 001 invitation MUST be completed on the same kind of join page and with the same X sign-in. An invitation MUST NOT offer a separate registration form.
- **FR-018**: The product MUST NOT offer public registration, password sign-in, or password reset. A stored password MUST NOT be accepted as a way to sign in.
- **FR-019**: Setup MUST prepare one operator account for drew@drewroberts.com linked to the X account @drewroberts, with a stored password that is never shown. That account is the operator in spec 001. A later change of the public handle MUST NOT create a second operator account.
- **FR-020**: A site that is not registered, or a clan that is closed or unavailable, MUST NOT accept an application. An outstanding join link for a clan that becomes closed or unavailable MUST stop working. The refusal MUST name no clan.
- **FR-021**: This feature MUST NOT add comment threads, messages between members, task boards, gigs, scores, ranks, badges, calendars, or automatic follow-up of a started application. The intern role from spec 001 includes the permission to comment. The threads themselves are later work. The clan from spec 001 is the gamification-based project-management team this feature adds a person to.
- **FR-023**: Approval MUST store the client's type with the application. The join MUST use that stored type. A later change to the client's type MUST affect only applications approved after the change. The usual type is intern. A clan owner chooses founding for the clients whose applicants receive a new clan.
- **FR-022**: A person who already belongs to one or more clans or clients MUST be able to apply to another client through that client's registered site, including a client in the same clan and a client in another open clan. The application MUST be kept only for the client that owns the site. Applying MUST leave existing memberships, the clan they are working in, and the client they are working in unchanged. One open application for an email on one client MUST leave an open application for that same email on another client in place.

### Key Entities

- **Site**: A public address attached to one client, with the form choices for that site and the name visitors see. Many sites may share one client. The client belongs to one clan.
- **Client**: A customer inside one clan, as defined by spec 001. Applications and the membership an application grants are kept for that client.
- **Application**: A request from one email through one site, kept for that site's client and for that client's clan. It is started, submitted, approved, declined, or joined. It holds the contact details, the qualification answers, the campaign details, and, once approved, the client type that the join will follow.
- **Join offer**: The single live permission for one approved application, or one invitation, to be finished by signing in with X. It expires, and a newer offer replaces it.
- **Approval ability**: The right to review and decide applications. Every clan owner holds it for every client in the clan. Every client owner holds it for that client. It may be granted to a clan member for the whole clan, or to a client member for that client.
- **User**: The personal account from spec 001. This feature creates one only when a join offer is finished with X, or prepares the operator account. One user may hold clan roles and client roles in many clans. Each clan is one gamification-based project-management team.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A visitor on a registered site sees the application form within 2 seconds of the page asking for it, and each valid step confirms within 2 seconds.
- **SC-002**: In acceptance tests, 100% of valid step 1 submissions leave a started application that can be found after the visitor leaves, and 100% of valid step 2 submissions update that same application to submitted.
- **SC-003**: In acceptance tests, 100% of submissions that fail the proof, the challenge, or the site check create no application and name no clan.
- **SC-004**: An approver can accept a submitted application and the applicant can finish the join page in under 5 minutes from opening the message, excluding time spent on X.
- **SC-005**: In acceptance tests, 100% of finished intern joins for a new person produce exactly one intern role on that clan, and 100% of finished founding joins produce exactly one founded clan owned by that person and no role on the source clan. 0% produce a second account for an X account that already had one.
- **SC-006**: 100% of attempts to register in public, or to sign in with a password, are unavailable, including for the prepared operator.
- **SC-007**: With 1,000 sites attached across clients and clans, a clan-level approver working in one clan still sees only that clan's applications, and a client-level approver still sees only that client's applications.
- **SC-008**: In acceptance tests, a person who already belongs to one clan and finishes an intern join for a client in a second clan holds the intern role there on the same account, remains working in the first clan, and sees none of the second clan's information until they switch.
- **SC-009**: In acceptance tests, a person who finishes an intern join for one client and then an intern join for a second client in the same clan holds one intern role on that clan, remains focused as they were, and sees their own applications. A clan owner or clan member of that clan sees both clients' applications. The intern sees none of the other client's information.
- **SC-010**: In acceptance tests, changing a client's type after approval leaves the stored join type unchanged, and the next application approved after the change follows the new type.

## Assumptions

- Spec 001 is accepted as the predecessor for clans, memberships, invitations, and sign-in with X. This specification cites those rules and does not replace them.
- The first site is drewroberts.com, attached to a client in a clan Drew owns. Its specialties and answer choices are configuration for that site, not a special case in the product. Other niche sites reuse the same two-step application with their own choices.
- Step 1 choices and step 2 choices are configured per site. A site without a matching specialty uses its general choices.
- The form proof lasts two hours. The join offer lasts seven days, matching an invitation.
- A human pace means no more than 10 submissions from the same visitor in an hour. Faster traffic is refused and nothing is kept.
- The person who completes X on a join link is the member, including when the message was forwarded.
- X may not provide an email address. The application or invitation email is the contact email for a new account.
- Clan-level approvers are shared by every client in a clan. A client owner approves that client. The usual client type adds an intern to the clan. A clan owner sets the founding type on the clients that should create a clan for the applicant. Separate teams mean separate clans.
- Clan owners already exist before the first application is approved, including the prepared operator for Drew's own clans. A site is attached to a client that owner has created.
- A clan is a gamification-based project-management team. A person may belong to many and works in one at a time, under spec 001. Applying does not require the visitor to already be signed in. The X account that finishes the join link is the person who gains the membership.
- Scores, ranks, badges, task boards, comment threads, messaging, and gigs are later work on that team. They are not estimated inside this baseline. The intern role still records the permission to comment.
