# Feature Specification: Single-Database Multi-Tenancy

**Feature Branch**: `001-single-db-tenancy`

**Created**: 2026-12-07

**Amended**: 2026-12-14

**Status**: Draft

**Input**: User description: "Feature Specification: Single-Database Multi-Tenancy"

Spec 003 is the later specification for admin hosts, open enrollment, intern access to the admin, launch applications, the homepage at `/`, team seats, and who may sign in on `w3rd.io`. This document still describes the tenancy that was specified here, and it keeps the words it was drafted with. Where it says the team role owner, spec 003 stores `director` and calls that group the Bored of Directors. Where it says `founded_by_user_id`, spec 003 uses required `chairman_id` on every team, including ordinary teams and the primary team, and adds nullable `cmo_id`. The primary team is W3RD frens (`w3rd-frens`). The prepared farms are Foid Farm at `foid.farm` and Fee Farm at `fee.farm`. This document calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where the two differ, spec 003 applies: an admin host selects that one team, a team's CRM address still does not, an unknown host still selects no team, an intern of the working team does not open `/admin`, `/` stays available after sign-in, and a tenant domain must not equal an admin host. Spec 003 is still Draft. Tasks in this feature stay marked as they are.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create a team and keep its information private (Priority: P1)

A signed-in person creates a team, becomes its owner, and works inside it. Information they add for that team stays with that team. Someone working in any other team cannot see or change it, including when they know or guess how to ask for it.

**Why this priority**: A private boundary between teams is the value of supporting many teams in one product. Sharing, switching, and closing a team are only safe after that boundary holds.

**Independent Test**: Create two teams owned by different people. Add information in the first. From the second, try to view, list, and change that information. The second person never sees it, and the product does not confirm that it exists.

**Acceptance Scenarios**:

1. **Given** a signed-in person who belongs to no team, **When** they create a team with a display name and a short name, **Then** they become its owner, that team is the one they are working in, they can see it among their teams, and the team has no tenants.
2. **Given** an owner working in their team, **When** they add information for that team, **Then** the information is kept with that team and is visible to them while they are working in it.
3. **Given** two teams with different owners, **When** the owner of the second team tries to open, list, or change information that belongs to the first, **Then** access is refused and the response does not confirm whether that information exists.
4. **Given** a person working in a team, **When** they view a list, search, count, or other presentation of team information, **Then** the result includes only the team they are working in.
5. **Given** a person creates a team, **When** they start working in it, **Then** they use the same product as every other team, with no separate copy of the product to open and no separate place set up to keep that team's information.
6. **Given** a person chooses a short name that another team already uses, **When** they try to create the team, **Then** creation is refused and they are asked to choose a different short name. A display name already used by another team is allowed.

---

### User Story 2 - Invite teammates into one team (Priority: P2)

An owner invites people by email. A person who accepts becomes a member and, once working in that team, sees the same team information as the owner. Members cannot manage membership. An owner can remove a member, and that person loses access on their next attempt.

**Why this priority**: A team becomes useful when more than one person can share its information. Membership depends on the private boundary from Story 1 and is the next slice that can be demonstrated on its own.

**Independent Test**: As an owner, invite an email address, accept as that person, confirm they can see the team's information while working in it, then remove them and confirm the next view is refused.

**Acceptance Scenarios**:

1. **Given** an owner working in their team, **When** they invite an email address, **Then** one pending invitation exists for that team and email, the owner can see and revoke it, and the owner is not told whether that email already has an account.
2. **Given** a pending invitation, **When** the invited person receives it, **Then** the invitation names the inviting team's display name and the inviter's name, and it includes nothing about any other team.
3. **Given** a pending invitation for an email that already has an account, **When** that person accepts while the invitation is still valid, **Then** they become a member of that team only. If they were already working in another team, they keep working in that one until they switch. If they were working in none, the joined team becomes the one they are working in.
4. **Given** a pending invitation for an email that has no account, **When** that person signs in with X from the invitation while it is still valid, **Then** the product creates their personal account from that sign-in, they become a member of that team, and it is the one they are working in.
5. **Given** a member who is not an owner, **When** they try to invite someone, review pending invitations, revoke an invitation, remove someone, change roles, rename the team, or close it, **Then** the product refuses each action.
6. **Given** a member who could previously see a team's information, **When** an owner removes them, **Then** their next attempt to view or change that team's information is refused, including information they could open before removal.
7. **Given** a pending invitation, **When** the owner revokes it, it is past its expiration, or the team has been closed, **Then** the invited person cannot accept it.
8. **Given** a pending invitation for an email and team, **When** the owner invites that same email to that same team again, **Then** the original pending invitation remains and a second one is not created.
9. **Given** a person who already holds a role on a team, **When** they try to accept an invitation to that same team, **Then** no second membership is created, they are told they already belong, and the role they hold stays in place.
10. **Given** a member changes their personal name or email, **When** other members of a team they belong to view that membership, **Then** they see the updated personal details while they are working in that team, and the person's other team memberships still refer to the same person.
11. **Given** an owner or a member working in a team, **When** they view its membership, **Then** they see the name and email of people who belong to it, and they do not see any other team those people belong to. An intern does not see that roster. A person who is not working in that team cannot see it.

---

### User Story 3 - Work in more than one team (Priority: P2)

A team is the gamification-based project-management group. A person may belong to more than one team at the same time and chooses which one they are working in. Switching replaces the information they see with that team's information. Belonging to another team does not reveal it until they switch to it.

**Why this priority**: People join several teams with one sign-in. Each team's work stays private until that team is the one they are working in. Creating a team and inviting the first members come first. Belonging to more than one team is part of the same membership rules.

**Independent Test**: Belong to two teams, add different information in each, switch between them, and confirm each view shows only the team now being worked in. Join a second team while already working in the first, and confirm both memberships remain and the working team stays the first until a switch.

**Acceptance Scenarios**:

1. **Given** a person who belongs to two teams, **When** they switch from the first to the second, **Then** they see only the second team's information, and the second team is still the one they are working in the next time they use this product at the same address until they choose again.
2. **Given** a person who belongs to two teams and is working in the first, **When** they try to open information that belongs to the second, **Then** access is refused and the response does not confirm whether that information exists.
3. **Given** a person who belongs to exactly one team, **When** they sign in, **Then** that team is the one they are working in without an extra choice.
4. **Given** a person who belongs to no team, **When** they sign in, **Then** they are shown how to create a team and any invitations waiting for their email, and they cannot store team-owned information until they are working in a team.
5. **Given** a person who already belongs to a team, **When** they accept an invitation to a different team, **Then** they belong to both, and they continue working in the team they were already working in until they switch.
6. **Given** a person who already belongs to a team, **When** they join a different team through an approved application, **Then** they belong to both, and they continue working in the team they were already working in until they switch. The applications specification defines how that application is submitted and approved.

---

### User Story 4 - Leave or close a team without stranding it (Priority: P4)

A member can leave when someone else still owns the team. An owner can appoint another owner. The last owner cannot abandon the team. An owner can close it. Former members keep their personal accounts, and the closed team's information is no longer available to them.

**Why this priority**: Teams need someone who remains accountable, and an owner needs a way to end a team. Private work and shared membership already deliver value before closure exists.

**Independent Test**: Create a team with two owners and one member. The member leaves. Demoting an owner succeeds only while another owner remains. Removing the last owner fails. Closing the team leaves personal sign-in working and blocks access to the team's information.

**Acceptance Scenarios**:

1. **Given** a team with at least one other owner, **When** an owner leaves or is demoted to member, **Then** the team continues for the remaining people. A person who left can no longer view its information.
2. **Given** a team with a single owner, **When** that owner tries to leave, be removed, or be demoted, **Then** the product refuses the action and the team remains available to that owner until they appoint another owner or close the team.
3. **Given** an owner closes a team, **When** a former member next uses the product, **Then** their personal account still works, the closed team no longer appears among their teams, pending invitations can no longer be accepted, and the team's information is unavailable.
4. **Given** a member leaves a team, **When** the remaining members view it, **Then** information that person added stays with the team, and the person who left can no longer see it.
5. **Given** an owner working in a team, **When** they change its display name or short name to a short name no other team uses, **Then** the same team continues with the new names and membership is unchanged. A short name already in use is refused.

---

### User Story 5 - Keep a team's address in the CRM admin (Priority: P2)

The signed-in CRM is on W3RD.io. A team may have one address, and an owner edits it in the CRM admin. That address does not choose the team a person is working in. People who are signed in, and people who are not, view each tenant's public form on that tenant's one bare domain. The signed-in CRM uses the team the person is working in.

**Why this priority**: A tenant's bare domain is how a visitor reaches an application. The team's address is a CRM setting, and privacy still depends on the boundary from Story 1.

**Independent Test**: Set a team's address in admin and open that address. The working team does not change. Open a tenant's bare domain signed out and signed in, and the application form is available. Open an address that is not the CRM, and no team is selected.

**Acceptance Scenarios**:

1. **Given** an owner working in their team, **When** they set or change the team's address in the CRM admin, **Then** the address is stored with that team and the team they are working in stays the same.
2. **Given** a signed-in person who belongs to one or more teams, **When** they use the CRM on W3RD.io, **Then** they work in the team they last chose there, or in their only team. The team's stored address does not make that choice.
3. **Given** an open tenant with its bare domain set, **When** a person who is signed in, or a person who is not, opens that bare domain, **Then** they can view the application form for that tenant.
4. **Given** a person opens an address that is not the CRM, **When** the product answers, **Then** it selects no team, including the primary team, and the response does not confirm that a team exists.
5. **Given** no team exists yet, **When** setup runs, **Then** it creates the primary team and makes the prepared operator its owner. That team is the admin team, and it has no tenants. A person who later creates a team receives an ordinary team with no tenants and never the primary mark.

---

### User Story 6 - Recognize the primary team and limit the operator (Priority: P3)

The product marks one team as the primary team, the team that represents the application. That primary team is the admin team. Setup creates it with no tenants and makes the prepared operator its owner. People choose which team they are working in while they use the CRM on W3RD.io. A configured operator may look after team records from the CRM admin, and that access does not make them an owner or a member of any other team.

**Why this priority**: Several memberships need one place to choose among them, and team records need an operator who cannot read another team's work by holding that access. Stories 1 through 3 already deliver private work, membership, and switching.

**Independent Test**: Run setup, confirm the primary team exists with the operator as its owner, add other teams, and confirm none of them takes the mark. As the operator, administer another team's record from the CRM admin, then try to invite or view that team's membership without belonging to it.

**Acceptance Scenarios**:

1. **Given** one team carries the primary mark, **When** the product recognizes the application team, **Then** it uses that mark. Adding other teams leaves the mark where it is. Setting the product up again, or restoring its information, keeps the same team primary because the mark is part of that team's information.
2. **Given** a person who belongs to two teams, **When** they use the CRM and choose the second, **Then** they see only the second team's information, and that choice is still in effect the next time they use the CRM.
3. **Given** the configured operator is in the CRM admin, **When** they review team records, make a team unavailable, or make it available again, **Then** those actions apply to the team records. While a team is unavailable, its memberships and invitations remain, every tenant's public form stops, and it cannot be worked in. When it is available again, the same people can work in it again. A team an owner closed stays closed.
4. **Given** the operator does not belong to the team they are looking at, **When** they try to invite, remove people, view its membership, or view its other information, **Then** access is refused and the response does not confirm that the information exists.
5. **Given** any person, including the operator, **When** they try to close the primary team, **Then** the product refuses and the primary team remains.
6. **Given** a person who is not the configured operator, **When** they try to open the operator's team-administration actions, **Then** access is refused and the response does not confirm that those actions exist.

---

### User Story 7 - Keep many tenants inside one team (Priority: P2)

A new team has no tenants. An owner of the admin team later approves each tenant onto a team, and may approve more than one tenant onto the same team. Every tenant belongs to that one team. Each tenant has at most one bare domain, and that domain is unique across the product. A person who holds any role on the team can view every tenant while they are working in the team.

**Why this priority**: A team serves more than one tenant, and those tenants are added only when the admin team approves them. Each tenant has its own bare domain. Privacy between teams comes from Story 1. Inside the working team, every role can see every tenant the admin team has added.

**Independent Test**: Create one team and confirm it has no tenants. As that team's owner, try to add a tenant and be refused. As an owner of the admin team, approve two tenants onto that team, each with its own bare domain. As the owner, as a member, and as an intern of that team, see both tenants. Try to store a second domain, a `www` name, or the same domain on the other tenant, and be refused. From a second team, request either tenant and receive a refusal that does not name it.

**Acceptance Scenarios**:

1. **Given** an owner of the admin team working in the CRM admin, **When** they approve a tenant for an existing team with a display name and a short name no other tenant in that team uses, **Then** the tenant belongs to that team and the people on that team can see it among the team's tenants. Approving it does not give the admin a role on that team. Approving a second tenant for the same team adds that second tenant and leaves the first in place. A team owner, a member, and an intern cannot add a tenant.
2. **Given** a team with two tenants, **When** a person who holds owner, member, or intern works in that team, **Then** they can see both tenants' information.
3. **Given** a tenant whose saved type adds a member, **When** an approved applicant finishes joining, **Then** they hold the member role on that tenant's team. They can see that team, every tenant on it, the roster, and their own application, and they can add and update the team's working records.
4. **Given** a tenant whose saved type founds a team, **When** an approved applicant finishes joining, **Then** the product creates one new founded team with no tenants, makes that person its owner, records the source tenant and that person, and adds no role on the source team. The source tenant stays on its team. When the person was working in no team, the new team is the one they are working in. When they were already working in a team, that choice stays until they switch. A second join for the same person and the same source tenant does not create another team.
5. **Given** a team owner, **When** they close one tenant, **Then** that tenant stays stored, leaves ordinary work, and its public form stops accepting submissions. The owner can see the records it kept. The team, its memberships, and its other tenants remain.
6. **Given** a team owner working in their team, **When** they set one bare domain on a tenant, **Then** that domain belongs only to that tenant. Another tenant, in this team or in any other team, cannot use the same domain. A name that starts with `www`, or that includes a scheme or a path, is refused and is not stored. The public website redirects `www` to the bare name before it asks this product. The tenant's display name is the name visitors see. The tenant may also store the choices for the two steps of its public form.

---

### Edge Cases

- A person is removed, or their team is closed, while they are signed in and viewing it. The next action that reads or changes that team's information is refused.
- A person follows a saved link to information after switching teams, after being removed, or after the team is closed. Access is refused, and the response does not confirm that the information exists in another team.
- Two people work in the same team, and one is removed while both are saving. The removed person's save is refused. The remaining member's save stays with the team.
- An owner invites an email, then revokes the invitation before it is accepted. No membership is created, and the recipient cannot join with that invitation.
- An owner invites the same email again after a revoke or after expiration. A new invitation is created with a new seven-day period.
- The last owner tries to close a team that still has members and pending invitations. Memberships and pending invitations end together, and those people can no longer view the team or accept its invitations.
- A person who belongs to no team tries to add team-owned information. The product shows how to create or join a team and does not keep that information under an unnamed team.
- A list, search, count, or empty state could hint that another team holds information. What the person sees reflects only the team they are working in.
- An owner changes their own role in a way that would leave the team with no owner. The change is refused.
- A person belongs to several teams and is removed from the one they are working in. They no longer see that team's information, and they can switch to another team they still belong to. If none remain, they see the same guidance as a person who belongs to no team.
- A person who belongs to two teams is working in the first and opens a stored team address, or an address that is not the CRM. The CRM keeps them in the first. The address does not select the second team.
- A person who already belongs to a team applies to a different team. Until that application is joined, their memberships and the team they are working in stay as they were. After they join, they belong to both and still work in the earlier team until they switch.
- A person working in another team requests a tenant of this team. Access is refused, and the response does not confirm that the tenant exists. A person with any role on this team can see every tenant while working in it.
- An approved applicant already holds owner or member on the destination team. Finishing a member join leaves that role in place.
- A founding join is finished by someone who already owns a team founded from that same tenant. No second team is created.
- The last team owner tries to leave. The team remains. The team owner remains accountable for every tenant.
- A team is closed. Its records stay stored and leave ordinary work. The owner can see the records it kept. Every tenant leaves ordinary work with the team. Personal accounts remain. Making the team available again does not reopen it.
- A person opens an address that is not the CRM. The product selects no team and does not confirm that a team exists there.
- An owner tries to give a tenant a second domain, a `www` name, a scheme, or a path. The product refuses. The tenant keeps the one bare domain it already has, or none if none was set.
- A person creates a team, or a founding join creates a team. That team has no tenants until an owner of the admin team approves one. The team owner can invite people and work in the team while it has no tenants.
- A team owner, a member, or an intern tries to add a tenant. The product refuses. A tenant appears only after the admin team approves it. The admin team can approve more than one tenant for the same team.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The product MUST let a signed-in person create a team by providing a display name and a short name, and MUST make that person an owner of the new team. The new team MUST have no tenants.
- **FR-002**: All teams MUST be used from the same product and MUST keep their information in the same shared place. Creating a team MUST NOT set up a separate copy of the product or a separate place to keep that team's information.
- **FR-003**: A person MUST be able to view team-owned information only while that team is the one they are currently working in. A person who holds any role on that team MUST be able to view every tenant that belongs to it. What they can change follows their role. An intern can view and comment. A member can also see the roster and add and update working records. An owner can also administer the team.
- **FR-004**: When a person requests team-owned information for any team other than the one they are working in, the product MUST refuse access and MUST NOT reveal whether that information exists.
- **FR-005**: Lists, searches, counts, and any copy of team-owned information the product shows or sends MUST include only the team the person is working in, including every tenant of that team. An invitation MUST name only the team that issued it.
- **FR-006**: Information added while a person is working in a team MUST be kept with that team, including after that person leaves or is removed.
- **FR-007**: A person's sign-in identity MUST stay personal and singular. The product MUST NOT keep a separate copy of that person inside each team. A change to the person's name or email MUST be the same change wherever their memberships are shown. The person signs in with X. A password may be stored for that account and MUST NOT be a way to sign in. The product MUST NOT offer a public registration form.
- **FR-008**: A team MUST be able to have one or more owners and any number of members and interns. A person holds one role on a team. The permissions of that role are the same on every team. An owner MUST be able to promote an intern to member, appoint a member as an owner, or demote an owner to member, only when at least one owner would remain.
- **FR-009**: A team owner MUST be able to invite a person by email to the team, review pending invitations for the team they are working in, revoke a pending invitation, and edit the team's address in the CRM admin. The invitation offers member or intern. The act of inviting MUST NOT tell the inviter whether that email already has an account. Accepting an invitation when the person already holds a role on that team MUST leave that role in place. A member and an intern MUST NOT be able to invite, review pending invitations, revoke, remove people, change roles, rename the team, edit its address, add or close a tenant, change a tenant's type, set a tenant's bare domain or its form choices, or close the team. A team owner MUST NOT add a tenant.
- **FR-010**: A person with an existing account MUST be able to accept a still-valid invitation and receive the role it offers. A person without an account MUST be able to sign in with X from that invitation, which creates their personal account and grants that role. The invitation adds that team role. If the person was already working in a team, that choice MUST stay unchanged. If they were working in none, the joined team MUST become the one they are working in.
- **FR-011**: An invitation MUST be acceptable only for the team that issued it, MUST expire seven days after it is issued, and MUST NOT be acceptable after it is revoked, after it expires, or after the team is closed.
- **FR-012**: The product MUST allow at most one pending invitation for the same email and team. Inviting that email again while the invitation is pending MUST leave the original invitation in place. Inviting again after a revoke or expiration MUST create a new invitation with a new seven-day period. Accepting MUST NOT create a second membership for someone who already holds a role on that team, and it MUST leave the role they hold in place.
- **FR-013**: An owner MUST be able to remove a member or an intern. Removal MUST end that person's access to the team's information, including its tenants, on their next attempt to view or change it.
- **FR-014**: A person who belongs to more than one team MUST be able to choose which one they are working in. After the choice, only that team's information is visible. The choice MUST still be in effect the next time they use this product at the same address until they choose again. Switching MUST replace every part of the screen that shows the previous team.
- **FR-015**: A person who belongs to exactly one team MUST be placed in that team when they sign in. A person who belongs to none MUST be shown how to create a team and any invitations addressed to their email, and MUST NOT be able to view or change team-owned information until they are working in a team. A tenant's public form MAY add a new record to that tenant, and it MUST NOT be able to view or change records already kept for that tenant.
- **FR-016**: A member or an intern MUST be able to leave a team when at least one owner will remain. Leaving MUST end their access and MUST leave information they added with the team.
- **FR-017**: The product MUST refuse to let the last owner leave, be removed, or be demoted. The last owner MUST still be able to appoint another owner or close the team.
- **FR-018**: An owner MUST be able to close the team they are working in. Closing MUST keep the team, its tenants, its memberships, its invitations, and the records its tenants' public forms submitted. Those records leave ordinary work and MUST NOT be erased. Pending invitations can no longer be accepted. Every tenant's public form stops. The team leaves the teams a former member can work in. The owner MUST still be able to see that the team existed and see the records it kept. Making the team available again MUST NOT reopen a closed team. Former members' personal accounts MUST continue to work. Ending a membership, ending an invitation, and closing a team or a tenant are stored as soft deletes. There is no separate delete action. A team owner MUST be able to close one tenant. Closing that tenant MUST keep it stored, MUST take that tenant out of ordinary work, MUST stop that tenant's public form, MUST leave the owner able to see the records it kept, and MUST leave the team, its memberships, and its other tenants in place. The primary team MUST NOT be closed.
- **FR-019**: Display names MAY be shared by more than one team. Short names MUST be unique across the product. When a chosen short name is already in use, the product MUST refuse the change or creation and ask for a different short name.
- **FR-020**: While working in a team, an owner or a member MUST be able to see the display name, short name, and the name and email of that team's members. An intern MUST be able to see the team and every tenant, and MUST NOT see that roster. Nobody sees which other teams those people belong to. Someone who is not working in the team MUST NOT see its membership details.
- **FR-021**: An owner MUST be able to change the display name and short name of the team they are working in. A rename MUST keep the same team and the same memberships.
- **FR-022**: A team MAY have one address, stored and edited in the CRM admin on W3RD.io, and that address MUST be unique across the product. The address MUST NOT choose the team a person is working in. The signed-in CRM uses the remembered working team. People who are signed in, and people who are not, view a tenant's application form on that tenant's one bare domain. A team MAY have many tenants. Each tenant has at most one bare domain. The team's address and a tenant's bare domain are different fields. How the public form uses that domain is defined by the applications specification.
- **FR-023**: Setup MUST create the primary team before a person can create a team. After the primary team exists, an address that is not the CRM MUST select no team, including the primary team. The response MUST NOT confirm whether a team exists, and the person MUST NOT be able to view or store team information on that visit. A public submission follows the tenant whose bare domain was asked and is not assigned a team by the CRM address. The primary team is not a default destination for those submissions.
- **FR-024**: A closed team MUST leave the teams a person can work in, and its owner MUST still be able to see the records it kept. An unavailable team MUST remain visible as paused, MUST keep its memberships and invitations, and MUST NOT be worked in until the operator makes it available again. Neither state is chosen by opening an address.
- **FR-025**: Setup MUST mark one team as the primary team and MUST make the prepared operator its owner. That primary team is the admin team. Setup creates it with no tenants. That ownership is only on the application team. That mark is how the product recognizes the application team, including after later teams exist and after the information is set up again or restored. A team a person creates is an ordinary team and MUST NOT receive the primary mark. While a person uses the CRM, they choose which team they are working in from the teams they belong to. Closing the primary team MUST be refused.
- **FR-026**: A configured operator MAY review team records, make a team unavailable, and make it available again, only from the CRM admin. While a team is unavailable, its memberships and invitations MUST remain, every tenant's public form MUST stop, and it MUST NOT be worked in. People who still belong MUST be able to work in it again once it is available. A closed team MUST stay closed. The operator MUST NOT gain owner or member abilities in a team unless they already belong to it. Anyone else MUST be refused the operator's actions, and the refusal MUST NOT confirm that those actions exist.
- **FR-027**: A person MUST be able to belong to more than one team at the same time. A team is the gamification-based project-management group, and there is no second group beside it. Joining another team, by a still-valid invitation or by an approved application, MUST add membership in that team and MUST leave every membership they already hold in place. When they were already working in a team, that choice MUST stay unchanged. Scores, ranks, badges, task boards, and gigs for that team are outside this feature. Comment threads are later work. The intern permission that allows commenting is part of this feature.
- **FR-028**: A team MUST be able to have many tenants. A tenant belongs to exactly one team. A new team has none: the admin team at setup, a team a person creates, and a founded team each start with no tenants. A tenant is added only when an owner of the admin team approves that addition from the CRM admin. The admin team is the primary team. That owner chooses the team and provides a display name and a short name that is unique among that team's tenants. Display names MAY be shared. A duplicate short name inside the team MUST be refused. The same team MAY receive more than one tenant, each by its own approval. Approving a tenant MUST NOT give that admin a role on the team and MUST NOT open that team's membership or its working records. A team owner, a member, and an intern MUST NOT add a tenant. After a tenant exists, the owner of its team MAY edit it while working in that team. A tenant has at most one bare domain. That domain is the hostname only, such as drewroberts.com, with no scheme and no path, and it MUST be unique across the product when it is set. A tenant MAY have no domain until the owner sets one. A name that starts with www, or that includes a scheme or a path, MUST be refused and MUST NOT be stored. The public website redirects www to the bare domain before it asks this product. The tenant's display name is the name visitors see. The owner MAY store the choices for the two steps of that tenant's public form on the tenant. The applications specification defines how those choices and that domain are used. A member and an intern MUST NOT set the domain or the choices.
- **FR-029**: Membership is one role on the team. The roles are owner, member, and intern, and each role has the same permissions on every team. A person holds at most one role on a given team. Any of those roles can view the team, every tenant, and every application while working in the team, and can comment. An intern cannot see the roster and cannot add or update working records. A member can see the roster and can add and update working records kept for the team and its tenants. An owner can also approve applications, invite, change roles, remove people, edit and close tenants the admin team has added, change a tenant's type, set a tenant's one bare domain and its form choices, rename the team, edit its address, and close the team. An owner of the team that would receive the tenant cannot add it. Adding a tenant belongs to an owner of the admin team. A member and an intern cannot do those owner actions. Assigning intern, or accepting an invitation, MUST leave an existing owner or member role on that team in place.
- **FR-030**: A person enters a team when they hold a role on it. While they are working in that team, they see every tenant that belongs to it.
- **FR-031**: The same account holds every team role. The product MUST NOT keep a separate membership list for tenants. Changing a person's name or email changes it on every membership.
- **FR-032**: Access to a tenant follows the team role. Removing that role MUST end access to every tenant of that team on the next attempt. There is no membership that covers one tenant and hides the others.
- **FR-033**: Every team MUST record whether it is an ordinary team or a founded team. Setup creates the primary team as an ordinary team with no tenants. A team a person creates is an ordinary team, is not the primary team, and has no tenants. A team created from a founding application is a founded team with no tenants. A team owner MUST NOT change a founded team into an ordinary team or the reverse. The admin team MAY later approve tenants onto an ordinary team or a founded team.
- **FR-034**: Every tenant MUST store a tenant type, chosen by the team owner and changeable for later applications. The usual type adds a member: an approved join adds the member role on that tenant's team. The founding type creates one founded team with no tenants, makes the applicant its owner, records the source tenant and that person, leaves the source tenant on its team, and adds no role on the source team. When the person was working in no team, the joined or founded team MUST become the one they are working in. When they were already working in a team, that choice MUST stay until they switch. A person who already owns a founded team from that same tenant MUST be told so, and no second team is created. The type in force at approval MUST be kept with that application so a later change to the tenant does not change an outstanding join. A later tenant type may approve the application as a project and require no registration. That type is reserved for its own specification and MUST NOT add a membership in this feature.

### Key Entities

- **User**: A personal sign-in identity with a name, an email, and an X account. One person can belong to many teams. The person is not owned by any team. A password may be stored and is not a way to sign in. An email address kept on team-owned information is not, by itself, this identity.
- **Team**: The privacy boundary and the gamification-based project-management group inside the shared product. A person may belong to many teams and works in one at a time. It has a display name, a unique short name, a team type of ordinary or founded, at most one address edited in the CRM admin, one or more owners while it is open, and any number of tenants. A new team has no tenants. Tenants are added later, and only when an owner of the admin team approves each one. A team may receive more than one. A founded team starts with no tenants and records the source tenant and the person it was founded from. One team carries the primary mark, represents the application, and is the admin team. Setup creates that team with no tenants and makes the prepared operator its owner. A team is open, unavailable, or closed. Information kept for the team belongs to it.
- **Tenant**: Belongs to exactly one team, and is added when an owner of the admin team approves it. It has a display name, a short name unique within that team, a tenant type of member or founding, and at most one bare domain that is unique across the product. The bare domain is the hostname only. It has no scheme and no path. A www name is not stored. The public website redirects www to the bare domain. The display name is the name visitors see. The tenant may store the choices for the two steps of its public form. It belongs to exactly one team. It is open or closed. Closing it stops that tenant's public form and keeps the tenant stored. Information kept for the tenant belongs to that tenant and to its team. The tenant type selects what an approved application does. Any role on the team can view every tenant of that team. A later project type is reserved and adds no membership here.
- **Membership**: The link between one person and one team role. Team roles are owner, member, and intern. The permissions belong to the role and are the same on every team. A person has at most one role on a given team. An ended membership stays stored. The configured operator is not a membership except as owner of the primary team.
- **Invitation**: A pending offer for one email address to join one team as member or intern. It records who sent it, when it expires, and whether it is still open. It is team-owned information.
- **Team-owned information**: Any information the product keeps for a team, including the information kept for its tenants. Memberships and invitations are the team-owned information introduced by this feature. Later product information that is kept for a team follows the same boundary. A user's sign-in identity is not team-owned information.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A signed-in person can create a team and be working inside it in under 2 minutes. The new team has no tenants.
- **SC-002**: An owner can send an invitation, and the invited person can accept and see that team's information, in under 3 minutes from the time the invitation is received.
- **SC-003**: In acceptance tests, 100% of attempts to view or change another team's information are refused, and none of those refusals reveal whether the information exists.
- **SC-004**: After a person switches the team they are working in, the information they see matches the newly chosen team within 2 seconds, with no information from the previous team still visible.
- **SC-005**: After a member is removed or leaves, 100% of their later attempts to view or change that team's information are refused.
- **SC-006**: After a team is closed, 100% of its former members can still sign in to their personal accounts, 0% can work in that team or accept its invitations, and the owner can still see the records it kept.
- **SC-007**: With 1,000 teams in use, a person working in one team still sees only that team's information during ordinary viewing, searching, and membership tasks.
- **SC-008**: 100% of information added while a person is working in a team remains available to the remaining members after that person leaves.
- **SC-009**: In acceptance tests, 100% of visits to an address that is not the CRM select no team, leave the primary team unselected, and do not confirm that a team exists. Setting a team's address in admin changes no one's working team.
- **SC-010**: The configured operator can administer team records from the CRM admin, and 100% of that operator's attempts to use owner or member abilities in a team they do not belong to are refused.
- **SC-011**: In acceptance tests, a person who belongs to one team and then joins a second team holds both memberships on the same account, remains working in the first team until they switch, and sees none of the second team's information while working in the first.
- **SC-012**: In acceptance tests, a newly created team has no tenants, and that team's owner cannot add one. An owner of the admin team then approves two tenants onto that one team. An owner, a member, and an intern of that team each see both tenants' information. The owner and the member see the roster. The intern does not. A person working in another team sees neither, and every such refusal omits the tenant's name. The admin who approved the tenants has no role on that team.
- **SC-013**: In acceptance tests, finishing the usual member join adds exactly one member role on that team, and that person can see the team's tenants and its roster. Finishing a founding join creates exactly one founded team with no tenants, owned by that person, and adds no role on the source team. A repeat of that founding join creates no second team.

## Assumptions

- Unavailable and close are the two endings. An unavailable team is a pause: memberships stay, and the operator can make it available again. A closed team leaves ordinary work, stays stored, and is not reopened by making it available. Ending a membership, ending an invitation, and closing a team or a tenant are stored as soft deletes. The record is not erased. There is no separate delete action.
- A team is the privacy boundary people see. "Single-database multi-tenancy" means every team uses one product and one shared place where information is kept. In this specification a tenant belongs to exactly one team. A screen may label a tenant as a brand. Brand is a label, not a second record. A separate place to keep each team's information is a different operating model and is outside this feature.
- People sign in with X. The product does not offer public registration or password sign-in. Existing accounts are not placed in a team automatically. A person creates a team, accepts an invitation, or completes an approved application before they can view or change that team's information. An approved application or invitation to a further team adds a membership and leaves the memberships they already hold.
- An email address on team-owned information does not create an account and does not make that information follow the person into another team.
- The team a person is working in is an explicit choice, remembered for the address of this product they are using. A person with one team is placed there when they sign in. A person with several teams continues in the one they chose last at that address.
- Team roles are owner, member, and intern. A person holds one role on a team. The permissions belong to the role and are the same on every team. Any role can view every tenant of the team they are working in and can comment. A member can also see the roster and add and update working records. An owner administers the team and approves applications. Intern is the lighter role an owner can invite or assign. The usual approved application adds a member. A team owner marks the fewer tenants whose approval founds a new team. A later tenant type may approve a project with no registration, and that type has its own specification. Comment threads, scores, ranks, badges, task boards, and gigs are later work. The comment permission is recorded now. A later specification may add an ability to a role. It does not add another membership list, it does not grant permissions to one person, and it does not add a role that hides some tenants of the working team. Suspended memberships are outside this feature.
- Setup creates the primary team and makes the prepared operator its owner. That primary team is the admin team. A new team, including the admin team, has no tenants. An owner of the admin team later approves each tenant onto a team and may approve more than one tenant for the same team. A configured operator may administer team records from the CRM admin. That access does not open a team's information when the operator does not belong to it, and approving a tenant does not make the admin a member of that team. The operator account is prepared ahead of public registration.
- Owners manage membership for the team they are working in. Invitation links are delivered to the invited email address, expire seven days after they are issued, and are completed by signing in with X. The invitation names the inviting team and the inviter, and offers member or intern.
- The signed-in CRM is on W3RD.io. A team may have one address edited in the CRM admin, and that address does not choose the working team. An address that is not the CRM selects no team. Each tenant has at most one bare domain. A team may have many tenants and therefore many domains, one per tenant. The public website redirects www to the bare name. This product does not store a www address. People who are signed in, and people who are not, can view a tenant's public form. A separate sign-in page on each public website is outside this feature.
- The primary team is the team that carries the primary mark. It is not the default place a public form writes.
- A later group or conversation is team-owned unless its own specification says its members may come from more than one team.
- Work started for a team continues for that team. Work with no team selected keeps nothing.
- A team is the gamification-based project-management group. A team has many tenants. Scores, ranks, badges, task boards, messaging, and gigs are later work on that team and are outside this feature. Billing, plans, usage limits, and moving information between teams or between tenants are outside this feature.
- This feature does not add further product areas. It introduces teams, tenants, memberships, and invitations, and it defines the privacy rule that later team-owned information must follow.
