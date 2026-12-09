# Feature Specification: Single-Database Multi-Tenancy

**Feature Branch**: `001-single-db-tenancy`

**Created**: 2026-12-07

**Amended**: 2026-12-09

**Status**: Draft

**Input**: User description: "Feature Specification: Single-Database Multi-Tenancy"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create an organization and keep its information private (Priority: P1)

A signed-in person creates an organization, becomes its owner, and works inside it. Information they add for that organization stays with that organization. Someone working in any other organization cannot see or change it, including when they know or guess how to ask for it.

**Why this priority**: A private boundary between customers is the value of supporting many organizations in one product. Sharing, switching, and closing an organization are only safe after that boundary holds.

**Independent Test**: Create two organizations owned by different people. Add information in the first. From the second, try to view, list, and change that information. The second person never sees it, and the product does not confirm that it exists.

**Acceptance Scenarios**:

1. **Given** a signed-in person who belongs to no organization, **When** they create an organization with a display name and a short name, **Then** they become its owner, that organization is the one they are working in, and they can see it among their organizations.
2. **Given** an owner working in their organization, **When** they add information for that organization, **Then** the information is kept with that organization and is visible to them while they are working in it.
3. **Given** two organizations with different owners, **When** the owner of the second organization tries to open, list, or change information that belongs to the first, **Then** access is refused and the response does not confirm whether that information exists.
4. **Given** a person working in an organization, **When** they view a list, search, count, or other presentation of organization information, **Then** the result includes only the organization they are working in.
5. **Given** a person creates an organization, **When** they start working in it, **Then** they use the same product as every other organization, with no separate copy of the product to open and no separate place set up to keep that organization's information.
6. **Given** a person chooses a short name that another organization already uses, **When** they try to create the organization, **Then** creation is refused and they are asked to choose a different short name. A display name already used by another organization is allowed.

---

### User Story 2 - Invite teammates into one organization (Priority: P2)

An owner invites people by email. A person who accepts becomes a member and, once working in that organization, sees the same organization information as the owner. Members cannot manage membership. An owner can remove a member, and that person loses access on their next attempt.

**Why this priority**: An organization becomes useful when more than one person can share its information. Membership depends on the private boundary from Story 1 and is the next slice that can be demonstrated on its own.

**Independent Test**: As an owner, invite an email address, accept as that person, confirm they can see the organization's information while working in it, then remove them and confirm the next view is refused.

**Acceptance Scenarios**:

1. **Given** an owner working in their organization, **When** they invite an email address, **Then** one pending invitation exists for that organization and email, the owner can see and revoke it, and the owner is not told whether that email already has an account.
2. **Given** a pending invitation, **When** the invited person receives it, **Then** the invitation names the inviting organization's display name and the inviter's name, and it includes nothing about any other organization.
3. **Given** a pending invitation for an email that already has an account, **When** that person accepts while the invitation is still valid, **Then** they become a member of that organization only. If they were already working in another organization, they keep working in that one until they switch. If they were working in none, the joined organization becomes the one they are working in.
4. **Given** a pending invitation for an email that has no account, **When** that person creates an account and accepts while the invitation is still valid, **Then** they become a member of that organization and it is the one they are working in.
5. **Given** a member who is not an owner, **When** they try to invite someone, review pending invitations, revoke an invitation, remove someone, change roles, rename the organization, or close it, **Then** the product refuses each action.
6. **Given** a member who could previously see an organization's information, **When** an owner removes them, **Then** their next attempt to view or change that organization's information is refused, including information they could open before removal.
7. **Given** a pending invitation, **When** the owner revokes it, it is past its expiration, or the organization has been closed, **Then** the invited person cannot accept it.
8. **Given** a pending invitation for an email and organization, **When** the owner invites that same email to that same organization again, **Then** the original pending invitation remains and a second one is not created.
9. **Given** a person who is already a member of an organization, **When** they try to accept an invitation to that same organization, **Then** no second membership is created and they are told they already belong.
10. **Given** a member changes their personal name or email, **When** other members of an organization they belong to view that membership, **Then** they see the updated personal details while they are working in that organization, and the person's other organization memberships still refer to the same person.
11. **Given** an owner working in an organization, **When** they view its membership, **Then** they see the name and email of people who belong to it, and they do not see any other organization those people belong to. A person who is not working in that organization cannot see that membership list.

---

### User Story 3 - Work in more than one organization (Priority: P3)

A person who belongs to more than one organization chooses which one they are working in. Switching replaces the information they see with that organization's information. Belonging to another organization does not reveal it until they switch to it.

**Why this priority**: People who belong to several customers need one sign-in and a clear current organization. The product is already useful when each person belongs to one organization, so switching follows membership.

**Independent Test**: Belong to two organizations, add different information in each, switch between them, and confirm each view shows only the organization now being worked in.

**Acceptance Scenarios**:

1. **Given** a person who belongs to two organizations, **When** they switch from the first to the second, **Then** they see only the second organization's information, and the second organization is still the one they are working in the next time they use the product.
2. **Given** a person who belongs to two organizations and is working in the first, **When** they try to open information that belongs to the second, **Then** access is refused and the response does not confirm whether that information exists.
3. **Given** a person who belongs to exactly one organization, **When** they sign in, **Then** that organization is the one they are working in without an extra choice.
4. **Given** a person who belongs to no organization, **When** they sign in, **Then** they are shown how to create an organization and any invitations waiting for their email, and they cannot store organization-owned information until they are working in an organization.
5. **Given** a person who already belongs to an organization, **When** they accept an invitation to a different organization, **Then** they belong to both, and they continue working in the organization they were already working in until they switch.

---

### User Story 4 - Leave or close an organization without stranding it (Priority: P4)

A member can leave when someone else still owns the organization. An owner can appoint another owner. The last owner cannot abandon the organization. An owner can close it. Former members keep their personal accounts, and the closed organization's information is no longer available to them.

**Why this priority**: Organizations need someone who remains accountable, and customers need a way to end one. Private work and shared membership already deliver value before closure exists.

**Independent Test**: Create an organization with two owners and one member. The member leaves. Demoting an owner succeeds only while another owner remains. Removing the last owner fails. Closing the organization leaves personal sign-in working and blocks access to the organization's information.

**Acceptance Scenarios**:

1. **Given** an organization with at least one other owner, **When** an owner leaves or is demoted to member, **Then** the organization continues for the remaining people. A person who left can no longer view its information.
2. **Given** an organization with a single owner, **When** that owner tries to leave, be removed, or be demoted, **Then** the product refuses the action and the organization remains available to that owner until they appoint another owner or close the organization.
3. **Given** an owner closes an organization, **When** a former member next uses the product, **Then** their personal account still works, the closed organization no longer appears among their organizations, pending invitations can no longer be accepted, and the organization's information is unavailable.
4. **Given** a member leaves an organization, **When** the remaining members view it, **Then** information that person added stays with the organization, and the person who left can no longer see it.
5. **Given** an owner working in an organization, **When** they change its display name or short name to a short name no other organization uses, **Then** the same organization continues with the new names and membership is unchanged. A short name already in use is refused.

---

### User Story 5 - Open the product at an organization's web address (Priority: P2)

An organization may have one web address. Opening the product there selects that organization while it is open. An address that matches no open organization selects no organization. A closed or otherwise unavailable organization's address does the same, and that organization no longer appears among the organizations a person can choose.

**Why this priority**: A published address is how a customer opens their own organization. It is safe only because Story 1 already refuses cross-organization access.

**Independent Test**: Give one open organization a web address and open it as a member. Then open an unknown address and the address of an unavailable organization. Neither visit selects the primary organization or confirms that a customer exists.

**Acceptance Scenarios**:

1. **Given** an open organization with a web address, **When** a member opens the product at that address, **Then** that organization is the one in use for the visit, and they see only its information.
2. **Given** an open organization with a web address, **When** a person who does not belong to it opens that address, **Then** they do not see its information, and the product does not confirm that the information exists.
3. **Given** at least one organization exists, **When** a person opens an address that matches no open organization, **Then** the product selects no organization, including the primary organization, and the response does not confirm that a customer organization exists.
4. **Given** an organization that is closed or otherwise unavailable and that had a web address, **When** someone opens that address, **Then** the product selects no organization, the response does not confirm that a customer exists, and that organization does not appear among the organizations a person can choose.
5. **Given** no organization exists yet, **When** someone opens the product to create the first organization, **Then** there is no organization boundary to apply. After an organization exists, an address that matches no open organization follows scenario 3.

---

### User Story 6 - Recognize the primary organization and limit the operator (Priority: P3)

The product marks one organization as the primary organization, the organization that represents the application. People choose which organization they are working in while they use that organization's address. A configured operator may look after organization records only from that address, and that access does not make them an owner or a member of a customer organization.

**Why this priority**: Several memberships need one place to choose among them, and organization records need an operator who cannot read customer work by holding that access. Stories 1 through 3 already deliver private work, membership, and switching.

**Independent Test**: Mark the primary organization, add customer organizations, and confirm the product still recognizes the marked one. As the operator, administer a customer organization record from the primary address, then try to invite or view that customer's membership without belonging to it.

**Acceptance Scenarios**:

1. **Given** one organization carries the primary mark, **When** the product recognizes the application organization, **Then** it uses that mark. Adding other organizations leaves the mark where it is. Setting the product up again, or restoring its information, keeps the same organization primary because the mark is part of that organization's information.
2. **Given** a person who belongs to two customer organizations, **When** they use the primary organization's address and choose the second, **Then** they see only the second organization's information, and that choice is still in effect the next time they use the product.
3. **Given** the configured operator is using the primary organization's address, **When** they review organization records, make a customer organization unavailable, make it available again, or permanently remove a customer organization, **Then** those actions apply to the organization records. People who still belong to an organization the operator made unavailable can work in it again once it is available. Memberships and invitations that ended because an owner closed the organization stay ended after it is made available again.
4. **Given** the operator does not belong to a customer organization, **When** they try to invite, remove people, view its membership, or view its other information, **Then** access is refused and the response does not confirm that the information exists.
5. **Given** any person, including the operator, **When** they try to close or permanently remove the primary organization, **Then** the product refuses and the primary organization remains.
6. **Given** a person who is not the configured operator, **When** they try to open the operator's organization-administration actions, **Then** access is refused and the response does not confirm that those actions exist.

---

### Edge Cases

- A person is removed, or their organization is closed, while they are signed in and viewing it. The next action that reads or changes that organization's information is refused.
- A person follows a saved link to information after switching organizations, after being removed, or after the organization is closed. Access is refused, and the response does not confirm that the information exists in another organization.
- Two people work in the same organization, and one is removed while both are saving. The removed person's save is refused. The remaining member's save stays with the organization.
- An owner invites an email, then revokes the invitation before it is accepted. No membership is created, and the recipient cannot join with that invitation.
- An owner invites the same email again after a revoke or after expiration. A new invitation is created with a new seven-day period.
- The last owner tries to close an organization that still has members and pending invitations. Memberships and pending invitations end together, and those people can no longer view the organization or accept its invitations.
- A person who belongs to no organization tries to add organization-owned information. The product shows how to create or join an organization and does not keep that information under an unnamed organization.
- A list, search, count, or empty state could hint that another organization holds information. What the person sees reflects only the organization they are working in.
- An owner changes their own role in a way that would leave the organization with no owner. The change is refused.
- A person belongs to several organizations and is removed from the one they are working in. They no longer see that organization's information, and they can switch to another organization they still belong to. If none remain, they see the same guidance as a person who belongs to no organization.
- A person who belongs to two organizations is working in the first and opens an address that names the second. The product keeps them in the first. Access to the second is refused, and the response does not confirm that the second organization's information exists.
- A person opens the address of an organization that is closed or otherwise unavailable. The product selects no organization and does not confirm that a customer exists there.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The product MUST let a signed-in person create an organization by providing a display name and a short name, and MUST make that person an owner of the new organization.
- **FR-002**: All organizations MUST be used from the same product and MUST keep their information in the same shared place. Creating an organization MUST NOT set up a separate copy of the product or a separate place to keep that organization's information.
- **FR-003**: A person MUST be able to view and change organization-owned information only while they are a member of that organization and it is the organization they are currently working in.
- **FR-004**: When a person requests organization-owned information for any organization other than the one they are working in, the product MUST refuse access and MUST NOT reveal whether that information exists.
- **FR-005**: Lists, searches, counts, and any copy of organization-owned information the product shows or sends MUST include only the organization the person is working in. An invitation MUST name only the organization that issued it.
- **FR-006**: Information added while a person is working in an organization MUST be kept with that organization, including after that person leaves or is removed.
- **FR-007**: A person's sign-in identity MUST stay personal and singular. The product MUST NOT keep a separate copy of that person inside each organization. A change to the person's name or email MUST be the same change wherever their memberships are shown.
- **FR-008**: An organization MUST be able to have one or more owners and any number of members. An owner MUST be able to appoint a member as an owner, or demote an owner to a member, only when at least one owner would remain.
- **FR-009**: An owner MUST be able to invite a person by email, review pending invitations for the organization they are working in, and revoke a pending invitation. The act of inviting MUST NOT tell the owner whether that email already has an account. A member who is not an owner MUST NOT be able to invite, review pending invitations, revoke, remove people, change roles, rename the organization, or close it.
- **FR-010**: A person with an existing account MUST be able to accept a still-valid invitation and become a member. A person without an account MUST be able to create an account and then accept. Accepting MUST add membership in that organization only. If the person was already working in an organization, that choice MUST stay unchanged. If they were working in none, the joined organization MUST become the one they are working in.
- **FR-011**: An invitation MUST be acceptable only for the organization that issued it, MUST expire seven days after it is issued, and MUST NOT be acceptable after it is revoked, after it expires, or after the organization is closed.
- **FR-012**: The product MUST allow at most one pending invitation for the same email and organization. Inviting that email again while the invitation is pending MUST leave the original invitation in place. Inviting again after a revoke or expiration MUST create a new invitation with a new seven-day period. Accepting MUST NOT create a second membership for someone who is already a member.
- **FR-013**: An owner MUST be able to remove a member. Removal MUST end that person's access to the organization's information on their next attempt to view or change it.
- **FR-014**: A person who belongs to more than one organization MUST be able to choose which one they are working in. After the choice, only that organization's information is visible, and the choice MUST still be in effect the next time they use the product until they choose again.
- **FR-015**: A person who belongs to exactly one organization MUST be placed in that organization when they sign in. A person who belongs to none MUST be shown how to create an organization and any invitations addressed to their email, and MUST NOT be able to store organization-owned information until they are working in an organization.
- **FR-016**: A member MUST be able to leave an organization when at least one owner will remain. Leaving MUST end their access and MUST leave information they added with the organization.
- **FR-017**: The product MUST refuse to let the last owner leave, be removed, or be demoted. The last owner MUST still be able to appoint another owner or close the organization.
- **FR-018**: An owner MUST be able to close the organization they are working in. Closing MUST end its memberships and pending invitations, MUST remove it from former members' organizations, and MUST make its information unavailable to them. Former members' personal accounts MUST continue to work.
- **FR-019**: Display names MAY be shared by more than one organization. Short names MUST be unique across the product. When a chosen short name is already in use, the product MUST refuse the change or creation and ask for a different short name.
- **FR-020**: While working in an organization, a member MUST be able to see the display name, short name, and the name and email of that organization's members. They MUST NOT be shown which other organizations those members belong to. Someone who is not working in the organization MUST NOT see its membership details.
- **FR-021**: An owner MUST be able to change the display name and short name of the organization they are working in. A rename MUST keep the same organization and the same memberships.
- **FR-022**: An organization MAY have one web address, and that address MUST be unique across the product. Opening the product at an open organization's web address MUST select that organization for the visit. Viewing and changing its information still requires membership and that it is the organization the person is working in.
- **FR-023**: Before any organization exists, the product has no organization boundary to apply. After at least one organization exists, an address that matches no open organization MUST select no organization, including the primary organization. The response MUST NOT confirm whether a customer organization exists, and the person MUST NOT be able to view or store customer information on that visit.
- **FR-024**: When an organization is closed or otherwise unavailable, its web address MUST follow FR-023, and the organization MUST disappear from the organizations a person can choose.
- **FR-025**: The product MUST mark one organization as the primary organization. That mark is how the product recognizes the application organization, including after later organizations exist and after the information is set up again or restored. While a person uses the primary organization's address, they choose which organization they are working in from the organizations they belong to. Closing or permanently removing the primary organization MUST be refused.
- **FR-026**: A configured operator MAY review organization records, make a customer organization unavailable, make it available again, and permanently remove a customer organization, only while using the primary organization's address. People who still belong to an organization the operator made unavailable MUST be able to work in it again once it is available. Memberships and invitations ended by an owner's close MUST stay ended if that organization is later made available again. The operator MUST NOT gain owner or member abilities in a customer organization unless they already belong to it. Anyone else MUST be refused the operator's actions, and the refusal MUST NOT confirm that those actions exist.

### Key Entities

- **User**: A personal sign-in identity with a name, email, and the secret they use to sign in. One person can belong to many organizations. The person is not owned by any organization.
- **Organization**: The customer boundary inside the shared product. It has a display name, a unique short name, at most one web address, and one or more owners while it is open. One organization carries the primary mark and represents the application. An organization is open, or it is unavailable. Information kept for the organization belongs to it.
- **Membership**: The link between one person and one organization, with a role of owner or member. A person has at most one role in a given organization. The configured operator is not a membership.
- **Invitation**: A pending offer for one email address to join one organization. It records who sent it, when it expires, and whether it is still open. It is organization-owned information.
- **Organization-owned information**: Any information the product keeps for an organization. Memberships and invitations are the organization-owned information introduced by this feature. Later product information that is kept for an organization follows the same boundary. A user's sign-in identity is not organization-owned information.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A signed-in person can create an organization and be working inside it in under 2 minutes.
- **SC-002**: An owner can send an invitation, and the invited person can accept and see that organization's information, in under 3 minutes from the time the invitation is received.
- **SC-003**: In acceptance tests, 100% of attempts to view or change another organization's information are refused, and none of those refusals reveal whether the information exists.
- **SC-004**: After a person switches the organization they are working in, the information they see matches the newly chosen organization within 2 seconds, with no information from the previous organization still visible.
- **SC-005**: After a member is removed or leaves, 100% of their later attempts to view or change that organization's information are refused.
- **SC-006**: After an organization is closed, 100% of its former members can still sign in to their personal accounts, and 0% can open that organization's information or accept its invitations.
- **SC-007**: With 1,000 organizations in use, a person working in one organization still sees only that organization's information during ordinary viewing, searching, and membership tasks.
- **SC-008**: 100% of information added while a person is working in an organization remains available to the remaining members after that person leaves.
- **SC-009**: In acceptance tests, 100% of visits to an address that matches no open organization select no organization, leave the primary organization unselected, and do not confirm that a customer exists.
- **SC-010**: The configured operator can administer organization records from the primary organization's address, and 100% of that operator's attempts to use owner or member abilities in a customer organization they do not belong to are refused.

## Assumptions

- An organization is the tenancy boundary people see. "Single-database multi-tenancy" means every organization uses one product and one shared place where information is kept. A separate place to keep each organization's information is a different operating model and is outside this feature.
- People already sign in with a personal account. Existing accounts are not placed in an organization automatically. A person creates an organization or accepts an invitation before they can add organization-owned information.
- The organization a person is working in is an explicit choice. A person with one organization is placed there when they sign in. A person with several organizations continues in the one they chose last.
- Roles for this feature are owner and member. A person holds at most one of those roles in an organization. Finer permissions inside an organization, and suspended memberships, are outside this feature.
- A configured operator may administer organization records from the primary organization's address. That access does not open customer information in an organization the operator does not belong to.
- Owners manage membership for the organization they are working in. Invitation links are delivered to the invited email address and expire seven days after they are issued. The invitation names the inviting organization and the inviter.
- An organization may have one web address, and opening the product there selects that organization while it is open. An address that matches no open organization selects no organization. A separate sign-in page per organization is outside this feature.
- The primary organization is the organization that carries the primary mark.
- Billing, plans, usage limits, moving information between organizations, and signing in through an employer's identity provider are outside this feature.
- This feature does not add further product areas. It introduces organizations, memberships, and invitations, and it defines the privacy rule that later organization-owned information must follow.
