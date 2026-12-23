# Feature Specification: Admin

**Feature Branch**: `003-admin`

**Created**: 2026-12-15

**Amended**: 2026-12-22

**Status**: Draft

**Input**: User description: "Signed-in admin at /admin, with applications, tenants, projects, records, people, and invitations nested there. Account stays at /account. w3rd.io is the CRM. foid.farm and tax.farm are open-enrollment teams served by this product, with a landing page, a login page, and a signed-in launch form. Most other tenants stay external AHA sites. Approving a project-type application creates a project. Approving a launch application creates a team."

## Project scope

This is the scope baseline for the admin section, the hosts this product serves, open enrollment, the launch form, and the project outcome that specs 001 and 002 reserved. Spec 001 remains the tenancy baseline. Spec 002 remains the baseline for the public niche form on an external site. This specification amends those documents where it names a rule below. It does not reopen the rest.

### Purpose

A signed-in member or owner works from one admin home for the team they are working in. That home is `/admin`. An intern's home is `/account`. `w3rd.io` is the CRM and can manage every team. Most people never sign in there. `foid.farm` and `tax.farm` are the farm sites this product serves. Each is open enrollment: a person with an X account can become an intern on that farm and apply to launch a team of their own. A farm administers its own team and the child teams created when that farm approves a launch application. It does not administer the other farm's teams. The vast majority of tenants remain external AHA sites. Those sites keep asking `w3rd.io` for the public niche form. Every message this product sends is from W3RD Smith at `smith@W3RD.io`.

### Stakeholders

- **Signed-in person**: a person with an account who is working in one team at a time.
- **Owner**: the team role that approves, declines, and shelves applications, edits tenants, opens and edits projects, invites, and changes the team.
- **Member**: the team role that can see the team's admin and the roster, and can add and update working records.
- **Intern**: the team role that can use the account and, on an open team served here, the launch form. An intern does not open the admin.
- **Operator**: the prepared platform account. The platform list of teams stays available only to this account, on `w3rd.io`.
- **Applicant**: the person named on an application. On a public niche form they are not a user yet. On a launch form they already are.
- **Contact**: the name and email kept on a project. The contact is not a user and holds no role.

### In scope

- The admin home at `/admin`, the pages nested under it, and the account page at `/account`.
- `w3rd.io`, `foid.farm`, and `tax.farm` served by this product. `w3rd.io` can manage every team. Each farm can manage that farm and the child teams its approved launch applications created. An unknown host selects no team.
- Every outbound message from W3RD Smith at `smith@W3RD.io`.
- A landing page on each farm, and a login page on all three hosts with the X button. `w3rd.io` uses the primary admin team's blurb. Each farm uses its own blurb.
- Open enrollment as its own setting. Team type stays ordinary or founded.
- A signed-in launch form on an open farm. It asks for a team name, a unique short name, and a pitch. The person's name and email come from the account.
- An email page at `/apply/email` when X returns no email, and one verification message whose link finishes the account.
- Shelving a submitted application, and approving or declining it later.
- One receipt when an application first becomes submitted, and one daily owner summary.
- The project tenant type, approval of that type into one project, and the project pages.
- A project the owner opens by hand, and a working record that names a project.
- Immediate creation of one founded, invite-only team when a launch application is approved.

### Out of scope

- Changing the public niche form on an external AHA site. That form stays spec 002, including its name and email steps, and it is still requested from `w3rd.io`.
- An Astro site for `foid.farm` or `tax.farm`.
- A tenant type that records whether a site is an apex served here or an external AHA repository. Tenant type stays the approval outcome. The farm is a team admin host. An external AHA tenant keeps its bare domain and its repository slug.
- W3RD Smith or SwampAgent acting on a repository, a constitution draft, a GitHub issue, or a pull request. That later work is described in `docs/gitbots.md`.
- Reading mail sent to `smith@W3RD.io`. This feature only sends.
- A message to the contact when a project is accepted, paused, delivered, or closed.
- A message to the owner at the moment an application is submitted. The owner summary is the daily summary.
- A join message for a launch approval. The applicant is already a user.
- A second or later repository on one project, and reading issues, pull requests, or deployments from that repository.
- Copying a tenant's site repository onto the project, or copying the project's repository onto the tenant.
- Comments, task boards, scores, ranks, badges, gigs, billing, calendars, and an in-app notification list.
- A light presentation. The admin section keeps the dark presentation the product already uses.
- Editing the contact email on the account, password sign-in, and a public form that creates an account without X.
- A directory of every user in the product.
- Backfilling a summary for an Eastern date that has already passed.
- Open enrollment on `w3rd.io`. The CRM host stays invite-only.

### Dependencies

- Spec 001 teams, roles, the working team, tenants, invitations, memberships, working records, close, and unavailable.
- Spec 002 public niche applications, member approval, founding approval through a join message, and the rule that the tenant type in force at approval is the type that is kept.
- The tenant may already store one site repository as `owner/name`. This feature uses that same shape for a project's repository and does not change the tenant's repository.

### Constraints

- The team remains the privacy boundary. A panel host shows only the team that owns that host. A refusal does not reveal another team.
- The public welcome stays at `/` on `w3rd.io` for a person who is not signed in, including the headline "CRM run by W3RD Smith".
- Sign-in stays X. A stored password is not a way to sign in.
- One user is one X account. Memberships are per team. A sign-in on one host is not a sign-in on the others.
- An admin host, a team's CRM address, and a tenant's bare domain are three different fields. An admin host must not equal the CRM host or any tenant domain. Tenant type does not say where the site is hosted.
- A child team has no admin host and no login blurb. Its owner can change its display name, short name, and CRM address. Enrollment stays invite-only. Its owners administer it on the farm that approved the launch application, and anyone who signs in on `w3rd.io` can administer it there with their other teams.
- Closing a project keeps the project. Ordinary lists omit it.
- Most tenants are external sites in other repositories. A tenant served here is the exception, and it is named by its team's admin host.

### Baseline

This document is the baseline. A change to who may open the admin, which host selects a team, who may enroll, which approval outcome a form uses, what a project stores, who receives the daily summary, or which address is the admin home is a change to this specification before it is built.

## Clarifications

### Session 2026-12-22

- Q: When someone asks to launch a team whose name is already used by another team, what should happen? → A: The team's short name must be unique. The display name need not be. The launch form asks for both. A short name already used by any team is refused on the form, and approval refuses again if it was taken later. No team is created and no suffix is added.
- Q: Whose short blurb does the sign-in page on w3rd.io show? → A: The primary admin team's blurb. A farm shows that farm's own blurb.
- Q: If the short name was taken after they applied, and approval therefore creates no team, how does that person pick a new short name? → A: The owner changes the short name in the admin before approving. The applicant does not change it after submit.
- Q: What can the owner change on a child team's settings page? → A: The display name, the short name, and the CRM address. Enrollment stays invite-only. The child team has no admin host and no login blurb.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Open the admin home (Priority: P1)

A member or an owner lands on `/admin` for the team they are working in. The pages for applications, tenants, projects, records, people, and invitations live under that home. An intern lands on `/account` and is sent back there if they open `/admin`. A guest on `w3rd.io` who opens `/` still sees the public welcome. A guest on a farm who opens `/` sees that farm's landing page.

**Why this priority**: Every later admin page hangs off this home, and the host decides which team that home belongs to.

**Independent Test**: Sign in on `w3rd.io` as an owner of one team and open `/admin`. Confirm the waiting applications, tenants, and projects of that team are listed, and another team's names are absent. Sign in as an intern and confirm `/admin` sends them to `/account` without those names. Open `/` on `w3rd.io` while signed out and confirm the public welcome, including "CRM run by W3RD Smith". Open `/` on `foid.farm` while signed out and confirm that farm's landing page.

**Acceptance Scenarios**:

1. **Given** a member or an owner working in an open team, **When** they open `/admin`, **Then** the page is that team's admin home and the menu shows that team's name and the person's role.
2. **Given** a person who is not signed in on `w3rd.io`, **When** they open `/`, **Then** the public welcome is shown, including the headline "CRM run by W3RD Smith". Opening `/admin` sends them to sign in with X.
3. **Given** a member or an owner who is signed in, **When** they open `/`, **Then** they arrive at `/admin`.
4. **Given** an intern who is signed in, **When** they open `/` or `/admin` or any page under `/admin`, **Then** they arrive at `/account` and the admin records are not shown.
5. **Given** an owner working in a team, **When** they open `/admin`, **Then** they see applications that are still submitted, applications the owner has shelved, applications approved and still waiting to join, the team's tenants and whether each has a domain, the team's projects that are still active, and invitations that are still open.
6. **Given** a member working in that team, **When** they open `/admin`, **Then** they see the same applications, tenants, and projects, and they see people. They do not see invitation management, tenant editing, project editing, team settings, or approve, decline, and shelve actions.
7. **Given** a person working in one team, **When** another team has applications, tenants, or projects, **Then** `/admin` shows none of those names.
8. **Given** the operator is working in a team on `w3rd.io`, **When** they open `/admin`, **Then** they see that team's admin home. The platform list of teams remains at `/admin/teams` and appears in the menu only for the operator.
9. **Given** a signed-in member or owner on `w3rd.io` with no open team selected, **When** they open `/admin`, **Then** they are asked to create a team or open an invitation, and no team's applications are shown.
10. **Given** a guest on `foid.farm` or `tax.farm`, **When** they open `/`, **Then** they see that team's landing page. It names that team, shows that team's login blurb, and links to `/login`. It does not show the public W3RD welcome.

---

### User Story 2 - Sign in on each host (Priority: P1)

Each of `w3rd.io`, `foid.farm`, and `tax.farm` has a login page with a short blurb and the X button. `w3rd.io` shows the primary admin team's blurb. Each farm shows its own. Signing in on a host does not sign the person in on the other hosts. After X, an invitation or a join that was already in progress finishes first. Otherwise the role is judged on the teams that host can administer. A person who is only an intern on those teams goes to `/account`. A person who is a member or an owner of any of them goes to `/admin`.

**Why this priority**: The farms are served here, so each host needs its own front door. The role on that host's team decides the next page.

**Independent Test**: Open `/login` on `w3rd.io` and confirm the primary admin team's blurb and the X button. Open `/login` on each farm and confirm that farm's blurb and the X button. Sign in as an intern and land on `/account`. Sign in as a member and land on `/admin`. Confirm a session on `foid.farm` does not open `/admin` on `tax.farm`.

**Acceptance Scenarios**:

1. **Given** a guest on `w3rd.io`, **When** they open `/login`, **Then** the page shows the primary admin team's login blurb and the X button. It does not offer a password.
2. **Given** a guest on a farm, **When** they open `/login`, **Then** the page shows that farm's login blurb and the X button. It does not offer a password.
3. **Given** a person who is only an intern on the teams this host administers, **When** X sign-in finishes and no invitation or join is in progress, **Then** they arrive at `/account`.
4. **Given** a person who is a member or an owner of a team this host administers, **When** X sign-in finishes and no invitation or join is in progress, **Then** they arrive at `/admin`.
5. **Given** a person who is already signed in, **When** they open `/login`, **Then** they arrive at `/account` or `/admin` by the same role rule.
6. **Given** a sign-in that was started from an invitation or a join message, **When** X returns, **Then** that invitation or join finishes, and the role landing does not replace it.
7. **Given** a person signed in on `foid.farm`, **When** they open `tax.farm` or `w3rd.io`, **Then** they are a guest there until they sign in on that host.
8. **Given** the owner of the primary team saves a new login blurb, **When** a guest opens `/login` on `w3rd.io`, **Then** the new blurb is shown.
9. **Given** the owner of a farm saves a new login blurb, **When** a guest opens `/` or `/login` on that farm, **Then** the new blurb is shown.

---

### User Story 3 - Update a name and switch teams (Priority: P1)

A signed-in person can change the display name on their account. The account shows the contact email and the linked X account. On `w3rd.io`, when the person belongs to more than one open team, the menu offers every one of those teams. On a farm, the menu offers the farm and the child teams that farm's approved launch applications created, and only those the person belongs to. It does not offer the other farm's teams.

**Why this priority**: Most people work on a farm. `w3rd.io` is the place that can still reach every team.

**Independent Test**: Change the display name and confirm later pages show it. Confirm the contact email is unchanged. On `w3rd.io` with two unrelated teams, switch and confirm `/admin` shows only the second team. On `foid.farm`, confirm the switch lists that farm and a child team founded there, and omits a team founded on `tax.farm`.

**Acceptance Scenarios**:

1. **Given** a signed-in person, **When** they open `/account` and save a new display name, **Then** that name replaces the previous display name on their account.
2. **Given** the account page, **When** it is shown, **Then** it shows the contact email and the linked X account. Saving the page does not change the email or the X account.
3. **Given** a person with one open team on `w3rd.io`, **When** they view the menu, **Then** the menu shows that team's name and role and offers no team switch.
4. **Given** a person with two open teams who is working in the first on `w3rd.io`, **When** they choose the second team, **Then** they are working in the second team and `/admin` shows the second team's work only. The list may include any open team they belong to.
5. **Given** a closed team or a paused team, **When** a menu lists teams, **Then** that team is not offered as a working team.
6. **Given** a person who is an intern on `foid.farm` and the owner of a child team that `foid.farm` approved, **When** they view the menu on `foid.farm`, **Then** the menu offers that farm and that child team, and does not offer a team approved on `tax.farm`. Choosing the child team shows that child's admin.
7. **Given** a person whose only role on a farm and its child teams is intern, **When** they sign in on that farm, **Then** they arrive at `/account`.
8. **Given** a person who is a member or an owner of the farm or of one of its child teams, **When** they sign in on that farm, **Then** they arrive at `/admin` for the team among those they were last working in, or for their only such team.
9. **Given** an intern on an open farm, **When** they open `/account`, **Then** the page links to `/apply` and shows the state of their launch application for that farm.

---

### User Story 4 - Enroll on an open team (Priority: P1)

Enrollment is separate from team type. A team is ordinary or founded, and it is invite-only or open. `foid.farm` and `tax.farm` are open. A person who signs in with X on an open farm becomes an intern when they do not already have a role there. A member or an owner is not demoted. `w3rd.io` is invite-only and does not enroll a stranger. A team launched from a farm starts founded and invite-only.

**Why this priority**: The farms exist so a person with an X account can join as an intern and then apply.

**Independent Test**: On `foid.farm`, sign in with an X account that has an email and no role on that team. Confirm one user and one intern role exist, and a second sign-in does not add a second role. On `w3rd.io`, sign in with an unknown X account and confirm no user is created.

**Acceptance Scenarios**:

1. **Given** an open team whose admin host is `foid.farm` or `tax.farm`, **When** a person with no role there finishes X sign-in and X provides an email, **Then** a user is created when none exists for that X account, the email is stored, the intern role is added, and they arrive at `/account`.
2. **Given** that person already has a member or owner role on that team, **When** they sign in on the farm, **Then** the role stays as it is and they arrive at `/admin`.
3. **Given** the same X account signs in again, **When** the intern role is already there, **Then** no second user and no second role are created.
4. **Given** a team that is paused or closed, **When** a person with no role signs in on its admin host, **Then** no intern role is added.
5. **Given** `w3rd.io`, **When** an X account with no invitation, no join, and no existing user signs in, **Then** no user is created and the login page is shown again.
6. **Given** an X sign-in on an open farm that returns no email, **When** the sign-in finishes, **Then** no user and no intern role are created yet and the person arrives at `/apply/email`.
7. **Given** `/apply/email` on an open farm, **When** the person submits an email address, **Then** one verification message is sent to that address and no user exists until the link is opened.
8. **Given** that verification link is opened in time, **When** the X sign-in from this attempt is still available, **Then** the link creates the user with that email and that X account, adds the intern role when they have no role, and sends them to `/account`.
9. **Given** that verification link is opened after the X sign-in is no longer available, **When** the person completes X and it is the same X account, **Then** the account is created with the verified email. A different X account does not receive the email.
10. **Given** the email already belongs to a user with a different X account, **When** the person submits it or opens the link, **Then** no account is attached and no intern role is added.
11. **Given** a verification link that was already used or has expired, **When** it is opened, **Then** it does not create a second user. The person can submit the email again from `/apply/email`.
12. **Given** `/apply` or `/apply/email` on `w3rd.io`, **When** a guest or a signed-in person opens it, **Then** the product refuses and sends no verification message.

---

### User Story 5 - Apply to launch a team (Priority: P1)

A signed-in person on `foid.farm` or `tax.farm` can apply to launch a team. The form asks for the team name, a short name, and a short pitch. The short name must be unique across teams. The display name may match another team. It does not ask for the person's name or email. Those are copied from the account. The launch tenant has no public bare domain, so the public niche form on `w3rd.io` is not a second door. Approval creates one founded, invite-only team and makes that person its owner. They keep the intern role on the farm. The new team has no site of its own. Its owners administer it on the farm that approved it, and it can also be managed on `w3rd.io` with every other team.

**Why this priority**: This is why the farms are served here. The applicant is already a user, so approval does not send a join message.

**Independent Test**: Sign in on `foid.farm` as an intern, submit a team name, a free short name, and a pitch, and confirm one submitted application stores the account's name and email. Submit the same display name with a short name another team already uses and confirm nothing is stored. Approve a free short name and confirm one new invite-only team exists, the applicant owns it, the farm role is still intern, and no join message was sent. Confirm `https://w3rd.io/forms/foid.farm` does not show a form.

**Acceptance Scenarios**:

1. **Given** a signed-in intern, member, or owner on an open farm, **When** they open `/apply`, **Then** the form asks for a team name, a short name, and a pitch, and does not ask for the person's name or email.
2. **Given** a guest, **When** they open `/apply` on a farm, **Then** they arrive at `/login`.
3. **Given** a completed launch form, **When** it is submitted, **Then** one application is stored for that farm's launch tenant, the person's name and email are copied from the account, the team name, short name, and pitch are stored, and the application is submitted.
4. **Given** a short name already used by any team, **When** the person submits `/apply`, **Then** the form refuses that short name and stores nothing. A display name already used by another team is allowed when the short name is free.
5. **Given** a launch application that is still submitted or shelved, **When** that person submits `/apply` again on the same farm, **Then** nothing new is stored.
6. **Given** a waiting launch application on `foid.farm`, **When** the same person submits one on `tax.farm`, **Then** the second farm stores its own application.
7. **Given** a submitted or shelved launch application whose short name is still free, **When** the owner approves it, **Then** one founded team is created with the submitted name and short name, enrollment is invite-only, the applicant is its owner, the application records founding and the approving owner and the time, and the application is joined. No join message is sent. The applicant remains an intern on the farm.
8. **Given** a submitted or shelved launch application, **When** the owner sets a different free short name and then approves it, **Then** the team is created with that short name and the submitted display name. The applicant cannot change the short name after submit.
9. **Given** a submitted launch application whose short name is taken, **When** the owner approves it without choosing a free short name, **Then** approval refuses, no team is created, and the application stays submitted. No suffix is added.
10. **Given** that new team, **When** the owner looks for its own site, **Then** it has none. On the farm that approved it, the owner can switch to that child team and administer it. On `w3rd.io`, the same owner can administer it among every team they belong to. On the other farm, it is not offered. From that child team's settings, the owner can change its display name, short name, and CRM address. Enrollment stays invite-only. It has no login blurb, and it cannot gain an admin host.
11. **Given** the same person and the same farm already produced a team, **When** a later approval of another application would create a second team, **Then** the first team stands and a second team is not created.
12. **Given** a launch application, **When** the owner declines it, **Then** the decision stores that owner and the time, no team is created, and no message is sent. That person may submit a new launch application on that farm.
13. **Given** the launch tenant, **When** a visitor requests its public niche form on `w3rd.io`, **Then** the form is not shown.
14. **Given** a member or an intern, **When** they try to approve a launch application or change its short name, **Then** the product refuses.

---

### User Story 6 - Shelve an application (Priority: P2)

The owner can shelve a submitted application from its page. A shelved application stays stored, sends no join message, and still stops a new application for that same person or email on that tenant. The owner can later approve or decline it. A public niche form keeps the sentence it already uses for a submitted application.

**Why this priority**: The daily summary asks the owner to approve or shelve. Shelve has to be a real decision before that summary is useful.

**Independent Test**: Shelve a submitted niche application and confirm no account is created and a second public submission for that email and tenant stores nothing. Shelve a launch application and confirm `/apply` stores nothing further. Approve a shelved member-type niche application and confirm the join message is then sent.

**Acceptance Scenarios**:

1. **Given** a submitted application, **When** the owner shelves it, **Then** the application is shelved, the owner and the time are stored, no join message is sent, and no account is created.
2. **Given** a shelved public application, **When** that email submits the niche form again for that tenant, **Then** nothing is stored and the form shows "This application has already been submitted and is in the approval process."
3. **Given** a shelved launch application, **When** that person opens `/apply` again, **Then** nothing new is stored.
4. **Given** a shelved application on a member-type or founding-type tenant that uses the public niche form, **When** the owner approves it, **Then** spec 002's approval for that type runs, including the join message.
5. **Given** a shelved launch application, **When** the owner approves it, **Then** Story 5's launch approval runs.
6. **Given** a shelved application, **When** the owner declines it, **Then** the decision stores that owner and the time and no join message is sent. A public email may apply again. A launch applicant may apply again.
7. **Given** a started application, **When** someone tries to shelve, approve, or decline it, **Then** the application stays started.
8. **Given** a member or an intern, **When** they try to shelve, **Then** the product refuses. A member can still see the application. An intern is sent to `/account`.
9. **Given** an owner working in another team, **When** they try to shelve an application, **Then** the product refuses without showing that application's details.

---

### User Story 7 - Receive a receipt and a daily owner summary (Priority: P2)

The applicant receives one message when the application first becomes submitted. The message names the tenant they applied to and says the application was received and is in review. It does not link into the admin and does not ask them to sign in. At 4:20pm Eastern local time, every current owner of an open team that still has applications waiting from the previous 24 hours receives one summary. Each link opens that application's admin page on the team's admin host, or on `w3rd.io` when the team has no admin host.

**Why this priority**: The applicant needs to know the application arrived, and the owner needs one daily list rather than a message for every submission.

**Independent Test**: Submit one niche application and one launch application. Confirm each email receives one receipt naming that tenant, and that the message is from W3RD Smith at `smith@W3RD.io`. At 4:20pm Eastern, confirm each owner receives one summary from that same address. Confirm a link for a farm or for a child team of that farm opens on the farm, and a link for any other team opens on `w3rd.io`.

**Acceptance Scenarios**:

1. **Given** an application that first becomes submitted, **When** it is saved, **Then** one receipt goes to the application email. The receipt names that tenant's display name and says the application was received and is in review. It names no team, offers no admin link, and offers no sign-in.
2. **Given** an application that is already submitted, **When** it is posted again, **Then** no second receipt is sent.
3. **Given** a started application that is saved and not submitted, **When** the day continues, **Then** no receipt is sent for it.
4. **Given** an open team with at least one application that became submitted in the previous 24 hours and is still submitted at send time, **When** 4:20pm Eastern local time is reached, **Then** every current owner of that team receives one summary. A member and an intern do not receive it.
5. **Given** that summary, **When** an owner reads it, **Then** the applications are grouped by tenant and each one shows the applicant name, email, the launch team name, short name, and pitch when it is a launch application, the specialty, objective, timeline, stage, budget, and brief when it is a niche application, the submitted time, and a link to that application's page.
6. **Given** an owner who is not signed in, **When** they open a link in the summary, **Then** they sign in with X on the farm when the team is that farm or one of its child teams, or on `w3rd.io` for any other team, and arrive on that application, working in that team.
7. **Given** an owner who is working in a different team on `w3rd.io` and already belongs to the application's team, **When** they open the link, **Then** that team's application is shown and that team is the one they are working in.
8. **Given** a person who does not belong to the application's team, **When** they open the link, **Then** the product refuses without showing the application or the team.
9. **Given** an application in that window that is already shelved, approved, declined, accepted, or joined at send time, **When** the summary is sent, **Then** that application is omitted.
10. **Given** an open team with no application still waiting from that window, **When** 4:20pm Eastern passes, **Then** that team receives no summary.
11. **Given** the summary for an Eastern date was already sent, **When** the summary runs again on that same Eastern date, **Then** it is not sent again. A later Eastern date can send its own summary. A missed earlier date is not sent later.
12. **Given** the summary runs before 4:20pm Eastern on that date, **When** it runs, **Then** it sends nothing for that date.
13. **Given** a team that is paused or closed at send time, **When** the summary runs, **Then** that team receives no summary.

---

### User Story 8 - Approve an application as a project (Priority: P1)

Some external forms accept an application as work for the team. The owner marks that tenant's type as project, the same way they mark a tenant as member or founding. Approval creates one project and marks the application accepted. It does not create a user, add a role, send a join message, or create a team. Member approval and public founding approval stay as spec 002 defines them. A launch application follows Story 5, not this story.

**Why this priority**: This is the reserved third outcome for a public niche form. It must stay distinct from launching a team.

**Independent Test**: Set an external tenant's type to project, submit a niche application, and approve it. Confirm one project exists, the application is accepted, the applicant has no account from this approval, and no team was created. Approve a launch application and confirm that path creates a team and no project.

**Acceptance Scenarios**:

1. **Given** a tenant, **When** the owner sets its type to project, **Then** that type is what a later approval of a new niche application on that tenant will follow.
2. **Given** a submitted or shelved niche application whose tenant type at approval is project, **When** the owner approves it, **Then** one project is created for that team, the application stores the type project, the approving owner, and the time, and the application is accepted.
3. **Given** that approval, **When** it completes, **Then** no user is created, no role is added, no join message is sent, and no team is created. The contact on the project is not a person on the team.
4. **Given** a submitted niche application whose tenant type at approval is member, **When** the owner approves it, **Then** spec 002's member join is used and no project is created.
5. **Given** a submitted niche application whose tenant type at approval is founding, **When** the owner approves it, **Then** spec 002's founding join is used and no project is created.
6. **Given** an accepted project application, **When** that email submits the niche form again for that tenant, **Then** a new application may be started. The accepted application and its project stay as they are.
7. **Given** the owner changes the tenant type after an application was approved, **When** a later reader opens that application, **Then** the stored type from approval still explains the outcome. The change affects only applications approved after it.
8. **Given** a member or an intern, **When** they try to approve a project-type application, **Then** the product refuses.
9. **Given** two owners approve the same project-type application, **When** the second approval arrives, **Then** the first approval stands and a second project is not created.

### Approval outcomes

| Form | Tenant type at approval | What approval creates | What the applicant becomes | Application afterward |
| --- | --- | --- | --- | --- |
| Public niche | Member | A join message, then a member role when the person finishes with X | A user with the member role on that team | Approved, then joined |
| Public niche | Founding | A join message, then one new team when the person finishes with X | A user who owns that new team | Approved, then joined |
| Public niche | Project | One project on the existing team | A contact on that project. No user and no role | Accepted |
| Launch, on a farm | Founding | One founded, invite-only team now | The signed-in user becomes that team's owner and keeps the farm role | Joined |

---

### User Story 9 - Keep a project (Priority: P2)

The owner can open a project that did not come from a form, and can edit a project that did. The project keeps the contact, one repository, a description, a project constitution, and the MVP requirements. The owner can pause it, mark it delivered, or close it. A member of the working team can view it. A working record can name the project.

**Why this priority**: Project approval creates the record. The team still needs a place to keep the engagement, including work that never came through a form.

**Independent Test**: Open a project by hand with a pasted GitHub address and confirm the stored repository is `owner/name`. Edit the constitution and the MVP requirements. Mark it delivered, close it, and confirm it stays stored and leaves the ordinary list. Confirm a member can read it and an intern is sent to `/account`.

**Acceptance Scenarios**:

1. **Given** an owner working in a team, **When** they open a project by hand, **Then** the project belongs to that team, its type is external, and it has no application. The tenant is optional.
2. **Given** a project created from a niche application, **When** it is first saved, **Then** the name starts as the applicant's name, the contact name and contact email start as the application's name and email, the description starts as the brief, and the repository, project constitution, and MVP requirements start empty. The project remembers that application and that tenant.
3. **Given** an owner, **When** they edit the project, **Then** they can change the name, short name, contact name, contact email, repository, description, project constitution, MVP requirements, the one target date, and the status.
4. **Given** a repository entered as `drewroberts/website` or as `https://github.com/drewroberts/website`, **When** it is saved, **Then** the stored value is `drewroberts/website`. An empty repository stays empty.
5. **Given** a tenant that has its own site repository, **When** a project is created from that tenant's application, **Then** the project's repository stays empty until the owner sets it. The tenant's repository is unchanged. The project page shows the two repositories as separate facts when both are set.
6. **Given** an owner, **When** they mark an active project paused, **Then** it stays on the team and is not delivered. **When** they mark it delivered, **Then** the delivered time is stored. **When** they return it to active, **Then** the delivered time is cleared.
7. **Given** an owner, **When** they close a project, **Then** the project stays stored and ordinary lists omit it.
8. **Given** a member, **When** they open the project, **Then** they can read it. **When** they try to change, deliver, or close it, **Then** the product refuses.
9. **Given** an intern, **When** they open the project's address, **Then** they arrive at `/account`.
10. **Given** a person working in another team, **When** they open the project's address, **Then** the product refuses without showing the contact, the constitution, or the repository.
11. **Given** an owner or a member, **When** they keep a working record and name a project on that team, **Then** the record belongs to the team and names that project. An intern cannot open the record.
12. **Given** a short name already used by a project on that team, **When** the owner saves another project with that short name, **Then** the save is refused and the first project is unchanged.

---

### Edge Cases

- A person with no role on the application's team opens a summary link. The product refuses without the application's name or the team's name.
- The owner who was removed from the team opens a summary link from an earlier day. The product refuses without confirming the team.
- Two owners belong to the team. Both receive the summary. Approving or shelving is still one decision, and the first decision stands.
- The summary time is 4:20pm US Eastern local time, including the summer hour. It is the same clock for every team. A run before 4:20pm Eastern sends nothing. Saturday and Sunday are included.
- An application submitted at 4:19pm Eastern is in that day's summary when it is still waiting. An application submitted at 4:20pm Eastern or 4:21pm Eastern waits for the next day's summary.
- A project-type approval and a launch approval on the same day do not interfere. Each follows its own form and the tenant type stored at approval.
- The same person can hold an intern role on both farms and an owner role on a team they launched. Each farm sign-in uses the role on that farm.
- A closed project is omitted from ordinary lists and from the admin home. Its working records stay.
- The operator's platform list remains `/admin/teams`. Opening `/admin` does not replace that list, and opening `/admin/teams` does not become the working team's settings. Those settings are `/admin/team`.
- A pasted repository with an extra path, a query, or a host other than GitHub is refused and is not stored.
- The project constitution is the rules of that engagement. It is a different document from this product's constitution.
- An unknown host, and a host that is only a team's CRM address or a tenant's public domain, selects no team and does not confirm that a team exists.
- A child team of `foid.farm` is opened on `tax.farm`. The product does not offer that team and does not confirm it. The same person can open it on `foid.farm` and on `w3rd.io`.
- The owner of a child team tries to turn enrollment open, add a login blurb, or set an admin host. The product refuses. The display name, short name, and CRM address can still be changed. A short name already used by another team is refused.
- Two launch applications use the same team name and different short names. Both can be approved. Two applications that ask for the same short name cannot both create a team. The owner of the later one can set a free short name and then approve. Approving the taken short name creates nothing. The applicant cannot edit the short name after submit.
- `www` in front of an admin host is not a second admin host. The product answers the bare host.
- A verification link does not enroll anyone on an invite-only team.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The admin home MUST be `/admin` for the team the person is working in. A signed-in member or owner who opens `/` MUST arrive at `/admin`. A signed-in intern who opens `/` or `/admin` MUST arrive at `/account`. A guest on `w3rd.io` MUST still see the public welcome at `/`, including the headline "CRM run by W3RD Smith".
- **FR-002**: `/admin` MUST list, for the working team, submitted applications that are still waiting, shelved applications, approved applications still waiting to join, active projects, and tenants with or without a domain. An owner MUST also see open invitations. Another team's records MUST NOT appear. An intern MUST NOT see this page.
- **FR-003**: The menu for a member or an owner MUST offer Admin, Applications, Tenants, Projects, and Records. It MUST offer People to members and owners. It MUST offer Invitations and team settings to owners. It MUST offer account to every signed-in person. It MUST offer tenant approval only to an owner of the admin team, on `w3rd.io`. It MUST offer the platform team list only to the operator, at `/admin/teams` on `w3rd.io`.
- **FR-004**: On `w3rd.io` the menu MUST show the working team's name and the person's role, and it MUST offer a switch among every open team that person belongs to when there is more than one. On a farm the menu MUST offer only that farm and the open child teams created by that farm's approved launch applications, and only those the person belongs to. A team created on the other farm MUST NOT appear. Closed teams and paused teams MUST stay out of every switch. A person who is only an intern on the teams that host administers MUST land on `/account`. A member or an owner of any of those teams MUST land on `/admin`.
- **FR-005**: `/account` MUST let the signed-in person change their display name and MUST show the contact email and the linked X account. The contact email and the X account MUST stay as they are. On an open farm it MUST link an intern, a member, and an owner to `/apply` and show that person's launch application for that farm.
- **FR-006**: `w3rd.io` MUST be the CRM host and MUST be able to manage every team a signed-in person belongs to. `foid.farm` and `tax.farm` are the farm admin hosts. Each farm MUST be able to administer its own team and the child teams created when that farm approves a launch application, and MUST NOT administer any other team. A child team MUST NOT have an admin host of its own. A team's CRM address MUST NOT select a team. A tenant's bare domain MUST NOT select a team. Any other host MUST select no team and MUST NOT confirm that a team exists. Most people use a farm and are not required to sign in on `w3rd.io`.
- **FR-007**: A guest on `foid.farm` or `tax.farm` who opens `/` MUST see that farm's landing page, including the farm's name, its login blurb, and a link to `/login`. `/login` on a farm MUST show that farm's login blurb and the X button. `/login` on `w3rd.io` MUST show the primary admin team's login blurb and the X button. Each blurb is stored on that team.
- **FR-008**: After X sign-in, an invitation or a join already in progress MUST finish first. Otherwise an intern on the team this host serves MUST arrive at `/account`, and a member or an owner MUST arrive at `/admin`. On `w3rd.io` the role is the role on the working team. A sign-in on one host MUST NOT sign the person in on another host.
- **FR-009**: Team type MUST remain ordinary or founded. Enrollment MUST be invite-only or open, independent of team type. `foid.farm` and `tax.farm` MUST be open. `w3rd.io` MUST stay invite-only. A team created from a launch application MUST be founded and invite-only.
- **FR-010**: On an open farm, X sign-in that includes an email MUST create the user when that X account is new, MUST store that email, and MUST add the intern role when the person has no role on that team. It MUST NOT replace a member or owner role. A second sign-in MUST NOT create a second user or a second role. A paused or closed team MUST NOT gain a new intern. `w3rd.io` MUST NOT create a user for an X account that has no invitation, no join, and no existing user.
- **FR-011**: When X sign-in on an open farm returns no email, the person MUST arrive at `/apply/email` and no user MUST be created yet. Submitting an email there MUST send one verification message to that address. The link MUST be single-use and MUST expire 24 hours after it is sent. Opening a live link MUST create the user with that email and the X account from the attempt, adding the intern role when they have none, and MUST then send them to `/account`. When that X sign-in is gone, the link MUST start X sign-in and MUST create the account only for the same X account. An email already held by a different X account MUST NOT be taken. `/apply` and `/apply/email` on `w3rd.io` MUST refuse and MUST send no message.
- **FR-012**: `/apply` on an open farm MUST be available to a signed-in intern, member, or owner of that team. A guest MUST arrive at `/login`. The form MUST ask for a team name, a short name, and a pitch, and MUST NOT ask for the person's name or email. The stored application MUST copy the person's name and email from the account and MUST store the team name, short name, and pitch. A display name already used by another team MUST be allowed. A short name already used by any team MUST be refused and MUST NOT be stored.
- **FR-013**: A launch tenant MUST belong to the farm's team, MUST be the founding type, and MUST have no public bare domain. The public niche form MUST NOT answer for it. One person MUST have at most one submitted or shelved launch application on that farm. The other farm is a separate application.
- **FR-014**: The owner MUST be able to replace the short name on a submitted or shelved launch application before approving it. The replacement MUST be unique across teams or the change is refused. The applicant MUST NOT change the short name after submit. Approving a submitted or shelved launch application whose short name is free MUST create one founded, invite-only team with the submitted display name and the short name then stored, MUST make the applicant its owner, MUST leave their farm role in place, MUST mark the application joined, and MUST store the approving owner and the time. It MUST NOT send a join message and MUST NOT add a suffix on its own. If the stored short name is taken, approval MUST refuse and MUST leave the application submitted. The same person and the same farm MUST NOT produce a second team. The new team MUST have no admin host and MUST be administered on the farm that approved it and on `w3rd.io`. Decline MUST store the owner and the time, MUST create no team, and MUST send no message.
- **FR-015**: The owner MUST be able to shelve a submitted application from that application's page. Shelving MUST store the owner and the time, MUST send no join message, and MUST create no account. A shelved public application MUST keep that email from starting another niche application on that tenant, and the public form MUST show "This application has already been submitted and is in the approval process." A shelved launch application MUST keep that person from starting another launch application on that farm.
- **FR-016**: The owner MUST be able to approve or decline a shelved application. Decline of a public application MUST allow that email to apply again. Approve of a public application MUST follow the tenant type in force at that approval. A started application MUST NOT be shelved, approved, or declined.
- **FR-017**: The application list MUST be openable as the full list, the waiting list, the shelved list, and the decided list. Waiting means submitted. Shelved means shelved. Decided means approved, declined, accepted, or joined.
- **FR-018**: The first time an application becomes submitted, one receipt MUST be sent to the application email. The receipt MUST name that tenant's display name and MUST say the application was received and is in review. It MUST NOT include an admin link, a sign-in link, or a team name. A later post, a shelve, a decline, and a project acceptance MUST NOT send another receipt.
- **FR-019**: At 4:20pm US Eastern local time, including the summer hour, every current owner of an open team MUST receive one summary when that team has at least one application that became submitted in the previous 24 hours and is still submitted. The window starts at 4:20pm Eastern on the previous date and includes every submission from that moment until, but not including, 4:20pm Eastern on this date. Members, interns, and applicants MUST NOT receive the summary.
- **FR-020**: The summary MUST group those applications by tenant and MUST include the applicant name, email, the answers that form collected, the submitted time, and a link to that application's page. Applications that are shelved, approved, declined, accepted, or joined by send time MUST be omitted. A team with nothing still waiting MUST receive no summary. A link for a farm or for a child team of that farm MUST open on that farm and select that team. A link for any other team MUST open on `w3rd.io`.
- **FR-021**: Opening a summary link MUST sign the person in with X when they are not signed in, MUST select the application's team when they belong to it, and MUST show that application. Approve and shelve happen on that page. A person who does not belong to the team MUST be refused without the application's details or the team's name.
- **FR-022**: A team MUST be summarized once for an Eastern date. A run before 4:20pm Eastern MUST send nothing for that date. A later run on the same Eastern date MUST send the summary if it has not been sent. A missed earlier date MUST NOT be sent later. A paused or closed team MUST NOT receive that day's summary.
- **FR-023**: The owner MUST be able to set a niche tenant's type to project. Approval of a submitted or shelved niche application MUST follow the tenant type in force at approval and MUST store that type on the application. A launch application MUST follow FR-014 even though its tenant type is founding.
- **FR-024**: Project approval of a niche application MUST create one project on the application's team, MUST mark the application accepted, and MUST store the approving owner and the time. It MUST NOT create a user, add a role, send a join message, or create a team. A second approval of the same application MUST NOT create a second project.
- **FR-025**: Public member approval and public founding approval MUST remain the spec 002 outcomes and MUST NOT create a project. A later change to the tenant type MUST affect only applications approved after the change.
- **FR-026**: After a niche application is accepted as a project, that email MUST be allowed to start a new niche application for that tenant. The accepted application and its project MUST stay.
- **FR-027**: A project MUST belong to one team. Its type in this feature MUST be external. It MUST have a name and a short name unique on that team. It MUST be active, paused, or delivered. It MAY name one tenant and one application. One application MUST produce at most one project.
- **FR-028**: An external project MUST store a contact name and a contact email. Those values MUST NOT create a user or a role. A project created from a niche application MUST start with the applicant's name and email and with the brief as its description.
- **FR-029**: A project MAY store one repository as `owner/name`, such as `drewroberts/website`. A pasted `https://github.com/drewroberts/website` MUST be stored as that slug. The project's repository and the tenant's site repository MUST stay independent.
- **FR-030**: A project MUST store a description, a project constitution, and MVP requirements as text the owner can edit. It MAY store one target date. It MUST store when it was opened and, when delivered, when it was delivered.
- **FR-031**: The owner MUST be able to open a project with no application, edit a project, pause it, mark it delivered, return it to active, and close it. Closing MUST keep the project and MUST omit it from ordinary lists. A member MUST be able to view an open project of the working team and MUST NOT be able to change it. An intern MUST NOT open it.
- **FR-032**: A working record MAY name one project of its team. Viewing and editing that record MUST follow spec 001 for members and owners. An intern MUST NOT open the admin record.
- **FR-033**: The owner of a farm MUST be able to set that farm's enrollment and its login blurb from `/admin/team`. The owner of the primary team MUST be able to set that team's login blurb from `/admin/team` on `w3rd.io`. The owner of a launched child team MUST be able to change its display name, its short name, and its CRM address from `/admin/team` while working in that child team, on the farm that created it or on `w3rd.io`. That short name MUST stay unique across teams. Enrollment for a child team MUST stay invite-only. A child team MUST NOT gain an admin host or a login blurb. An admin host MUST be one bare hostname, unique across the product, and different from the CRM host, from every tenant domain, and from every other admin host. A name that starts with `www`, or that includes a scheme or a path, MUST be refused. `foid.farm` and `tax.farm` are prepared as those hosts.
- **FR-034**: The addresses a person opens MUST be:

| Place | Address | Who can open it |
| --- | --- | --- |
| Public welcome | `/` on `w3rd.io` | A guest. A member or owner goes to `/admin`. An intern goes to `/account`. |
| Farm landing | `/` on `foid.farm` or `tax.farm` | A guest. A signed-in person goes to `/admin` or `/account` by role. |
| Login | `/login` | A guest on each of the three hosts. A signed-in person goes to `/admin` or `/account` by role. |
| Account | `/account` | The signed-in person. |
| Launch form | `/apply` | A signed-in person on an open farm. A guest goes to `/login`. |
| Email verification | `/apply/email` | A person on an open farm whose X sign-in returned no email. |
| Admin home | `/admin` | A member or an owner, for the team they are working in. An intern goes to `/account`. |
| Applications | `/admin/applications` and `/admin/applications/{application}` | A member or an owner. The waiting, shelved, and decided lists are views of the list. |
| Tenants | `/admin/tenants` and `/admin/tenants/{tenant}` | A member or an owner. Editing stays with the owner. |
| Projects | `/admin/projects`, `/admin/projects/create`, `/admin/projects/{project}`, and `/admin/projects/{project}/edit` | A member or an owner may view the list and an open project. Create and edit stay with the owner. |
| Records | `/admin/team-records` and `/admin/team-records/{record}` | A member or an owner may view. Adding and editing stay with the member and the owner. |
| People | `/admin/memberships` | Members and owners. |
| Invitations | `/admin/invitations` | Owners. The link in an invitation message still opens the invitation itself so a person who is not yet a member can accept it. |
| Working team | `/admin/team` | The owner of the team they are working in. |
| Teams | `/teams` and `/teams/{team}` | The existing team pages on `w3rd.io` for a person who is creating a team or accepting the teams they belong to. |
| Approve a tenant | `/admin/tenant-approvals/create` | An owner of the admin team, on `w3rd.io`. |
| Platform teams | `/admin/teams` | The operator, on `w3rd.io`. |

- **FR-035**: Every message this product sends MUST use the from name W3RD Smith and the address `smith@W3RD.io`. That includes the receipt, the verification message, the owner summary, a join message, and an invitation. This feature MUST NOT create a user for that address and MUST NOT read replies sent to it.

### Key Entities

- **Admin home**: The signed-in page at `/admin` for one working team. Members and owners use it. Interns do not. It is not the operator's platform list.
- **Account**: The signed-in person's display name, contact email, and linked X account. This feature changes only the display name.
- **Admin host**: The bare hostname of a farm. `foid.farm` and `tax.farm` are the two. Each one administers that farm and the child teams that farm's approved launch applications created. It is not the team's CRM address and it is not a tenant's public domain. A child team has no admin host.
- **Login blurb**: The short text stored on a team. `w3rd.io` shows the primary admin team's blurb on `/login`. A farm shows its own blurb on `/` and on `/login`.
- **Enrollment**: Invite-only or open. Independent of team type. Open enrollment on a farm adds the intern role at sign-in. A launched team starts invite-only.
- **Application**: The spec 002 application, with the added outcomes and the launch form. Shelved means the owner parked a submitted application. Accepted means a project approval finished it. Joined on a launch application means the team was created. The type stored at approval is member, founding, or project. A launch application also stores the requested team name, the requested short name, and the pitch, and the user who submitted it. The short name must be unique across teams. The display name may be shared. A public niche application still has no user until a join creates one.
- **Launch tenant**: The founding tenant on a farm through which signed-in people ask to launch a team. It has no public bare domain.
- **Project**: External work kept for one team. It has a name, a short name unique on that team, a type of external, and a status of active, paused, or delivered. It may name one tenant and one source application. It stores the contact name, the contact email, an optional repository as `owner/name`, a description, a project constitution, the MVP requirements, an optional target date, the time it was opened, the time it was delivered, and the person who opened it. Closing it keeps it and removes it from ordinary lists. The contact is not a user.
- **Receipt**: One message to the application email when the application first becomes submitted. It names the tenant's display name and says the application was received and is in review.
- **Verification message**: One message to an email address entered at `/apply/email`. Its link finishes creating the user from the X sign-in that returned no email.
- **Owner summary**: One daily message to each current owner of an open team that still has waiting applications from the previous 24 hours ending at 4:20pm Eastern local time. A farm or its child team links to that farm. Any other team links to `w3rd.io`. The message is from W3RD Smith at `smith@W3RD.io`, as is every other message.
- **Working record**: The spec 001 record. It may also name one project of its team. Members and owners open it under `/admin`. Interns do not.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A member or an owner can open `/admin` and see only the working team's waiting applications, shelved applications, tenants, and active projects on the first screen. An intern who opens `/admin` arrives at `/account` without those records.
- **SC-002**: A guest can open `/` on `w3rd.io` and read the public welcome, including "CRM run by W3RD Smith". A guest can open `/` on `foid.farm` and on `tax.farm` and read that farm's landing page.
- **SC-003**: A guest can open `/login` on `w3rd.io` and see the primary admin team's blurb and the X button. A guest can open `/login` on each farm and see that farm's blurb and the X button. A sign-in on one host leaves the person signed out on the other two.
- **SC-004**: A new X sign-in on an open farm creates one user and one intern role. A repeated sign-in creates neither a second user nor a second role. An unknown X sign-in on `w3rd.io` creates no user.
- **SC-005**: An X sign-in on a farm that returns no email creates no user until the person opens the verification link from `/apply/email`. After that link, exactly one user exists with that email and that X account.
- **SC-006**: A signed-in person can submit one launch application on a farm, and approval of it creates exactly one founded invite-only team, makes that person its owner, leaves the farm role in place, and sends no join message. That owner can administer the new team on the farm that approved it and on `w3rd.io`, and cannot administer it on the other farm.
- **SC-007**: An owner can shelve a submitted application and later approve or decline it from that application's page, and the applicant receives no message from the shelve itself.
- **SC-008**: An applicant receives exactly one receipt when the application first becomes submitted, and receives none for a repeated submit.
- **SC-009**: On a day with waiting applications, each current owner of that open team receives one summary after 4:20pm Eastern local time. On a day with nothing waiting, they receive none. A second preparation of the same day's summary sends nothing further.
- **SC-010**: Approving one project-type niche application creates exactly one project and adds no user, no role, and no team. Approving one member-type niche application still follows the member join and creates no project.
- **SC-011**: An owner can open a project by hand, store `drewroberts/website` from either the slug or the GitHub address, edit the project constitution and the MVP requirements, mark it delivered, and close it while the closed project remains on record.
- **SC-012**: A person working in another team cannot see a project's contact, constitution, or repository, and cannot see another team's admin home. A host that is not `w3rd.io`, `foid.farm`, or `tax.farm` shows no team.
- **SC-013**: Every receipt, verification message, owner summary, join message, and invitation shows the from name W3RD Smith and the address `smith@W3RD.io`.

## Assumptions

- The CRM host is `w3rd.io`. It can manage every team. The farm hosts are `foid.farm` and `tax.farm`. Each farm manages itself and the child teams its approved launch applications created. Most people use a farm and do not sign in on `w3rd.io`.
- A farm landing page uses the farm's display name and the same login blurb as that farm's `/login`. It is not a second piece of copy. The sign-in page on `w3rd.io` uses the primary admin team's login blurb.
- The verification link lasts 24 hours and works once. The sentence is "Confirm {email} to finish your account for {team display name}."
- The receipt sentence is "We received your application to {tenant display name}. It is in review."
- "4:20pm est" means 4:20pm Eastern local time, including the summer hour. The previous 24 hours end at that moment. A submission at exactly 4:20pm waits for the next day.
- The summary is the owner's review list. Approve and shelve are actions on the application page after the owner is signed in with X.
- A project form is a niche tenant whose type is project. The owner does not choose a different outcome on a single application.
- A launch form is the founding tenant on an open farm. Approval creates the team immediately because the applicant is already signed in.
- The first project type is external. A later specification may add another type. This feature does not add one.
- An external project's contact name and contact email are required. They are copied from the niche application when the project comes from one, and the owner can edit them afterward.
- A project opened by hand is in this feature. It has no application. Its tenant is optional.
- Accepting a project sends the contact no further message. The receipt, when the application was submitted, is the message the applicant already has.
- The tenant's site repository and the project's repository are separate. This feature does not manage the codebase beyond storing the one slug.
- The admin section uses the dark presentation the product already has. A light presentation is not part of this feature.
- Invitation, join, and summary links for a farm or for a child team of that farm use the farm host. Links for every other team use `w3rd.io`.
- Every message is sent as W3RD Smith `<smith@W3RD.io>`. That address is the product's correspondence address. It is not a user in this feature, and replies to it are not read here.
- Tenant type stays member, founding, or project. It is the approval outcome. It does not mark an apex served by this product or an external AHA repository. A farm is a team admin host. An external AHA tenant has a bare domain and may store one repository slug. A launch tenant has no public domain.
- An email address returned by X is trusted. Only a missing email is verified through `/apply/email`.
- Spec 001 and spec 002 stay in force for every behavior this specification does not change. Where this specification names a host, an enrollment rule, an intern's admin access, a launch form, or a project approval, this specification is the later one.
