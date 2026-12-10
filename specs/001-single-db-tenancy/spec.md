# Feature Specification: Single-Database Multi-Tenancy

**Feature Branch**: `001-single-db-tenancy`

**Created**: 2026-12-07

**Amended**: 2026-12-10

**Status**: Draft

**Input**: User description: "Feature Specification: Single-Database Multi-Tenancy"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create a clan and keep its information private (Priority: P1)

A signed-in person creates a clan, becomes its owner, and works inside it. Information they add for that clan stays with that clan. Someone working in any other clan cannot see or change it, including when they know or guess how to ask for it.

**Why this priority**: A private boundary between customers is the value of supporting many clans in one product. Sharing, switching, and closing a clan are only safe after that boundary holds.

**Independent Test**: Create two clans owned by different people. Add information in the first. From the second, try to view, list, and change that information. The second person never sees it, and the product does not confirm that it exists.

**Acceptance Scenarios**:

1. **Given** a signed-in person who belongs to no clan, **When** they create a clan with a display name and a short name, **Then** they become its owner, that clan is the one they are working in, and they can see it among their clans.
2. **Given** an owner working in their clan, **When** they add information for that clan, **Then** the information is kept with that clan and is visible to them while they are working in it.
3. **Given** two clans with different owners, **When** the owner of the second clan tries to open, list, or change information that belongs to the first, **Then** access is refused and the response does not confirm whether that information exists.
4. **Given** a person working in a clan, **When** they view a list, search, count, or other presentation of clan information, **Then** the result includes only the clan they are working in.
5. **Given** a person creates a clan, **When** they start working in it, **Then** they use the same product as every other clan, with no separate copy of the product to open and no separate place set up to keep that clan's information.
6. **Given** a person chooses a short name that another clan already uses, **When** they try to create the clan, **Then** creation is refused and they are asked to choose a different short name. A display name already used by another clan is allowed.

---

### User Story 2 - Invite teammates into one clan (Priority: P2)

An owner invites people by email. A person who accepts becomes a member and, once working in that clan, sees the same clan information as the owner. Members cannot manage membership. An owner can remove a member, and that person loses access on their next attempt.

**Why this priority**: A clan becomes useful when more than one person can share its information. Membership depends on the private boundary from Story 1 and is the next slice that can be demonstrated on its own.

**Independent Test**: As an owner, invite an email address, accept as that person, confirm they can see the clan's information while working in it, then remove them and confirm the next view is refused.

**Acceptance Scenarios**:

1. **Given** an owner working in their clan, **When** they invite an email address, **Then** one pending invitation exists for that clan and email, the owner can see and revoke it, and the owner is not told whether that email already has an account.
2. **Given** a pending invitation, **When** the invited person receives it, **Then** the invitation names the inviting clan's display name and the inviter's name, and it includes nothing about any other clan.
3. **Given** a pending invitation for an email that already has an account, **When** that person accepts while the invitation is still valid, **Then** they become a member of that clan only. If they were already working in another clan, they keep working in that one until they switch. If they were working in none, the joined clan becomes the one they are working in.
4. **Given** a pending invitation for an email that has no account, **When** that person signs in with X from the invitation while it is still valid, **Then** the product creates their personal account from that sign-in, they become a member of that clan, and it is the one they are working in.
5. **Given** a member who is not an owner, **When** they try to invite someone, review pending invitations, revoke an invitation, remove someone, change roles, rename the clan, or close it, **Then** the product refuses each action.
6. **Given** a member who could previously see a clan's information, **When** an owner removes them, **Then** their next attempt to view or change that clan's information is refused, including information they could open before removal.
7. **Given** a pending invitation, **When** the owner revokes it, it is past its expiration, or the clan has been closed, **Then** the invited person cannot accept it.
8. **Given** a pending invitation for an email and clan, **When** the owner invites that same email to that same clan again, **Then** the original pending invitation remains and a second one is not created.
9. **Given** a person who is already a member of a clan, **When** they try to accept an invitation to that same clan, **Then** no second membership is created and they are told they already belong.
10. **Given** a member changes their personal name or email, **When** other members of a clan they belong to view that membership, **Then** they see the updated personal details while they are working in that clan, and the person's other clan memberships still refer to the same person.
11. **Given** an owner working in a clan, **When** they view its membership, **Then** they see the name and email of people who belong to it, and they do not see any other clan those people belong to. A person who is not working in that clan cannot see that membership list.

---

### User Story 3 - Work in more than one clan (Priority: P2)

A clan is a gamification-based project-management team. A person may belong to more than one clan at the same time and chooses which one they are working in. Switching replaces the information they see with that clan's information. Belonging to another clan does not reveal it until they switch to it.

**Why this priority**: People join several teams with one sign-in. Each team's work stays private until that team is the one they are working in. Creating a clan and inviting the first members come first. Belonging to more than one team is part of the same membership rules.

**Independent Test**: Belong to two clans, add different information in each, switch between them, and confirm each view shows only the clan now being worked in. Join a second clan while already working in the first, and confirm both memberships remain and the working clan stays the first until a switch.

**Acceptance Scenarios**:

1. **Given** a person who belongs to two clans, **When** they switch from the first to the second, **Then** they see only the second clan's information, and the second clan is still the one they are working in the next time they use this product at the same address until they choose again.
2. **Given** a person who belongs to two clans and is working in the first, **When** they try to open information that belongs to the second, **Then** access is refused and the response does not confirm whether that information exists.
3. **Given** a person who belongs to exactly one clan, **When** they sign in, **Then** that clan is the one they are working in without an extra choice.
4. **Given** a person who belongs to no clan, **When** they sign in, **Then** they are shown how to create a clan and any invitations waiting for their email, and they cannot store clan-owned information until they are working in a clan.
5. **Given** a person who already belongs to a clan, **When** they accept an invitation to a different clan, **Then** they belong to both, and they continue working in the clan they were already working in until they switch.
6. **Given** a person who already belongs to a clan, **When** they join a different clan through an approved application, **Then** they belong to both, and they continue working in the clan they were already working in until they switch. The applications specification defines how that application is submitted and approved.

---

### User Story 4 - Leave or close a clan without stranding it (Priority: P4)

A member can leave when someone else still owns the clan. An owner can appoint another owner. The last owner cannot abandon the clan. An owner can close it. Former members keep their personal accounts, and the closed clan's information is no longer available to them.

**Why this priority**: Clans need someone who remains accountable, and customers need a way to end one. Private work and shared membership already deliver value before closure exists.

**Independent Test**: Create a clan with two owners and one member. The member leaves. Demoting an owner succeeds only while another owner remains. Removing the last owner fails. Closing the clan leaves personal sign-in working and blocks access to the clan's information.

**Acceptance Scenarios**:

1. **Given** a clan with at least one other owner, **When** an owner leaves or is demoted to member, **Then** the clan continues for the remaining people. A person who left can no longer view its information.
2. **Given** a clan with a single owner, **When** that owner tries to leave, be removed, or be demoted, **Then** the product refuses the action and the clan remains available to that owner until they appoint another owner or close the clan.
3. **Given** an owner closes a clan, **When** a former member next uses the product, **Then** their personal account still works, the closed clan no longer appears among their clans, pending invitations can no longer be accepted, and the clan's information is unavailable.
4. **Given** a member leaves a clan, **When** the remaining members view it, **Then** information that person added stays with the clan, and the person who left can no longer see it.
5. **Given** an owner working in a clan, **When** they change its display name or short name to a short name no other clan uses, **Then** the same clan continues with the new names and membership is unchanged. A short name already in use is refused.

---

### User Story 5 - Open the product at a clan's web address (Priority: P2)

A clan may have one web address. Opening the product there selects that clan while it is open. An address that matches no open clan selects no clan. A closed or otherwise unavailable clan's address does the same, and that clan no longer appears among the clans a person can choose.

**Why this priority**: A published address is how a customer opens their own clan. It is safe only because Story 1 already refuses cross-clan access.

**Independent Test**: Give one open clan a web address and open it as a member. Then open an unknown address and the address of an unavailable clan. Neither visit selects the primary clan or confirms that a customer exists.

**Acceptance Scenarios**:

1. **Given** an open clan with a web address, **When** a member opens the product at that address, **Then** that clan is the one in use for the visit, and they see only its information.
2. **Given** an open clan with a web address, **When** a person who does not belong to it opens that address, **Then** they do not see its information, and the product does not confirm that the information exists.
3. **Given** at least one clan exists, **When** a person opens an address that matches no open clan, **Then** the product selects no clan, including the primary clan, and the response does not confirm that a customer clan exists.
4. **Given** a clan that is closed or otherwise unavailable and that had a web address, **When** someone opens that address, **Then** the product selects no clan, the response does not confirm that a customer exists, and that clan does not appear among the clans a person can choose.
5. **Given** no clan exists yet, **When** someone opens the product to create the first clan, **Then** there is no clan boundary to apply. After a clan exists, an address that matches no open clan follows scenario 3.

---

### User Story 6 - Recognize the primary clan and limit the operator (Priority: P3)

The product marks one clan as the primary clan, the clan that represents the application. People choose which clan they are working in while they use that clan's address. A configured operator may look after clan records only from that address, and that access does not make them an owner or a member of a customer clan.

**Why this priority**: Several memberships need one place to choose among them, and clan records need an operator who cannot read customer work by holding that access. Stories 1 through 3 already deliver private work, membership, and switching.

**Independent Test**: Mark the primary clan, add customer clans, and confirm the product still recognizes the marked one. As the operator, administer a customer clan record from the primary address, then try to invite or view that customer's membership without belonging to it.

**Acceptance Scenarios**:

1. **Given** one clan carries the primary mark, **When** the product recognizes the application clan, **Then** it uses that mark. Adding other clans leaves the mark where it is. Setting the product up again, or restoring its information, keeps the same clan primary because the mark is part of that clan's information.
2. **Given** a person who belongs to two customer clans, **When** they use the primary clan's address and choose the second, **Then** they see only the second clan's information, and that choice is still in effect the next time they use the product.
3. **Given** the configured operator is using the primary clan's address, **When** they review clan records, make a customer clan unavailable, make it available again, or permanently remove a customer clan, **Then** those actions apply to the clan records. People who still belong to a clan the operator made unavailable can work in it again once it is available. Memberships and invitations that ended because an owner closed the clan stay ended after it is made available again.
4. **Given** the operator does not belong to a customer clan, **When** they try to invite, remove people, view its membership, or view its other information, **Then** access is refused and the response does not confirm that the information exists.
5. **Given** any person, including the operator, **When** they try to close or permanently remove the primary clan, **Then** the product refuses and the primary clan remains.
6. **Given** a person who is not the configured operator, **When** they try to open the operator's clan-administration actions, **Then** access is refused and the response does not confirm that those actions exist.

---

### User Story 7 - Keep many clients inside one clan (Priority: P2)

A clan owner adds more than one client to the clan. Clan-level people can work across every client. A person given a role on one client sees that client and does not see the clan's other clients. The same person can hold a clan role and a client role, and both are memberships of the one account.

**Why this priority**: A team serves more than one customer. Privacy between customers inside the team depends on the clan boundary from Story 1 and the membership rules from Stories 2 and 3.

**Independent Test**: Create one clan with two clients and different information in each. As a clan member, see both. As a person with a role only on the first client, see the first and receive a refusal for the second that does not name the second client.

**Acceptance Scenarios**:

1. **Given** a clan owner working in their clan, **When** they create a client with a display name and a short name no other client in that clan uses, **Then** the client belongs to that clan and the owner can see it among the clan's clients.
2. **Given** a clan with two clients, **When** a clan member works in that clan, **Then** they can see both clients' information. **When** a person who holds a role only on the first client works in that clan, **Then** they see the first client's information and a request for the second is refused without confirming that the second client exists.
3. **Given** a person who holds a clan role, **When** they also accept a role on one client in that clan, **Then** both memberships refer to the same person, and the client role does not remove the clan role.
4. **Given** a person who holds roles on two clients in the same clan and holds no clan role, **When** they choose the second client, **Then** they see only that client's information, and the choice is still in effect the next time they work in that clan until they choose again.
5. **Given** a clan owner, **When** they invite a person to one client, **Then** acceptance adds a role on that client only. The invitation names that clan and that client and nothing about any other client.
6. **Given** a client is closed, **When** a former client member next uses the product, **Then** that client's information is unavailable, their other client roles and any clan role remain, and the clan remains open.
7. **Given** a client whose saved type adds an intern, **When** an approved applicant finishes joining, **Then** they hold the intern role on that client's clan. They can see that clan and their own application, and a request for another client's information is refused without naming that client.
8. **Given** a client whose saved type founds a clan, **When** an approved applicant finishes joining, **Then** the product creates one new clan, makes that person its owner, and adds no role on the source clan. A second join for the same person and the same client does not create another clan.

---

### Edge Cases

- A person is removed, or their clan is closed, while they are signed in and viewing it. The next action that reads or changes that clan's information is refused.
- A person follows a saved link to information after switching clans, after being removed, or after the clan is closed. Access is refused, and the response does not confirm that the information exists in another clan.
- Two people work in the same clan, and one is removed while both are saving. The removed person's save is refused. The remaining member's save stays with the clan.
- An owner invites an email, then revokes the invitation before it is accepted. No membership is created, and the recipient cannot join with that invitation.
- An owner invites the same email again after a revoke or after expiration. A new invitation is created with a new seven-day period.
- The last owner tries to close a clan that still has members and pending invitations. Memberships and pending invitations end together, and those people can no longer view the clan or accept its invitations.
- A person who belongs to no clan tries to add clan-owned information. The product shows how to create or join a clan and does not keep that information under an unnamed clan.
- A list, search, count, or empty state could hint that another clan holds information. What the person sees reflects only the clan they are working in.
- An owner changes their own role in a way that would leave the clan with no owner. The change is refused.
- A person belongs to several clans and is removed from the one they are working in. They no longer see that clan's information, and they can switch to another clan they still belong to. If none remain, they see the same guidance as a person who belongs to no clan.
- A person who belongs to two clans is working in the first and opens an address that names the second. The product keeps them in the first. Access to the second is refused, and the response does not confirm that the second clan's information exists.
- A person who already belongs to a clan applies to a different clan. Until that application is joined, their memberships and the clan they are working in stay as they were. After they join, they belong to both and still work in the earlier clan until they switch.
- A person with a role on one client, or an intern, requests another client's information. Access is refused, and the response does not confirm that the other client exists. A clan owner or clan member of that clan can see both clients.
- An approved applicant already holds owner or member on the destination clan. Finishing an intern join leaves that higher role in place.
- A founding join is finished by someone who already owns a clan founded from that same client. No second clan is created.
- The last clan owner tries to leave. The clan remains. A client may have no client-level owner, because the clan owner remains accountable for every client.
- A clan is closed. Every client's information becomes unavailable with the clan. Personal accounts remain.
- A person opens the address of a clan that is closed or otherwise unavailable. The product selects no clan and does not confirm that a customer exists there.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The product MUST let a signed-in person create a clan by providing a display name and a short name, and MUST make that person an owner of the new clan.
- **FR-002**: All clans MUST be used from the same product and MUST keep their information in the same shared place. Creating a clan MUST NOT set up a separate copy of the product or a separate place to keep that clan's information.
- **FR-003**: A person MUST be able to view and change clan-owned information only while that clan is the one they are currently working in. Information kept for a client MUST also require a clan-level role in that clan, or a role on that client.
- **FR-004**: When a person requests clan-owned information for any clan other than the one they are working in, the product MUST refuse access and MUST NOT reveal whether that information exists.
- **FR-005**: Lists, searches, counts, and any copy of clan-owned information the product shows or sends MUST include only the clan the person is working in, and only the clients that person may see. A clan-level invitation MUST name only the clan that issued it. A client invitation MUST name that clan and that client, and no other client.
- **FR-006**: Information added while a person is working in a clan MUST be kept with that clan, including after that person leaves or is removed.
- **FR-007**: A person's sign-in identity MUST stay personal and singular. The product MUST NOT keep a separate copy of that person inside each clan. A change to the person's name or email MUST be the same change wherever their memberships are shown. The person signs in with X. A password may be stored for that account and MUST NOT be a way to sign in. The product MUST NOT offer a public registration form.
- **FR-008**: A clan MUST be able to have one or more owners and any number of members. An owner MUST be able to appoint a member as an owner, or demote an owner to a member, only when at least one owner would remain.
- **FR-009**: A clan owner MUST be able to invite a person by email to the clan or to one client, review pending invitations for the clan they are working in, and revoke a pending invitation. A client owner MUST be able to invite a person to that client only. The act of inviting MUST NOT tell the inviter whether that email already has an account. A clan member who is not an owner MUST NOT be able to invite, review pending invitations, revoke, remove people, change roles, rename the clan, create a client, or close the clan. A client member MUST NOT be able to manage that client's membership.
- **FR-010**: A person with an existing account MUST be able to accept a still-valid invitation and receive the role it offers. A person without an account MUST be able to sign in with X from that invitation, which creates their personal account and grants that role. A clan invitation MUST add a clan-level role and no client role. A client invitation MUST add a role on that client and no clan-level role. If the person was already working in a clan, that choice MUST stay unchanged. If they were working in none, the joined clan MUST become the one they are working in. Accepting a client role while already focused on another client in that clan MUST leave that focus unchanged.
- **FR-011**: An invitation MUST be acceptable only for the clan that issued it, MUST expire seven days after it is issued, and MUST NOT be acceptable after it is revoked, after it expires, or after the clan is closed.
- **FR-012**: The product MUST allow at most one pending invitation for the same email and clan. Inviting that email again while the invitation is pending MUST leave the original invitation in place. Inviting again after a revoke or expiration MUST create a new invitation with a new seven-day period. Accepting MUST NOT create a second membership for someone who is already a member.
- **FR-013**: An owner MUST be able to remove a member. Removal MUST end that person's access to the clan's information on their next attempt to view or change it.
- **FR-014**: A person who belongs to more than one clan MUST be able to choose which one they are working in. After the choice, only that clan's information is visible. The choice MUST still be in effect the next time they use this product at the same address until they choose again. Switching MUST replace every part of the screen that shows the previous clan.
- **FR-015**: A person who belongs to exactly one clan MUST be placed in that clan when they sign in. A person who belongs to none MUST be shown how to create a clan and any invitations addressed to their email, and MUST NOT be able to view or change clan-owned information until they are working in a clan. A registered public site MAY add a new record to the clan it belongs to, and it MUST NOT be able to view or change records already kept for that clan.
- **FR-016**: A member MUST be able to leave a clan when at least one owner will remain. Leaving MUST end their access and MUST leave information they added with the clan.
- **FR-017**: The product MUST refuse to let the last owner leave, be removed, or be demoted. The last owner MUST still be able to appoint another owner or close the clan.
- **FR-018**: An owner MUST be able to close the clan they are working in. Closing MUST end its clan memberships, its client memberships, and its pending invitations, MUST remove it from former members' clans, MUST make its information and its clients' information unavailable, and MUST stop new submissions from its public sites. Former members' personal accounts MUST continue to work. Permanently removing a clan MUST remove the information kept for it, including its clients and the records its public sites submitted, and MUST leave personal accounts in place. A clan owner MUST be able to close one client. Closing that client MUST end its client memberships and pending invitations and MUST leave the clan, its clan memberships, and its other clients in place.
- **FR-019**: Display names MAY be shared by more than one clan. Short names MUST be unique across the product. When a chosen short name is already in use, the product MUST refuse the change or creation and ask for a different short name.
- **FR-020**: While working in a clan, a clan-level member MUST be able to see the display name, short name, and the name and email of that clan's members and of each client's members. A person with only client roles MUST see the members of the clients where they hold a role, and MUST NOT see the clan membership list or another client's members. Nobody sees which other clans those people belong to. Someone who is not working in the clan MUST NOT see its membership details.
- **FR-021**: An owner MUST be able to change the display name and short name of the clan they are working in. A rename MUST keep the same clan and the same memberships.
- **FR-022**: A clan MAY have one web address that opens this product, and that address MUST be unique across the product. Opening the product at an open clan's web address MUST select that clan for the visit. Viewing and changing its information still requires membership and that it is the clan the person is working in. A public site that submits into a clan is not that web address. A site attaches to one client of the clan. A clan MAY have many clients, and a client MAY have many sites. How a site attaches to a client is defined by the applications specification.
- **FR-023**: Before any clan exists, the product has no clan boundary to apply. After at least one clan exists, an address that opens this product and matches no open clan MUST select no clan, including the primary clan. The response MUST NOT confirm whether a customer clan exists, and the person MUST NOT be able to view or store customer information on that visit. A public submission is not assigned a clan by the address of this product. The primary clan is not a default destination for those submissions.
- **FR-024**: When a clan is closed or otherwise unavailable, its web address MUST follow FR-023, and the clan MUST disappear from the clans a person can choose.
- **FR-025**: The product MUST mark one clan as the primary clan. That mark is how the product recognizes the application clan, including after later clans exist and after the information is set up again or restored. While a person uses the primary clan's address, they choose which clan they are working in from the clans they belong to. Closing or permanently removing the primary clan MUST be refused.
- **FR-026**: A configured operator MAY review clan records, make a customer clan unavailable, make it available again, and permanently remove a customer clan, only while using the primary clan's address. People who still belong to a clan the operator made unavailable MUST be able to work in it again once it is available. Memberships and invitations ended by an owner's close MUST stay ended if that clan is later made available again. The operator MUST NOT gain owner or member abilities in a customer clan unless they already belong to it. Anyone else MUST be refused the operator's actions, and the refusal MUST NOT confirm that those actions exist.
- **FR-027**: A person MUST be able to belong to more than one clan at the same time. A clan is a gamification-based project-management team, and it is the only such team. Joining another clan, by a still-valid invitation or by an approved application, MUST add membership in that clan and MUST leave every membership they already hold in place. When they were already working in a clan, that choice MUST stay unchanged. Scores, ranks, badges, task boards, and gigs for that team are outside this feature. Comment threads are later work. The intern permission that allows commenting is part of this feature.
- **FR-028**: A clan MUST be able to have many clients. A client belongs to exactly one clan. A clan owner MUST be able to create a client by providing a display name and a short name that is unique among that clan's clients. Display names MAY be shared. A duplicate short name inside the clan MUST be refused.
- **FR-029**: Membership MUST have two levels. Clan roles are owner, member, and intern. Client roles are client owner and client member. A clan owner or clan member covers every client in the clan. An intern covers the clan only: they can see the clan, see their own application, and comment there, and they cannot see other clients, invite, approve, or manage the clan. A client role covers that client only. A person MAY hold one clan role and one role on each client. A clan member can see every client's information and MUST NOT manage clients, clan membership, or client membership. A client MAY have no client owner, because the clan owner remains accountable for every client. Assigning intern MUST leave an existing owner or member role on that clan in place.
- **FR-030**: A person enters a clan when they hold a clan role or a role on at least one of its clients. A clan owner or clan member MAY focus one client, and until they do they see every client they are allowed to see. An intern does not see every client. A person with only client roles and more than one client in that clan MUST choose which client they are working in. A person with only one such client is placed in it. The choice is remembered with the working clan at that product address.
- **FR-031**: The same account holds clan roles and client roles. The product MUST NOT keep a separate membership list for clients. Changing a person's name or email changes it on every membership.
- **FR-032**: A clan owner MUST be able to grant and withdraw a client role while working in the clan. A client owner MUST be able to grant and withdraw client roles for that client only. Removing a client role MUST end access to that client's information on the next attempt when the person is not a clan owner or clan member. An intern role does not keep access to another client's information.
- **FR-033**: Every clan MUST store a clan type. A clan a person creates is a team clan. A clan created from a founding application is a founded clan. The primary clan is a team clan. A clan owner MUST NOT change a founded clan into a team clan or the reverse.
- **FR-034**: Every client MUST store a client type, chosen by the clan owner and changeable for later applications. The usual type is intern: an approved join adds the intern role on that client's clan. The other type is founding: an approved join creates one founded clan, makes the applicant its owner, and adds no role on the source clan. A person who already owns a founded clan from that same client MUST be told so, and no second clan is created. The type in force at approval MUST be kept with that application so a later change to the client does not change an outstanding join.

### Key Entities

- **User**: A personal sign-in identity with a name, an email, and an X account. One person can belong to many clans. The person is not owned by any clan. A password may be stored and is not a way to sign in. An email address kept on clan-owned information is not, by itself, this identity.
- **Clan**: The boundary between teams and the gamification-based project-management team inside the shared product. A person may belong to many clans and works in one at a time. It has a display name, a unique short name, a clan type of team or founded, at most one web address, one or more owners while it is open, and any number of clients. One clan carries the primary mark and represents the application. A clan is open, or it is unavailable. Information kept for the clan belongs to it. A founded clan records the client and the person it was founded from.
- **Client**: A customer inside one clan. It has a display name, a short name unique within that clan, and a client type of intern or founding. It is open, or it is unavailable. Information kept for the client belongs to that client and to its clan. The client type selects what an approved application does. A clan owner or clan member covers every client. An intern does not. A client-level role covers that client only.
- **Membership**: The link between one person and one clan role, or between one person and one client role. Clan roles are owner, member, and intern. Client roles are client owner and client member. A person has at most one role on a given clan and at most one role on a given client, and may hold a clan role plus a role on many clients. The configured operator is not a membership.
- **Invitation**: A pending offer for one email address to join one clan. It records who sent it, when it expires, and whether it is still open. It is clan-owned information.
- **Clan-owned information**: Any information the product keeps for a clan. Memberships and invitations are the clan-owned information introduced by this feature. Later product information that is kept for a clan follows the same boundary. A user's sign-in identity is not clan-owned information.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A signed-in person can create a clan and be working inside it in under 2 minutes.
- **SC-002**: An owner can send an invitation, and the invited person can accept and see that clan's information, in under 3 minutes from the time the invitation is received.
- **SC-003**: In acceptance tests, 100% of attempts to view or change another clan's information are refused, and none of those refusals reveal whether the information exists.
- **SC-004**: After a person switches the clan they are working in, the information they see matches the newly chosen clan within 2 seconds, with no information from the previous clan still visible.
- **SC-005**: After a member is removed or leaves, 100% of their later attempts to view or change that clan's information are refused.
- **SC-006**: After a clan is closed, 100% of its former members can still sign in to their personal accounts, and 0% can open that clan's information or accept its invitations.
- **SC-007**: With 1,000 clans in use, a person working in one clan still sees only that clan's information during ordinary viewing, searching, and membership tasks.
- **SC-008**: 100% of information added while a person is working in a clan remains available to the remaining members after that person leaves.
- **SC-009**: In acceptance tests, 100% of visits to an address that matches no open clan select no clan, leave the primary clan unselected, and do not confirm that a customer exists.
- **SC-010**: The configured operator can administer clan records from the primary clan's address, and 100% of that operator's attempts to use owner or member abilities in a customer clan they do not belong to are refused.
- **SC-011**: In acceptance tests, a person who belongs to one clan and then joins a second clan holds both memberships on the same account, remains working in the first clan until they switch, and sees none of the second clan's information while working in the first.
- **SC-012**: In acceptance tests with one clan and two clients, a clan member sees both clients' information, and a person with a role on only the first client sees none of the second client's information. Every such refusal omits the other client's name.
- **SC-013**: In acceptance tests, finishing the usual intern client join adds exactly one intern role on that clan, and that person sees none of another client's information. Finishing a founding client join creates exactly one founded clan owned by that person and adds no role on the source clan. A repeat of that founding join creates no second clan.

## Assumptions

- A clan is the tenancy boundary people see. "Single-database multi-tenancy" means every clan uses one product and one shared place where information is kept. A separate place to keep each clan's information is a different operating model and is outside this feature.
- People sign in with X. The product does not offer public registration or password sign-in. Existing accounts are not placed in a clan automatically. A person creates a clan, accepts an invitation, or completes an approved application before they can view or change that clan's information. An approved application or invitation to a further clan adds a membership and leaves the memberships they already hold.
- An email address on clan-owned information does not create an account and does not make that information follow the person into another clan.
- The clan a person is working in is an explicit choice, remembered for the address of this product they are using. A person with one clan is placed there when they sign in. A person with several clans continues in the one they chose last at that address.
- Clan roles are owner, member, and intern. Client roles are client owner and client member. A person holds at most one role on a given clan and at most one role on a given client. Both levels are memberships of the same account. Owner and member see every client. Intern is the usual result of an approved application: see the clan, see their own application, and comment. Intern does not see other clients. A later specification may add an ability to those roles. It does not add another membership list. Suspended memberships are outside this feature. Limiting a person to some clients is done with client roles. The usual client type is intern. A clan owner marks the fewer clients whose approval founds a new clan. Comment threads, scores, ranks, badges, task boards, and gigs are later work. The intern's comment permission is recorded now.
- A configured operator may administer clan records from the primary clan's address. That access does not open customer information in a clan the operator does not belong to. The operator account is prepared ahead of public registration.
- Owners manage membership for the clan they are working in. Invitation links are delivered to the invited email address, expire seven days after they are issued, and are completed by signing in with X. The invitation names the inviting clan and the inviter.
- A clan may have one web address that opens this product, and opening the product there selects that clan while it is open. An address that matches no open clan selects no clan. Public sites that submit into a clan are channels defined by the applications specification, and a clan may have many of them. A separate sign-in page on each public site is outside this feature.
- The primary clan is the clan that carries the primary mark. It is not the default place a public site writes.
- A later group or conversation is clan-owned unless its own specification says its members may come from more than one clan.
- Work started for a clan continues for that clan. Work with no clan selected keeps nothing.
- A clan is the gamification-based project-management team. A clan has many clients. Scores, ranks, badges, task boards, messaging, and gigs are later work on that team and are outside this feature. Billing, plans, usage limits, and moving information between clans or between clients are outside this feature.
- This feature does not add further product areas. It introduces clans, memberships, and invitations, and it defines the privacy rule that later clan-owned information must follow.
