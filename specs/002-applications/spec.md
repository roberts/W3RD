# Feature Specification: Applications

**Feature Branch**: `002-applications`

**Created**: 2026-12-10

**Amended**: 2026-12-14

**Status**: Accepted

Spec 003 is the later specification for the project tenant type, the shelved decision, teams this product serves directly, open enrollment, and the signed-in launch form. The public niche form in this document stays the form for an external AHA site. This document keeps the words it was accepted with. Approval by the team owner means a director in spec 003. The stored role `owner` becomes `director`. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id`. The primary team is W3RD frens (`w3rd-frens`). The farm hosts are `foid.farm` and `fee.farm`. This feature's operator is spec 003's superadmin, recognized by the linked X account id. A session on `w3rd.io` is for W3RD frens. A signed-in fragment on an external AHA site is a later specification, not spec 003. Where the two differ, spec 003 applies. Spec 003 is still Draft. Tasks in this feature stay marked as they are.

**Input**: User description: "Application flow for niche sites, approval by the team owner, then registration with X on a page for that team and tenant. Password sign-in and public registration stay off. Messaging, project management, and gigs come after this MVP. A person may apply to other teams and belong to more than one gamification-based project-management group."

## Project scope

This is the scope baseline for the applications project. Spec 001 is the predecessor. This specification does not reopen the team privacy rules.

### Purpose

A visitor on a niche site can apply to the tenant whose bare domain that site uses, including when they already belong to other teams or to other tenants. A person who is signed in, and a person who is not, can view that site and its form. A tenant belongs to one team, and a team may have many tenants. Each tenant has at most one bare domain. The public website redirects `www` to that bare name before it asks this product. A team is the gamification-based project-management group. A new team has no tenants. An owner of the admin team, which is the primary team from spec 001, later approves each tenant onto a team and may approve more than one. The team owner then sets that tenant's bare domain and form choices, and accepts or declines the application. An accepted applicant receives a message and finishes on a page for that team and tenant by signing in with X. The tenant's saved type decides the result. The usual tenant adds the applicant as a member of that tenant's team. A founding tenant creates a new team with no tenants and makes the applicant its owner. A person who already has an account keeps every membership they already hold. They keep working in the team they were already working in until they switch. A tenant that is not accepting applications still answers the page, with one fixed sentence and no form.

### Stakeholders

- **Visitor**: a person on a niche site. They may have no account, or they may already belong to other teams or tenants.
- **Tenant**: belongs to exactly one team. The application and the applicant's membership belong to that tenant. The name visitors see is the tenant's display name. Each tenant has at most one bare domain. A screen may label a tenant as a brand. Brand is a label, not a second record.
- **Owner**: the team role that sets a tenant's bare domain and form choices, and that approves applications, after the admin team has added that tenant. Both are part of that role. Neither is granted to one person. Adding a tenant belongs to an owner of the admin team.
- **Applicant**: the visitor after an application exists, named by the email on that application.
- **Member**: the team role for a person who works on the team. They can see every tenant, see the roster, and add and update working records. An intern can see the team and every tenant, and can comment, and cannot see the roster or update working records. The person works in one team at a time.
- **Operator**: the prepared platform account that administers team records under spec 001, and that approves applications only where a team role already allows it.

### In scope

- An owner setting and changing one bare domain, and the form choices, on a tenant the admin team has already added to the team they are working in. Adding the tenant is spec 001.
- A niche site showing a form that this product supplies, in two steps, when that tenant is accepting applications.
- The fixed public sentence a tenant shows when it is not accepting applications, the fixed sentence shown when that email already has a submitted application, the fixed sentence shown when that email already has an approved application waiting to join, and the single generic sentence used for every other public refusal.
- Saving a started application at step 1 and a submitted application at step 2 for the niche form. The application keeps that form name. X username and GitHub username stay empty on this form.
- Review, approval, decline, the owner and time of that decision, and a join message.
- Creating or matching an account by signing in with X, then applying the tenant's saved type: member on that team, or a new founded team with no tenants owned by the applicant.
- A person who already belongs to one or more teams applying to another tenant and holding each membership. The team is the only project group. Tenants belong to that team.
- Completing a spec 001 invitation through the same join page, for the role that invitation offered.
- Preparing the operator account, and offering no public registration and no password sign-in.

### Out of scope

- Messages between members, task boards, gigs, scores, ranks, and badges. The team is the group a person joins here. The work of that team waits until this project and spec 001 are complete.
- Lead scores, calendars, and automatic follow-up of an unfinished application.
- Game opponents, chat, social feeds, billing, and sign-in with any provider other than X.
- A public directory of teams, and any group whose members come from more than one team.
- Approving an application as a project that does not require registration. The tenant type is reserved here. Spec 003 specifies that outcome.
- Any application form other than the niche form. Spec 003 specifies the signed-in launch form for a farm this product serves. File uploads and further social handles still wait.
- A different public sentence for each tenant, and a way for the visitor to tell a close from a pause.
- Pausing one tenant while its team stays open. Unavailable remains the team pause from spec 001.
- More than one public address on a tenant, and storing a `www` name. The public website redirects `www` to the bare domain.

### Dependencies

- Spec 001 teams, tenants, memberships, invitations, close, unavailable, the one bare domain on a tenant, and the rule that a tenant's public form may add a record for that tenant. The one change a public form may make to a record already kept is stated in this specification.
- Spec 001 sign-in with X, and the rule that a password is not a way to sign in.

### Constraints

- External niche sites live in other repositories. This specification does not host those sites. Each of those sites redirects `www` to its bare domain before it asks this product for a form. Spec 003 hosts `foid.farm` and `fee.farm` in this product, and those two are not external niche sites.
- The niche page asks this product for the form area when the visitor opens the page. A saved copy of the page does not keep an old form.
- The form a niche site shows is the form this product just sent, including the hidden proof that it issued that form for that tenant. The form area updates in place.
- The join page is on this product, shows the team's name and mark, and is where sign-in with X starts and finishes.
- One X sign-in serves every team. A niche site does not run its own sign-in. The public form does not use a CRM sign-in.
- Many tenants may belong to one team. Each tenant has at most one bare domain, and that domain is unique across the product. This product does not store a `www` address. A person on the team can see every tenant's applications. The owner approves every tenant. A separate team is a separate privacy boundary. The team's address in the CRM does not choose the tenant or the working team.
- The public sentence for a tenant that is not accepting applications is fixed: "Applications for this period have ended. Check back later." The public sentence for a later step 1 or step 2 whose email already has a submitted application for that tenant is fixed: "This application has already been submitted and is in the approval process." The public sentence for a submission whose email already has an approved, not-yet-joined application for that tenant is fixed: "A join message was already sent." The public sentence for every other public refusal is fixed: "This form is unavailable."

### Baseline

This document is the baseline. A change to who may apply, who may approve, how an account is created, which tenant receives the application, what a public form may change, or whether a person may belong to more than one team is a change to this specification before it is built.

## Clarifications

### Session 2026-12-14

- Q: If a person submits the public form again for the same email and the same tenant while an approved application is still waiting for them to join, what should the form do? → A: Store nothing and show "A join message was already sent." The approved application and its join link stay.
- Q: When a person who is already an intern on a team finishes an approved member join for a tenant of that team, what happens to their role? → A: The intern becomes a member. The page says the member role was added. The application is marked joined and the join link is spent.
- Q: When a person submits step 1 again on an application that is already submitted, which answers stay available for the owner to approve? → A: Leave the submitted application unchanged and store nothing. The form area shows "This application has already been submitted and is in the approval process."
- Q: When a person submits step 2 again for an application that is already submitted, what happens to that application? → A: Store nothing and show "This application has already been submitted and is in the approval process." The stored step 2 answers and brief stay.
- Q: When a visitor opens the form with no specialty, or with a specialty that tenant has not configured, which choices does the form show? → A: The owner sets a list of specialties on the tenant's form in the CRM. The niche site asks for the form from a page for one of those specialties. A listed specialty shows that specialty's choices. A missing or unlisted specialty shows "This form is unavailable." and stores nothing.
- Q: How should one applications table hold this form and later forms whose step 2 questions differ? → A: This specification has one form, the niche form. The application stores that form when it is created. Every form requires a specialty and an objective. The form also names the rest of the information it requires. Step 2 answers store the question key, the label the visitor was shown, and the value they picked. Timeline, stage, and budget are this form's questions. The brief is its own text. X username and GitHub username stay empty because this form does not ask for them.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Apply from a niche site (Priority: P1)

A visitor on a niche page for a specialty the owner listed for that tenant, signed in or not, sees an application form and can complete it in two steps without leaving the site. Step 1 saves their contact details if they stop. Step 2 submits the application for review. The form does not show records already kept, and it does not use a CRM sign-in.

**Why this priority**: No later approval or membership exists until an application can be submitted. This story can be demonstrated with one tenant and one team.

**Independent Test**: From an open tenant whose bare domain is set, request the form for a specialty on that tenant's list, submit step 1, leave, and confirm the team has a started application. Return and submit step 2, and confirm the same application is now submitted. Confirm the page showed the answers from that submission and no earlier stored application.

**Acceptance Scenarios**:

1. **Given** an open tenant of an open team whose bare domain is set and whose form lists a specialty, **When** a visitor opens the niche page for that specialty and that page asks this product for the application form, **Then** the form appears inside that page with that specialty's choices, the visitor's page address, and a hidden proof that this product issued the form for that tenant.
2. **Given** a valid step 1 with a specialty, an objective, a name, and an email, **When** the visitor submits it, **Then** that tenant has one started niche-form application for that email, the X username and GitHub username are empty, and the page shows step 2 without a full reload of the niche site. The page shows the answers from that submission.
3. **Given** a started application, **When** the visitor submits a valid timeline, stage, budget, and brief, **Then** the same application becomes submitted and keeps the step 1 details and the tenant it came from. Each step 2 answer keeps the question key, the label the visitor was shown, and the value they picked. The brief stays with the application. The X username and GitHub username stay empty.
4. **Given** a request with no specialty, or with a specialty that is not on that tenant's list, **When** the form is requested, **Then** the form area shows "This form is unavailable." and nothing is stored. The result names no team and no tenant.
5. **Given** a step with a missing required answer or an unusable email, **When** the visitor submits it, **Then** the form returns with those answers preserved, the problem marked on the field, and no second application created.
6. **Given** the same email and the same tenant already have a started application, **When** that person submits step 1 again, **Then** that started application is updated and a second one is not created. The page shows the answers from that submission and does not show a previously stored application.
7. **Given** the same email and the same tenant already have a submitted application, **When** that person submits step 1 or step 2 again, **Then** nothing is stored, the submitted application is unchanged, and the form area shows "This application has already been submitted and is in the approval process." The sentence names no team and no tenant. The owner can still approve or decline the stored application.
8. **Given** a person is signed in to the CRM, **When** they submit the form on a niche site, **Then** the application is kept for the email on the form and is not attached to that CRM sign-in. The person is attached only when a join is finished with X.
9. **Given** an approved application for an email and a tenant, and the join is not finished, **When** that email submits the form again for that tenant, **Then** nothing is stored, the approved application and its join link stay, and the form area shows "A join message was already sent." The sentence names no team and no tenant.

---

### User Story 2 - Approve or decline an application (Priority: P1)

An approver working in the team reviews submitted applications and accepts or declines each one. Acceptance sends one join message to the application email. Decline records the decision and does not create an account or send a message. The application stays stored either way.

**Why this priority**: Membership is granted by a person, not by the act of applying. The story is demonstrable once Story 1 can produce a submitted application.

**Independent Test**: Submit an application, approve it as an owner, and confirm the join message goes only to that email and names only that team and that tenant. Decline a second application and confirm no join message, no account, and a stored decision that names that owner and the time.

**Acceptance Scenarios**:

1. **Given** a person who holds any role on the team and is working in it, **When** they open the review list, **Then** they see applications for every tenant in that team, including which tenant each came from, and they do not see applications from any other team.
2. **Given** a submitted application, **When** an owner accepts it, **Then** the applicant receives one message naming that team and that tenant, with a link to a join page on this product, and no account exists yet. The application stores that owner, the time, and the tenant type in force at approval.
3. **Given** a submitted application, **When** an owner declines it, **Then** the decision stores that owner and the time, no join message is sent, and no account is created. The application stays stored. The person may submit a new application afterward.
4. **Given** a started application that never reached step 2, **When** an approver views it, **Then** it is visibly incomplete and cannot be accepted or declined.
5. **Given** a member or an intern, **When** they try to accept or decline, **Then** the product refuses. They can still see the team's applications. Approval stays with the owner role.
6. **Given** two owners decide the same submitted application, **When** the second decision arrives, **Then** the first decision stands, including the owner and the time it recorded.

---

### User Story 3 - Join the team with X (Priority: P1)

The applicant opens the join message, lands on a page for that team and tenant, and signs in with X. The tenant's saved type decides the membership. The usual tenant makes a new person a member of that team. A founding tenant creates a team with no tenants and makes that person its owner. A person who already has an account keeps that account. Finishing a live join link consumes that link and marks the application joined. An owner or member who already holds that role keeps it. An intern on that team becomes a member.

**Why this priority**: This is the point where an application becomes a person who can later use a team. Stories 1 and 2 have value as a review queue, and this story completes the membership outcome.

**Independent Test**: Approve an application for a member tenant, open the join link, sign in with X as someone who has no account, and confirm one member role on that team, that every tenant of the team is visible, and that the roster is visible. Repeat with a founding tenant and confirm one new team with no tenants, owned by that person, and no role added on the source team. Finish a member join for someone who already holds member and confirm the application is joined, the offer is spent, and the role is unchanged. Finish a member join for someone who holds intern on that team and confirm they hold member, the page says the member role was added, the application is joined, and the offer is spent.

**Acceptance Scenarios**:

1. **Given** a fresh approval link, **When** the applicant opens it, **Then** they see a page on this product showing that team's name and mark and that tenant's name.
2. **Given** that page for a member tenant, **When** the applicant signs in with an X account that has no user yet, **Then** the product creates one account, stores the application email as the contact email, stores a password that is never shown or sent, adds the member role on that tenant's team, makes that team the one they are working in, and marks the application joined. The contact email is the application email when X returns a different email or no email.
3. **Given** an X account that already belongs to a user, **When** that person completes a member join for a tenant in another team, **Then** they gain the member role on that team, their existing email is left as it is, a second account is not created, the application is marked joined, and they continue working in the team they were already working in.
4. **Given** an X account that already holds owner or member on that team, **When** they complete a member join for it, **Then** they are told they already belong, the role they hold stays in place, the join link is spent, and the application is marked joined.
5. **Given** an X account that holds intern on that team, **When** they complete a member join for it, **Then** they hold the member role, they hold no second role on that team, the page says the member role was added, the join link is spent, and the application is marked joined.
6. **Given** a founding tenant, **When** a new applicant finishes the join, **Then** one new founded team exists with no tenants, that person is its owner, the source tenant stays on its team, and they have no role on the source team. The page tells them the founded team was created. **When** they were working in no team, **Then** the new team is the one they are working in. **When** they already work in another team, **Then** that working team stays until they switch. **When** they already own a team founded from this same tenant, **Then** no second team is created, the page tells them so, the join link is spent, and the application is marked joined.
7. **Given** an expired, replaced, or already used join link, **When** someone opens it, **Then** the page explains that a new approval is required and does not create an account.
8. **Given** the applicant stops on the X consent screen, **When** they return, **Then** no account is created and the approval can still be used until it expires.
9. **Given** an approved application, **When** the team owner changes that tenant's type before the join is finished, **Then** the join still follows the type saved when the application was approved.
10. **Given** a live application join whose team is closed, whose team is unavailable, or whose tenant is closed, **When** the applicant opens the link, **Then** the page says the period has ended, the join is not finished, and no account is created.

---

### User Story 4 - Come back, and accept an invitation the same way (Priority: P2)

A member signs in again with the same X account. An invitation from spec 001 uses the same join page and the same X sign-in, whether or not that email already has an account. The page offers the role on that invitation, member or intern.

**Why this priority**: The team is usable after the first join. Invitations must not grow a second way to create accounts. This story follows the first successful join.

**Independent Test**: Sign out and sign in again with the same X account, and confirm the same person and memberships. Send an invitation for intern to a new email, finish it with X, and confirm one intern and no password form. Send an invitation for member and confirm one member. Confirm neither invitation creates a founded team.

**Acceptance Scenarios**:

1. **Given** a member who joined with X, **When** they sign in again with that same X account, **Then** they enter as the same person even if their public handle on X has changed.
2. **Given** a valid invitation that offers member or intern to an email that already has an account, **When** that person signs in with the X account already on that account, **Then** the page shows that team and the offered role, and they receive that role under the rules in spec 001. An existing owner or member stays in place. No founded team is created.
3. **Given** a valid invitation to an email with no account, **When** that person opens the invitation and signs in with X, **Then** the product creates the account with the invitation email as the contact email, including when X returns a different email or no email, and adds the role the invitation offered.
4. **Given** any sign-in or join page, **When** a person looks for a way to register with an email and a password, or to sign in with a password, **Then** no such form is offered.
5. **Given** a valid invitation and a team that is unavailable, **When** the invited person finishes the join, **Then** they receive the offered role and still cannot work in that team until it is available again. **Given** a team that is closed, **When** they open the invitation, **Then** the page says the period has ended and no role is added.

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

A person who already belongs to a team applies through another tenant's bare domain. That other tenant may be in the same team or in another team. After approval they sign in with the same X account. A member tenant adds the member role on that tenant's team. A founding tenant creates a team they own, with no tenants of its own. They keep every membership they already had and continue working in the team they were already working in until they switch. An existing owner or member role stays in place. Each team is one gamification-based project-management group.

**Why this priority**: People ask to join teams they were not invited to, and they keep the memberships they already hold. Stories 1 through 3 produce the application, the decision, and the join. This story is the outcome when the applicant already has an account.

**Independent Test**: Work in team A. Submit a finished application on a member tenant of open team B. Approve it. Finish the join link with the same X account. Confirm one account, a member role on team B, and that the working team is still A. Repeat with a founding tenant and confirm a new founded team with no tenants, no role on team B, and the working team still A.

**Acceptance Scenarios**:

1. **Given** a person who belongs to a tenant of team A and is working in it, **When** they complete a valid two-step application on the bare domain of a tenant of open team B, **Then** team B's tenant has that application, team A's records are unchanged, and the person is still working in team A.
2. **Given** that application is for a member tenant and is approved, **When** the person finishes the join link with the X account they already use, **Then** they hold a member role on team B, one account remains, the application is marked joined, and they are still working in team A.
3. **Given** they hold any role in team A, **When** they view applications, **Then** they see every tenant's applications in team A and none from another team.
4. **Given** the same email already has an open application with one tenant, **When** that person submits step 1 on another tenant's form, **Then** the other tenant has its own open application and the first tenant's open application is unchanged, whether or not both tenants belong to the same team.
5. **Given** the person already holds owner or member on that team, **When** they finish a member join for it, **Then** they are told they already belong, the role they hold stays in place, and the application is marked joined.
6. **Given** a member tenant in the same team, **When** a person who is already a member there finishes the join, **Then** they still hold one member role, the application is marked joined, and they can see this application and every tenant on that team.
7. **Given** a founding tenant, **When** a person who already works in a team finishes the join, **Then** they own one new founded team with no tenants, they keep the role they already held, and they continue working in the earlier team until they switch.

---

### User Story 7 - Set a tenant's bare domain (Priority: P1)

An owner working in the team sets one bare domain on a tenant the admin team has already added, and sets that tenant's form choices. The team owner cannot add the tenant. The domain is the bare name only, such as drewroberts.com. The public website redirects `www` to that name. This product stores one domain per tenant and does not store a `www` name. Closing the tenant, which spec 001 defines, stops new applications and keeps the tenant and the applications already stored.

**Why this priority**: Story 1 starts from a tenant whose bare domain is set. The admin team adds the tenant first. The owner has to be able to set and change that domain before a visitor can apply.

**Independent Test**: As an owner, set drewroberts.com on an open tenant, open that name, and see the form. Open www.drewroberts.com against this product and see "This form is unavailable." Close the tenant and see "Applications for this period have ended. Check back later." As a member, try to set a domain and be refused. Add a second tenant on the same open team with a different bare domain and see its form while the first tenant is closed.

**Acceptance Scenarios**:

1. **Given** an owner working in a team, **When** they set one bare domain, a list of specialties, and the choices for both steps on one of that team's tenants, **Then** that domain belongs to that tenant and a visitor who opens a page for one of those specialties sees the form. The name visitors see is the tenant's display name.
2. **Given** a bare domain already used by any tenant, **When** an owner tries to use it again, **Then** the product refuses and asks for a different domain. A name that starts with `www`, or that includes a scheme or a path, is refused and is not stored. A tenant has no second domain.
3. **Given** a tenant with a bare domain, **When** the owner changes that domain or the choices, **Then** the same tenant continues and applications already stored stay with it. The previous bare domain then answers "This form is unavailable."
4. **Given** a member or an intern, **When** they try to set or change a tenant's domain or choices, **Then** the product refuses. The operator is refused in a team they do not belong to.
5. **Given** an owner closes a tenant, **When** a visitor next opens that tenant's bare domain, **Then** the form area shows "Applications for this period have ended. Check back later." and no form. The tenant and its applications stay stored.
6. **Given** one tenant is closed and another tenant of the same open team has its own bare domain, **When** visitors open each domain, **Then** the closed tenant shows the period-ended sentence and the other tenant shows the form.

---

### Edge Cases

- A domain that is not stored on any tenant asks for a form or submits one. The form area shows "This form is unavailable." The product names no team and keeps nothing. A `www` name is this case, because the public website redirects it and this product does not store it.
- The niche site asks for the form with no specialty, or with a specialty that is not on that tenant's list. The form area shows "This form is unavailable." and nothing is stored. The result names no team and no tenant. A request for a specialty on the list shows that specialty's choices.
- A request for a different address receives "This form is unavailable." even when that other address belongs to a closed or unavailable tenant. The period-ended sentence is returned only for that tenant's own bare-domain request.
- The hidden proof is missing, altered, expired, or was issued for a different tenant. The form area shows "This form is unavailable." and nothing from that submission is kept.
- The challenge that accompanies the form is failed. The visitor sees no challenge to complete. The form area shows "This form is unavailable." and nothing is kept.
- The same network address sends an eleventh submission for one tenant within an hour, counting both steps. The form area shows "This form is unavailable." and nothing is kept. An open tenant does not show the period-ended sentence because of pace.
- The tenant is closed, its team is closed, or its team is unavailable. The form area shows "Applications for this period have ended. Check back later." and no form. Nothing from that request is stored. A started application already kept stays kept. A form already on screen, submitted after that change, receives the same sentence and adds nothing.
- A team is unavailable. Every tenant of that team shows the period-ended sentence. An application join stops. An invitation can still be finished, and the person cannot work in the team until it is available again.
- A team is closed. Every tenant shows the period-ended sentence. Application joins and invitation joins both stop. The join page says the period has ended.
- One tenant is closed. That tenant shows the period-ended sentence and its application joins stop. The team and its other tenants continue.
- Making a team available again does not reopen a closed team or a closed tenant. The public sentence does not tell the visitor which of those states applies, and it does not promise that a close will reopen.
- The applicant leaves step 2 open until the form proof expires. The refused submission is not stored. The page still shows the answers they just typed and asks them to request a fresh form. A later step 1 with the same email updates the started application. A later step 1 or step 2 on a submitted application stores nothing. The fresh form does not include answers already stored.
- Two owners decide the same submitted application. The first decision stands. The second sees that it was already decided.
- The join message is forwarded. The person who signs in with X on that link is the person who becomes the member, or who is told they already belong. The link is spent either way.
- X returns no email address, or a different email address. A new account still uses the email from the application or the invitation. An existing account keeps its contact email.
- The application email matches a user who signs in with a different X account. The membership is added to the X account that completed the link. The other user is not attached by email alone.
- An approver sends the join message again. The new link works and the previous link stops working.
- A joined or declined application is not approved a second time. The person may submit a new application after a decline. The earlier application stays stored.
- The same email has an open application for one tenant and the visitor submits on another tenant's form. Each tenant keeps its own open application.
- The same email already has a submitted application for that tenant. A later step 1 or step 2 stores nothing, leaves that application unchanged, including its step 2 answers and brief, and the form area shows "This application has already been submitted and is in the approval process." The sentence names no team and no tenant. The owner can still approve or decline the stored application. A later step 1 on a started application updates that started application. The first step 2 on a started application marks it submitted.
- The same email already has an approved application for that tenant, and the join is not finished. A later submission stores nothing, leaves the approved application and its join link in place, and the form area shows "A join message was already sent." The sentence names no team and no tenant. After that application is joined or declined, the same email may start a new application for that tenant.
- A person who already holds owner or member on that team applies again. Finishing the member join leaves that role in place, spends the link, and marks the application joined. A person who holds intern on that team and finishes a member join becomes a member, holds no second role there, spends the link, and marks the application joined.
- An application to a second tenant is declined. Memberships the person already holds are unchanged, and they may apply to that tenant again.
- A person belongs to two teams and one of those teams is closed. That membership ends for ordinary work. The membership in the team that remains open continues, and they can work in the team that remains. The closed team's applications stay stored for its owner.
- A started application is still incomplete. The owner can see it and cannot approve or decline it.
- A niche page that was saved while the form was open asks this product again when the visitor opens it. After the period has ended, the visitor sees the period-ended sentence.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A team owner working in the team MUST be able to set one bare domain on a tenant the admin team has already added to that team, together with a list of specialties and the choices for step 1 and step 2. Step 2 choices for the niche form are the questions timeline, stage, and budget. Each question has a stable key, a label, and its choices. A question key the niche form does not allow is refused. A later change to a label leaves a stored application on the label the visitor was shown. The team owner MUST NOT add the tenant. Adding a tenant is the admin-team approval in spec 001, and one team may receive more than one tenant that way. The domain is the hostname only and MUST be unique across the product. A name that starts with `www`, or that includes a scheme or a path, MUST be refused and MUST NOT be stored. A tenant has no second domain. The name visitors see is the tenant's display name from spec 001. A member and an intern MUST NOT set or change the domain or the choices. The operator MUST NOT do so in a team they do not belong to. The owner MUST be able to change the domain and the choices. A changed domain keeps applications with the same tenant, and the previous domain then answers as a domain that is not registered. Closing the tenant follows spec 001: the tenant and its applications stay stored, and new applications stop.
- **FR-002**: When a tenant that is accepting applications is asked for the application form on its bare domain for a specialty on that tenant's list, this product MUST return that form for display on the niche site, including that specialty's choices, the page address, and a hidden proof that this product issued the form for that tenant. The niche page MUST ask again when the visitor opens it. The owner sets the specialty list on the tenant's form in the CRM. A request with no specialty, or with a specialty that is not on that list, MUST show "This form is unavailable." and MUST store nothing. A tenant is accepting applications only when its bare domain is set, the tenant is open, and its team is open and available.
- **FR-003**: Each public form request or submission ends in one visitor-facing result. A tenant that is accepting applications receives the form. A tenant receives the sentence "Applications for this period have ended. Check back later." and no form when the tenant is closed, its team is closed, or its team is unavailable. Nothing from that request is stored. That sentence includes no team name, no tenant name, and no way to tell those states apart. A later step 1 or step 2 for an email that already has a submitted application for that tenant receives the sentence "This application has already been submitted and is in the approval process." Nothing is stored. That application stays submitted and unchanged. That sentence includes no team name and no tenant name. The owner can still approve or decline it. A submission for an email that already has an approved, not-yet-joined application for that tenant receives the sentence "A join message was already sent." Nothing is stored. The approved application and its join link stay. That sentence includes no team name and no tenant name. After that application is joined or declined, the same email may start a new application for that tenant. Every other public refusal receives the sentence "This form is unavailable." Nothing is stored, and the result names no team and does not use the period-ended sentence, the already-submitted sentence, or the join-message sentence. This generic sentence covers a domain that is not registered, including a `www` name, a missing specialty, a specialty that is not on that tenant's list, a proof that is missing, altered, expired, or issued for a different tenant, a failed challenge, and a pace above the limit. The period-ended sentence is returned only for that tenant's own bare-domain request.
- **FR-004**: Step 1 for a specialty on that tenant's list MUST record a started application for the niche form, the tenant, its team, the specialty, the objective, the name, the email, and the campaign details the niche site passed. The X username and the GitHub username stay empty. The page MUST then show step 2 and the answers from that submission. A step 1 whose specialty is missing or not on that list MUST store nothing and MUST show "This form is unavailable."
- **FR-005**: The first step 2 on a started niche-form application MUST record timeline, stage, and budget, each as the question key, the label the visitor was shown, and the single choice they picked, plus the brief, and mark the application submitted. A later step 2 on a submitted application MUST store nothing and MUST leave those answers and the brief unchanged. The form area shows "This application has already been submitted and is in the approval process." That sentence includes no team name and no tenant name. Only a submitted application MAY be approved or declined.
- **FR-006**: The product MUST keep at most one open application for the same email and tenant. Open means started or submitted and not yet approved, declined, or joined. A later step 1 for an email whose application for that tenant is started updates that application. That update is the only change a public form may make to a record already kept. A later step 1 or step 2 for an email whose application for that tenant is submitted stores nothing and leaves that application unchanged, including its step 2 answers and brief. The form area shows "This application has already been submitted and is in the approval process." That sentence includes no team name and no tenant name. The owner can still approve or decline the stored application. An open application for the same email on another tenant stays as it is. A submission for an email that already has an approved, not-yet-joined application for that tenant stores nothing and does not change that application. The response after a valid stored step contains the form and the answers from that submission. It does not contain a previously stored application, a roster, another tenant, or another team. The form does not use a CRM sign-in and does not attach the application to a person until a join is finished.
- **FR-007**: Validation problems on a genuine form MUST return the form with the visitor's answers and a clear mark on each problem field. That result is separate from the period-ended sentence, from "This application has already been submitted and is in the approval process.", from "A join message was already sent.", and from "This form is unavailable."
- **FR-008**: A team owner MUST be able to approve or decline submitted applications for every tenant while working in the team. Approval belongs to the owner role and MUST NOT be granted to one person. A member and an intern MUST NOT approve or decline. Any role on the team MUST be able to view every tenant's applications while working in that team, including incomplete ones. The operator MUST NOT gain approval in a team they do not belong to. A started application MUST NOT be approved or declined.
- **FR-009**: A person working in a team MUST see every tenant's applications in that team, including incomplete ones and the tenant each came from, and MUST NOT see another team's applications. A decided application shows the owner who decided it and the time.
- **FR-010**: Approving a submitted application MUST send one message to the application email. The message MUST name that team and that tenant, and MUST link to a join page on this product. The message MUST NOT name any other team or any other tenant. Approving MUST NOT create an account by itself. Approving MUST store the deciding owner, the time, and the tenant type with the application.
- **FR-011**: Declining a submitted application MUST store the deciding owner and the time, MUST keep the application, MUST NOT send a message, and MUST NOT create an account. A declined person MAY submit a new application. The first decision on a submitted application stands.
- **FR-012**: The join link MUST expire seven days after it is sent. Sending it again MUST expire the previous link. An expired, replaced, or consumed link MUST NOT create an account. Finishing a live link MUST consume it and mark the application joined, including when the role already held stays in place and including when a repeated founding join creates no second team.
- **FR-013**: The join page for an application MUST show the team's name and mark and the tenant's name. The join page for an invitation MUST show the team's name and the role the invitation offers. Sign-in with X MUST start and finish on this product. The page tells the person what the finish did: the member role was added, the founded team was created, the role they hold stayed in place, or no second founded team was created.
- **FR-014**: Completing a valid application join with an X account that has no user MUST create one account, store the application email as its contact email, store a password that is never shown and never sent, and follow the tenant type saved at approval. The contact email is the application email when X returns a different email or no email. A member type MUST add the member role on that tenant's team and MUST make that team the one they are working in. A founding type MUST create one founded team with no tenants, record the source tenant and the new user, make the new user its owner, and MUST add no role on the source team. The new team is the one they are working in. The application MUST be marked joined.
- **FR-015**: Completing a valid application join with an X account that already has a user MUST follow the tenant type saved at approval and MUST NOT create a second user. The user's existing contact email MUST stay as it is. Memberships they already hold on other teams MUST remain. If they were already working in a team, that team MUST stay the one they are working in. If they were working in none, the joined or founded team MUST become the one they are working in. A member join for a team where they already hold owner or member MUST leave that role in place, MUST tell them they already belong, MUST consume the link, and MUST mark the application joined. A member join for a team where they already hold intern MUST replace that role with member, MUST tell them the member role was added, MUST consume the link, and MUST mark the application joined. They hold one role on that team. A founding join for a person who already owns a team founded from that tenant MUST NOT create a second team, MUST tell them so, MUST consume the link, and MUST mark the application joined.
- **FR-016**: The product MUST recognize a returning person by the same X account, including after the public handle changes. It MUST NOT treat the same email address, by itself, as the same person.
- **FR-017**: A spec 001 invitation MUST be completed on the same kind of join page and with the same X sign-in. The page offers the invited role, member or intern, and finishing it adds that role under spec 001. An invitation MUST NOT apply a tenant type and MUST NOT create a founded team. An invitation MUST NOT offer a separate registration form. A new account from an invitation uses the invitation email as the contact email, including when X returns a different email or no email.
- **FR-018**: The product MUST NOT offer public registration, password sign-in, or password reset. A stored password MUST NOT be accepted as a way to sign in.
- **FR-019**: Setup MUST prepare one operator account for drew@drewroberts.com linked to the X account @drewroberts, with a stored password that is never shown. That account is the operator in spec 001. A later change of the public handle MUST NOT create a second operator account.
- **FR-020**: A tenant that is closed, whose team is closed, or whose team is unavailable, MUST show "Applications for this period have ended. Check back later." and MUST NOT accept an application. Other open tenants of an open team keep their forms. An application join MUST stop when its team is closed, its team is unavailable, or its tenant is closed. That join page says the period has ended and does not finish the join. An invitation MUST stop when its team is closed, and that join page says the period has ended. An invitation MUST remain finishable when the team is unavailable, under spec 001, and the person still cannot work in that team until it is available again. Closing one tenant MUST leave the team and its other tenants in place. Making a team available again MUST NOT reopen a closed team or a closed tenant.
- **FR-021**: This feature MUST NOT add comment threads, messages between members, task boards, gigs, scores, ranks, badges, calendars, or automatic follow-up of a started application. The owner, member, and intern roles from spec 001 include the permission to comment. The threads themselves are later work. The team from spec 001 is the gamification-based project-management group this feature adds a person to.
- **FR-022**: A person who already belongs to one or more teams MUST be able to apply to another tenant through that tenant's bare domain, including a tenant in the same team and a tenant in another open team. The application MUST be kept only for the tenant whose domain was asked. Applying MUST leave existing memberships and the team they are working in unchanged. One open application for an email on one tenant MUST leave an open application for that same email on another tenant in place.
- **FR-023**: Approval MUST store the tenant's type with the application, together with the deciding owner and the time. The join MUST use that stored type. A later change to the tenant's type MUST affect only applications approved after the change. The usual type adds a member. A team owner chooses founding for the tenants whose applicants receive a new team. A later project type that requires no registration is reserved and MUST NOT be completed by this feature. Decline MUST store the deciding owner and the time. An application and a decision MUST stay stored through join, decline, and close. The tenant stays stored when it is closed.
- **FR-024**: The challenge is invisible to a person completing the form. It is an empty field and a timing check. A submission that fails it receives "This form is unavailable." and keeps nothing. The pace limit is 10 submissions in an hour for one tenant from the same network address, counting both steps. Above that limit the result is "This form is unavailable." and nothing is kept. The form proof lasts two hours. A step submitted after the proof expires is not stored. The page shows the answers from that submission and asks the visitor to request a fresh form. A later step 1 with the same email updates the started application. A later step on a submitted application stores nothing. The fresh form does not include answers already stored.
- **FR-025**: This feature uses one form, the niche form. The application MUST store that form when the row is created, and a later form MUST leave it unchanged. Every form MUST require a specialty and an objective, and the form MUST name the rest of the information it requires. The niche form requires the name, the email, a timeline, a stage, a budget, and the brief. It does not ask for an X username or a GitHub username, and both stay empty. A missing specialty, objective, name, or email stores nothing. A handle, when a later form asks for one, is the value the applicant typed with one leading `@` removed. It does not choose the X account that finishes the join, it is not copied onto the person, and it is not unique. The status of an application remains started, submitted, approved, declined, or joined.

### Key Entities

- **Tenant**: Belongs to exactly one team, as defined by spec 001. A new team has none. An owner of the admin team adds each tenant, and may add more than one to the same team. It has at most one bare domain, unique across the product, a list of specialties on its form, and the choices for its two form steps. Its step 2 choices for the niche form are timeline, stage, and budget, each with a stable key, a label, and its choices. The niche site asks for the form for one specialty on that list. The display name is the name visitors see. Applications and the membership an application grants are kept for that tenant and its team. A closed tenant stops its own form. An unavailable team stops every tenant of that team. The public sentence is the same in both cases. A team has many tenants.
- **Application**: A request from one email through one tenant's bare domain, kept for that tenant and for that tenant's team. It records the niche form when it is created. It is started, submitted, approved, declined, or joined. It holds the contact details, the qualification answers, the step 2 answers, the brief, the campaign details, and, once decided, the owner who decided, the time, and, once approved, the tenant type that the join will follow. X username and GitHub username stay empty for the niche form. It stays stored after it is joined, declined, or its tenant or team is closed.
- **Join offer**: The single live permission for one approved application, or one invitation, to be finished by signing in with X. It expires, a newer offer replaces it, and finishing it consumes it. An application offer and an invitation offer do not replace each other. Finishing an application offer marks that application joined even when the membership does not change.
- **Approval**: The owner role's right to decide submitted applications for every tenant in the team, and to set each tenant's bare domain and form choices. It is not granted to one person. Viewing the applications does not require it. Any role on the working team can see them. A member and an intern cannot decide or set a domain.
- **User**: The personal account from spec 001. This feature creates one only when a join offer is finished with X, or prepares the operator account. A new account's contact email is the application email or the invitation email. One user may hold a team role in many teams. Each team is one gamification-based project-management group.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A visitor on an open tenant whose bare domain is set sees the application form within 2 seconds of the page asking for it, and each valid step confirms within 2 seconds.
- **SC-002**: In acceptance tests, 100% of first valid step 1 submissions leave a started application that can be found after the visitor leaves, and a later step 1 on that started application updates it. 100% of valid step 2 submissions on a started application update that same application to submitted. The page shows the answers from that submission and no previously stored application. A later step 1 or step 2 on a submitted application stores nothing and leaves that application unchanged.
- **SC-003**: In acceptance tests, 100% of unknown domains, including a `www` name, missing specialties, specialties that are not on that tenant's list, failed proofs, failed challenges, and over-pace submissions show "This form is unavailable.", create no application, and name no team. None of those results show the period-ended sentence. A request for a specialty on the list shows that specialty's choices.
- **SC-004**: An approver can accept a submitted application and the applicant can finish the join page in under 5 minutes from opening the message, excluding time spent on X.
- **SC-005**: In acceptance tests, 100% of finished member joins for a new person produce exactly one member role on that team, and 100% of finished founding joins produce exactly one founded team with no tenants, owned by that person, and no role on the source team. 0% produce a second account for an X account that already had one. A new account's contact email is the application or invitation email.
- **SC-006**: 100% of attempts to register in public, or to sign in with a password, are unavailable, including for the prepared operator.
- **SC-007**: With 1,000 tenants, each with its own bare domain, across teams, a person working in one team still sees only that team's applications, and a person on that team sees every tenant's applications.
- **SC-008**: In acceptance tests, a person who already belongs to one team and finishes a member join for a tenant in a second team holds the member role there on the same account, remains working in the first team, and sees none of the second team's information until they switch.
- **SC-009**: In acceptance tests, a person who finishes a member join for one tenant and then a member join for a second tenant in the same team holds one member role on that team, both applications are marked joined, and that person sees both tenants' applications.
- **SC-010**: In acceptance tests, changing a tenant's type after approval leaves the stored join type unchanged, and the next application approved after the change follows the new type. The stored decision names the owner and the time.
- **SC-011**: In acceptance tests, a closed tenant, a closed team, and an unavailable team each show "Applications for this period have ended. Check back later." with no form, and store nothing from that request. Another open tenant of an open team still shows its form. A request for a different address, including `www`, does not receive the period-ended sentence.
- **SC-012**: In acceptance tests, finishing a live join when the person already holds owner or member marks the application joined, spends the link, and leaves the role in place. A repeated founding join marks the application joined, spends the link, and creates no second team.
- **SC-013**: In acceptance tests, an invitation finished on the join page adds the offered role. An intern invitation adds intern. A member invitation adds member. Neither creates a founded team. An unavailable team still allows that invitation to finish. A closed team does not.
- **SC-014**: In acceptance tests, a submission for an email with an approved, not-yet-joined application for that tenant shows "A join message was already sent.", stores nothing, and leaves that application and its join link in place. The sentence names no team and no tenant. After that application is joined or declined, the same email can start a new application for that tenant.
- **SC-015**: In acceptance tests, an intern who finishes a member join for that same team holds the member role, holds no second role there, sees that the member role was added, and the application is marked joined with the link spent. An owner or member who finishes a member join for that team keeps the role they hold.
- **SC-016**: In acceptance tests, a later step 1 or step 2 for an email with a submitted application for that tenant shows "This application has already been submitted and is in the approval process.", stores nothing, and leaves that application's step 2 answers and brief unchanged. Each stored step 2 answer still has the key, the label the visitor was shown, and the value they picked. The X username and GitHub username stay empty. The sentence names no team and no tenant. The owner can still approve or decline it.

## Assumptions

- Spec 001 is accepted as the predecessor for teams, tenants, memberships, invitations, close, unavailable, the one bare domain on a tenant, and sign-in with X. This specification cites those rules and does not replace them. Unavailable is the team pause from spec 001. This feature does not add a pause of one tenant while its team stays open, and it does not add a second public address on a tenant.
- The first domain is drewroberts.com, set on a tenant in a team Drew owns. Its specialties and answer choices are configuration an owner can set for that tenant, not a special case in the product. Other niche sites reuse the same two-step application with their own choices. Each public website redirects `www` to its bare domain before it asks this product.
- The owner sets a list of specialties on the tenant's form in the CRM, together with the step 1 and step 2 choices. The niche site asks for the form from a page for one of those specialties. A listed specialty shows that specialty's choices. A missing or unlisted specialty shows "This form is unavailable." and stores nothing. Campaign details passed by the niche site are stored with the application. This specification completes the niche form only. Every form requires a specialty and an objective, and the form names the rest of the information it requires. The niche form also requires the name, the email, timeline, stage, budget, and the brief. X username and GitHub username are stored only when a later form asks for them.
- The form proof lasts two hours. The join offer lasts seven days, matching an invitation.
- A human pace means no more than 10 submissions in an hour for one tenant from the same network address, counting both steps. Faster traffic receives "This form is unavailable." and nothing is kept.
- The person who completes X on a join link is the person who finishes that offer, including when the message was forwarded and including when they already belong.
- X may not provide an email address, or it may provide a different one. The application or invitation email is the contact email for a new account. An existing account keeps the contact email it already has.
- Anyone on the team can see every tenant's applications. The admin team adds each tenant. The owner role approves every application and sets every tenant's bare domain and form choices. A member and an intern cannot approve or set a domain. A team owner cannot add a tenant. The usual tenant type adds a member to the team. A team owner sets the founding type on the tenants whose applicants receive a new team. A later project type that requires no registration is reserved. A separate team is a separate privacy boundary. The niche sites are where signed-in and signed-out people view the forms.
- The public sentence "Applications for this period have ended. Check back later." is the same for a closed tenant, a closed team, and an unavailable team. It does not tell those states apart. "Check back later" does not reopen a close. Making a team available again reopens only the team's pause.
- Team owners already exist before the first application is approved, including the prepared operator for Drew's own teams. A new team has no tenants. The admin team adds a tenant before a bare domain is set on it.
- A team is the gamification-based project-management group. A person may belong to many and works in one at a time, under spec 001. Applying does not require the visitor to already be signed in. The X account that finishes the join link is the person who gains the membership.
- Scores, ranks, badges, task boards, comment threads, messaging, and gigs are later work on that team. They are not estimated inside this baseline. The owner, member, and intern roles still record the permission to comment. A member can add and update working records when that later work arrives. An intern can comment.
- An application offer and an invitation offer for the same email can both be live. Finishing one does not replace the other.
