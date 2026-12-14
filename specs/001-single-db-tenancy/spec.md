# Feature Specification: Single-Database Multi-Tenancy

**Feature Branch**: `001-single-db-tenancy`

**Created**: 2026-12-07

**Amended**: 2026-12-14

**Status**: Draft

**Input**: User description: "Feature Specification: Single-Database Multi-Tenancy"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create a team and keep its information private (Priority: P1)

A signed-in person creates a team, becomes its owner, and works inside it. Information they add for that team stays with that team. Someone working in any other team cannot see or change it, including when they know or guess how to ask for it.

**Why this priority**: A private boundary between customers is the value of supporting many teams in one product. Sharing, switching, and closing a team are only safe after that boundary holds.

**Independent Test**: Create two teams owned by different people. Add information in the first. From the second, try to view, list, and change that information. The second person never sees it, and the product does not confirm that it exists.

**Acceptance Scenarios**:

1. **Given** a signed-in person who belongs to no team, **When** they create a team with a display name and a short name, **Then** they become its owner, that team is the one they are working in, and they can see it among their teams.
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
9. **Given** a person who is already a member of a team, **When** they try to accept an invitation to that same team, **Then** no second membership is created and they are told they already belong.
10. **Given** a member changes their personal name or email, **When** other members of a team they belong to view that membership, **Then** they see the updated personal details while they are working in that team, and the person's other team memberships still refer to the same person.
11. **Given** an owner working in a team, **When** they view its membership, **Then** they see the name and email of people who belong to it, and they do not see any other team those people belong to. A person who is not working in that team cannot see that membership list.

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

**Why this priority**: Teams need someone who remains accountable, and customers need a way to end one. Private work and shared membership already deliver value before closure exists.

**Independent Test**: Create a team with two owners and one member. The member leaves. Demoting an owner succeeds only while another owner remains. Removing the last owner fails. Closing the team leaves personal sign-in working and blocks access to the team's information.

**Acceptance Scenarios**:

1. **Given** a team with at least one other owner, **When** an owner leaves or is demoted to member, **Then** the team continues for the remaining people. A person who left can no longer view its information.
2. **Given** a team with a single owner, **When** that owner tries to leave, be removed, or be demoted, **Then** the product refuses the action and the team remains available to that owner until they appoint another owner or close the team.
3. **Given** an owner closes a team, **When** a former member next uses the product, **Then** their personal account still works, the closed team no longer appears among their teams, pending invitations can no longer be accepted, and the team's information is unavailable.
4. **Given** a member leaves a team, **When** the remaining members view it, **Then** information that person added stays with the team, and the person who left can no longer see it.
5. **Given** an owner working in a team, **When** they change its display name or short name to a short name no other team uses, **Then** the same team continues with the new names and membership is unchanged. A short name already in use is refused.

---

### User Story 5 - Open the product at a team's web address (Priority: P2)

A team may have one web address. Opening the product there selects that team while it is open. An address that matches no open team selects no team. A closed or otherwise unavailable team's address does the same, and that team no longer appears among the teams a person can choose.

**Why this priority**: A published address is how a customer opens their own team. It is safe only because Story 1 already refuses cross-team access.

**Independent Test**: Give one open team a web address and open it as a member. Then open an unknown address and the address of an unavailable team. Neither visit selects the primary team or confirms that a customer exists.

**Acceptance Scenarios**:

1. **Given** an open team with a web address, **When** a member opens the product at that address, **Then** that team is the one in use for the visit, and they see only its information.
2. **Given** an open team with a web address, **When** a person who does not belong to it opens that address, **Then** they do not see its information, and the product does not confirm that the information exists.
3. **Given** at least one team exists, **When** a person opens an address that matches no open team, **Then** the product selects no team, including the primary team, and the response does not confirm that a customer team exists.
4. **Given** a team that is closed or otherwise unavailable and that had a web address, **When** someone opens that address, **Then** the product selects no team, the response does not confirm that a customer exists, and that team does not appear among the teams a person can choose.
5. **Given** no team exists yet, **When** someone opens the product to create the first team, **Then** there is no team boundary to apply. After a team exists, an address that matches no open team follows scenario 3.

---

### User Story 6 - Recognize the primary team and limit the operator (Priority: P3)

The product marks one team as the primary team, the team that represents the application. People choose which team they are working in while they use that team's address. A configured operator may look after team records only from that address, and that access does not make them an owner or a member of a customer team.

**Why this priority**: Several memberships need one place to choose among them, and team records need an operator who cannot read customer work by holding that access. Stories 1 through 3 already deliver private work, membership, and switching.

**Independent Test**: Mark the primary team, add customer teams, and confirm the product still recognizes the marked one. As the operator, administer a customer team record from the primary address, then try to invite or view that customer's membership without belonging to it.

**Acceptance Scenarios**:

1. **Given** one team carries the primary mark, **When** the product recognizes the application team, **Then** it uses that mark. Adding other teams leaves the mark where it is. Setting the product up again, or restoring its information, keeps the same team primary because the mark is part of that team's information.
2. **Given** a person who belongs to two customer teams, **When** they use the primary team's address and choose the second, **Then** they see only the second team's information, and that choice is still in effect the next time they use the product.
3. **Given** the configured operator is using the primary team's address, **When** they review team records, make a customer team unavailable, make it available again, or soft-delete a customer team, **Then** those actions apply to the team records. A soft-deleted team stays stored and is no longer available. People who still belong to a team the operator made unavailable can work in it again once it is available. Memberships and invitations that ended because an owner closed the team stay ended after it is made available again.
4. **Given** the operator does not belong to a customer team, **When** they try to invite, remove people, view its membership, or view its other information, **Then** access is refused and the response does not confirm that the information exists.
5. **Given** any person, including the operator, **When** they try to close or soft-delete the primary team, **Then** the product refuses and the primary team remains.
6. **Given** a person who is not the configured operator, **When** they try to open the operator's team-administration actions, **Then** access is refused and the response does not confirm that those actions exist.

---

### User Story 7 - Keep many tenants inside one team (Priority: P2)

A team owner adds more than one tenant to the team. Every tenant belongs to that one team. A person who holds any role on the team can view every tenant while they are working in the team.

**Why this priority**: A team serves more than one customer. Each customer is a tenant of that team. Privacy between teams comes from Story 1. Inside the working team, every role can see every tenant.

**Independent Test**: Create one team with two tenants and different information in each. As the owner, as a member, and as an intern, see both tenants. From a second team, request either tenant and receive a refusal that does not name it.

**Acceptance Scenarios**:

1. **Given** a team owner working in their team, **When** they create a tenant with a display name and a short name no other tenant in that team uses, **Then** the tenant belongs to that team and the owner can see it among the team's tenants.
2. **Given** a team with two tenants, **When** a person who holds owner, member, or intern works in that team, **Then** they can see both tenants' information.
3. **Given** a tenant whose saved type adds an intern, **When** an approved applicant finishes joining, **Then** they hold the intern role on that tenant's team. They can see that team, every tenant on it, and their own application.
4. **Given** a tenant whose saved type founds a team, **When** an approved applicant finishes joining, **Then** the product creates one new team, makes that person its owner, and adds no role on the source team. A second join for the same person and the same tenant does not create another team.
5. **Given** a team owner, **When** they close one tenant, **Then** that tenant's information is unavailable and its public sites stop accepting submissions. The team, its memberships, and its other tenants remain.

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
- A person who belongs to two teams is working in the first and opens an address that names the second. The product keeps them in the first. Access to the second is refused, and the response does not confirm that the second team's information exists.
- A person who already belongs to a team applies to a different team. Until that application is joined, their memberships and the team they are working in stay as they were. After they join, they belong to both and still work in the earlier team until they switch.
- A person working in another team requests a tenant of this team. Access is refused, and the response does not confirm that the tenant exists. A person with any role on this team can see every tenant while working in it.
- An approved applicant already holds owner or member on the destination team. Finishing an intern join leaves that higher role in place.
- A founding join is finished by someone who already owns a team founded from that same tenant. No second team is created.
- The last team owner tries to leave. The team remains. The team owner remains accountable for every tenant.
- A team is closed. Every tenant's information becomes unavailable with the team. Personal accounts remain.
- A person opens the address of a team that is closed or otherwise unavailable. The product selects no team and does not confirm that a customer exists there.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The product MUST let a signed-in person create a team by providing a display name and a short name, and MUST make that person an owner of the new team.
- **FR-002**: All teams MUST be used from the same product and MUST keep their information in the same shared place. Creating a team MUST NOT set up a separate copy of the product or a separate place to keep that team's information.
- **FR-003**: A person MUST be able to view and change team-owned information only while that team is the one they are currently working in. A person who holds any role on that team MUST be able to view every tenant that belongs to it.
- **FR-004**: When a person requests team-owned information for any team other than the one they are working in, the product MUST refuse access and MUST NOT reveal whether that information exists.
- **FR-005**: Lists, searches, counts, and any copy of team-owned information the product shows or sends MUST include only the team the person is working in, including every tenant of that team. An invitation MUST name only the team that issued it.
- **FR-006**: Information added while a person is working in a team MUST be kept with that team, including after that person leaves or is removed.
- **FR-007**: A person's sign-in identity MUST stay personal and singular. The product MUST NOT keep a separate copy of that person inside each team. A change to the person's name or email MUST be the same change wherever their memberships are shown. The person signs in with X. A password may be stored for that account and MUST NOT be a way to sign in. The product MUST NOT offer a public registration form.
- **FR-008**: A team MUST be able to have one or more owners and any number of members and interns. An owner MUST be able to appoint a member as an owner, or demote an owner to a member, only when at least one owner would remain.
- **FR-009**: A team owner MUST be able to invite a person by email to the team, review pending invitations for the team they are working in, and revoke a pending invitation. The invitation offers member or intern. The act of inviting MUST NOT tell the inviter whether that email already has an account. A member who is not an owner, and an intern, MUST NOT be able to invite, review pending invitations, revoke, remove people, change roles, rename the team, create a tenant, or close the team.
- **FR-010**: A person with an existing account MUST be able to accept a still-valid invitation and receive the role it offers. A person without an account MUST be able to sign in with X from that invitation, which creates their personal account and grants that role. The invitation adds that team role. If the person was already working in a team, that choice MUST stay unchanged. If they were working in none, the joined team MUST become the one they are working in.
- **FR-011**: An invitation MUST be acceptable only for the team that issued it, MUST expire seven days after it is issued, and MUST NOT be acceptable after it is revoked, after it expires, or after the team is closed.
- **FR-012**: The product MUST allow at most one pending invitation for the same email and team. Inviting that email again while the invitation is pending MUST leave the original invitation in place. Inviting again after a revoke or expiration MUST create a new invitation with a new seven-day period. Accepting MUST NOT create a second membership for someone who is already a member.
- **FR-013**: An owner MUST be able to remove a member or an intern. Removal MUST end that person's access to the team's information, including its tenants, on their next attempt to view or change it.
- **FR-014**: A person who belongs to more than one team MUST be able to choose which one they are working in. After the choice, only that team's information is visible. The choice MUST still be in effect the next time they use this product at the same address until they choose again. Switching MUST replace every part of the screen that shows the previous team.
- **FR-015**: A person who belongs to exactly one team MUST be placed in that team when they sign in. A person who belongs to none MUST be shown how to create a team and any invitations addressed to their email, and MUST NOT be able to view or change team-owned information until they are working in a team. A registered public site MAY add a new record to the tenant it belongs to, and it MUST NOT be able to view or change records already kept for that tenant.
- **FR-016**: A member or an intern MUST be able to leave a team when at least one owner will remain. Leaving MUST end their access and MUST leave information they added with the team.
- **FR-017**: The product MUST refuse to let the last owner leave, be removed, or be demoted. The last owner MUST still be able to appoint another owner or close the team.
- **FR-018**: An owner MUST be able to close the team they are working in. Closing MUST end its memberships and its pending invitations, MUST remove it from former members' teams, MUST make its information and its tenants' information unavailable, and MUST stop new submissions from its public sites. Former members' personal accounts MUST continue to work. Soft-deleting a team MUST keep every stored record for it, including its tenants and the records its public sites submitted, MUST make that information unavailable, and MUST NOT erase those records. Personal accounts stay in place. A team owner MUST be able to close one tenant. Closing that tenant MUST make its information unavailable, MUST stop its public sites, and MUST leave the team, its memberships, and its other tenants in place.
- **FR-019**: Display names MAY be shared by more than one team. Short names MUST be unique across the product. When a chosen short name is already in use, the product MUST refuse the change or creation and ask for a different short name.
- **FR-020**: While working in a team, a person who belongs to it MUST be able to see the display name, short name, and the name and email of that team's members. They see every tenant of that team. Nobody sees which other teams those people belong to. Someone who is not working in the team MUST NOT see its membership details.
- **FR-021**: An owner MUST be able to change the display name and short name of the team they are working in. A rename MUST keep the same team and the same memberships.
- **FR-022**: A team MAY have one web address that opens this product, and that address MUST be unique across the product. Opening the product at an open team's web address MUST select that team for the visit. Viewing and changing its information still requires membership and that it is the team the person is working in. A public site that submits into a tenant is not that web address. A site attaches to one tenant of the team. A team MAY have many tenants, and a tenant MAY have many sites. How a site attaches to a tenant is defined by the applications specification.
- **FR-023**: Before any team exists, the product has no team boundary to apply. After at least one team exists, an address that opens this product and matches no open team MUST select no team, including the primary team. The response MUST NOT confirm whether a customer team exists, and the person MUST NOT be able to view or store customer information on that visit. A public submission is not assigned a team by the address of this product. The primary team is not a default destination for those submissions.
- **FR-024**: When a team is closed or otherwise unavailable, its web address MUST follow FR-023, and the team MUST disappear from the teams a person can choose.
- **FR-025**: The product MUST mark one team as the primary team. That mark is how the product recognizes the application team, including after later teams exist and after the information is set up again or restored. While a person uses the primary team's address, they choose which team they are working in from the teams they belong to. Closing or soft-deleting the primary team MUST be refused.
- **FR-026**: A configured operator MAY review team records, make a customer team unavailable, make it available again, and soft-delete a customer team, only while using the primary team's address. A soft delete keeps the stored records and makes them unavailable. People who still belong to a team the operator made unavailable MUST be able to work in it again once it is available. Memberships and invitations ended by an owner's close MUST stay ended if that team is later made available again. The operator MUST NOT gain owner or member abilities in a customer team unless they already belong to it. Anyone else MUST be refused the operator's actions, and the refusal MUST NOT confirm that those actions exist.
- **FR-027**: A person MUST be able to belong to more than one team at the same time. A team is the gamification-based project-management group, and there is no second group beside it. Joining another team, by a still-valid invitation or by an approved application, MUST add membership in that team and MUST leave every membership they already hold in place. When they were already working in a team, that choice MUST stay unchanged. Scores, ranks, badges, task boards, and gigs for that team are outside this feature. Comment threads are later work. The intern permission that allows commenting is part of this feature.
- **FR-028**: A team MUST be able to have many tenants. A tenant belongs to exactly one team. A team owner MUST be able to create a tenant by providing a display name and a short name that is unique among that team's tenants. Display names MAY be shared. A duplicate short name inside the team MUST be refused.
- **FR-029**: Membership is on the team. Team roles are owner, member, and intern. A person holds at most one role on a given team. Any of those roles can view every tenant on the team they are working in. An intern can see the team, see every tenant, see their own application, and comment. An intern cannot invite, approve, or manage the team. A member can see every tenant and MUST NOT manage tenants, team membership, or close the team. Assigning intern MUST leave an existing owner or member role on that team in place.
- **FR-030**: A person enters a team when they hold a role on it. While they are working in that team, they see every tenant that belongs to it.
- **FR-031**: The same account holds every team role. The product MUST NOT keep a separate membership list for tenants. Changing a person's name or email changes it on every membership.
- **FR-032**: Access to a tenant follows the team role. Removing that role MUST end access to every tenant of that team on the next attempt. There is no membership that covers one tenant and hides the others.
- **FR-033**: Every team MUST record whether it is an ordinary team or a founded team. A team a person creates is an ordinary team. A team created from a founding application is a founded team. The primary team is an ordinary team. A team owner MUST NOT change a founded team into an ordinary team or the reverse.
- **FR-034**: Every tenant MUST store a tenant type, chosen by the team owner and changeable for later applications. The usual type is intern: an approved join adds the intern role on that tenant's team. The other type is founding: an approved join creates one founded team, makes the applicant its owner, and adds no role on the source team. A person who already owns a founded team from that same tenant MUST be told so, and no second team is created. The type in force at approval MUST be kept with that application so a later change to the tenant does not change an outstanding join.

### Key Entities

- **User**: A personal sign-in identity with a name, an email, and an X account. One person can belong to many teams. The person is not owned by any team. A password may be stored and is not a way to sign in. An email address kept on team-owned information is not, by itself, this identity.
- **Team**: The privacy boundary and the gamification-based project-management group inside the shared product. A person may belong to many teams and works in one at a time. It has a display name, a unique short name, a team type of ordinary or founded, at most one web address, one or more owners while it is open, and any number of tenants. One team carries the primary mark and represents the application. A team is open, or it is unavailable. Information kept for the team belongs to it. A founded team records the tenant and the person it was founded from.
- **Tenant**: A customer inside one team. It has a display name, a short name unique within that team, and a tenant type of intern or founding. It belongs to exactly one team. It is open, or it is unavailable. Information kept for the tenant belongs to that tenant and to its team. The tenant type selects what an approved application does. Any role on the team can view every tenant of that team.
- **Membership**: The link between one person and one team role. Team roles are owner, member, and intern. A person has at most one role on a given team. The configured operator is not a membership.
- **Invitation**: A pending offer for one email address to join one team as member or intern. It records who sent it, when it expires, and whether it is still open. It is team-owned information.
- **Team-owned information**: Any information the product keeps for a team, including the information kept for its tenants. Memberships and invitations are the team-owned information introduced by this feature. Later product information that is kept for a team follows the same boundary. A user's sign-in identity is not team-owned information.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A signed-in person can create a team and be working inside it in under 2 minutes.
- **SC-002**: An owner can send an invitation, and the invited person can accept and see that team's information, in under 3 minutes from the time the invitation is received.
- **SC-003**: In acceptance tests, 100% of attempts to view or change another team's information are refused, and none of those refusals reveal whether the information exists.
- **SC-004**: After a person switches the team they are working in, the information they see matches the newly chosen team within 2 seconds, with no information from the previous team still visible.
- **SC-005**: After a member is removed or leaves, 100% of their later attempts to view or change that team's information are refused.
- **SC-006**: After a team is closed, 100% of its former members can still sign in to their personal accounts, and 0% can open that team's information or accept its invitations.
- **SC-007**: With 1,000 teams in use, a person working in one team still sees only that team's information during ordinary viewing, searching, and membership tasks.
- **SC-008**: 100% of information added while a person is working in a team remains available to the remaining members after that person leaves.
- **SC-009**: In acceptance tests, 100% of visits to an address that matches no open team select no team, leave the primary team unselected, and do not confirm that a customer exists.
- **SC-010**: The configured operator can administer team records from the primary team's address, and 100% of that operator's attempts to use owner or member abilities in a customer team they do not belong to are refused.
- **SC-011**: In acceptance tests, a person who belongs to one team and then joins a second team holds both memberships on the same account, remains working in the first team until they switch, and sees none of the second team's information while working in the first.
- **SC-012**: In acceptance tests with one team and two tenants, an owner, a member, and an intern each see both tenants' information. A person working in another team sees neither, and every such refusal omits the tenant's name.
- **SC-013**: In acceptance tests, finishing the usual intern join adds exactly one intern role on that team, and that person can see the team's tenants. Finishing a founding join creates exactly one founded team owned by that person and adds no role on the source team. A repeat of that founding join creates no second team.

## Assumptions

- Removal is a soft delete. The product keeps the stored record and stops offering it. The record is not erased. Closing a team and making a team unavailable are not deletes.
- A team is the privacy boundary people see. "Single-database multi-tenancy" means every team uses one product and one shared place where information is kept. In this specification a tenant is a customer that belongs to one team. A screen may label a tenant as a brand. Brand is a label, not a second record. A separate place to keep each team's information is a different operating model and is outside this feature.
- People sign in with X. The product does not offer public registration or password sign-in. Existing accounts are not placed in a team automatically. A person creates a team, accepts an invitation, or completes an approved application before they can view or change that team's information. An approved application or invitation to a further team adds a membership and leaves the memberships they already hold.
- An email address on team-owned information does not create an account and does not make that information follow the person into another team.
- The team a person is working in is an explicit choice, remembered for the address of this product they are using. A person with one team is placed there when they sign in. A person with several teams continues in the one they chose last at that address.
- Team roles are owner, member, and intern. A person holds at most one role on a given team. Any role can view every tenant of the team they are working in. Intern is the usual result of an approved application: see the team, see every tenant, see their own application, and comment. Intern does not invite, approve, or manage the team. A later specification may add an ability to those roles. It does not add another membership list, and it does not add a role that hides some tenants of the working team. Suspended memberships are outside this feature. The usual tenant type is intern. A team owner marks the fewer tenants whose approval founds a new team. Comment threads, scores, ranks, badges, task boards, and gigs are later work. The intern's comment permission is recorded now.
- A configured operator may administer team records from the primary team's address. That access does not open customer information in a team the operator does not belong to. The operator account is prepared ahead of public registration.
- Owners manage membership for the team they are working in. Invitation links are delivered to the invited email address, expire seven days after they are issued, and are completed by signing in with X. The invitation names the inviting team and the inviter, and offers member or intern.
- A team may have one web address that opens this product, and opening the product there selects that team while it is open. An address that matches no open team selects no team. Public sites that submit into a tenant are channels defined by the applications specification, and a team may have many of them through its tenants. A separate sign-in page on each public site is outside this feature.
- The primary team is the team that carries the primary mark. It is not the default place a public site writes.
- A later group or conversation is team-owned unless its own specification says its members may come from more than one team.
- Work started for a team continues for that team. Work with no team selected keeps nothing.
- A team is the gamification-based project-management group. A team has many tenants. Scores, ranks, badges, task boards, messaging, and gigs are later work on that team and are outside this feature. Billing, plans, usage limits, and moving information between teams or between tenants are outside this feature.
- This feature does not add further product areas. It introduces teams, tenants, memberships, and invitations, and it defines the privacy rule that later team-owned information must follow.
