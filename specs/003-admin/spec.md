# Feature Specification: Admin

**Feature Branch**: `003-admin`

**Created**: 2026-12-15

**Amended**: 2026-12-23

**Status**: Accepted

**Input**: User description: "Signed-in admin at /admin, with applications, tenants, projects, records, people, and invitations nested there. Account stays at /account. w3rd.io is the CRM. foid.farm and fee.farm are open-enrollment teams served by this product, with a landing page, a login page, and a signed-in launch form. Most other tenants stay external AHA sites. Approving a project-type application creates a project. Approving a launch application creates a team."

## Project scope

This is the scope baseline for the admin section, the hosts this product serves, open enrollment, the launch form, and the project outcome that specs 001 and 002 reserved. Spec 001 remains the tenancy baseline. Spec 002 remains the baseline for the public niche form on an external site. This specification amends those documents where it names a rule below. It does not reopen the rest.

### Purpose

A signed-in member or director works from one admin home for the team they are working in. That home is `/admin`. An intern's home is `/account`. The primary team is W3RD frens. On `w3rd.io`, while that team is the one they are working in, `/admin` is their dashboard. It tracks KPIs and identifies unfinished projects, approvals, and other human-in-the-loop items. The superadmin and every director of W3RD frens see that unfinished work from every open team. A member of W3RD frens who is not a director sees W3RD frens only. Those directors are not superadmins. Only a director, member, or intern of W3RD frens can sign in on `w3rd.io`. The superadmin on that host can manage every team. Everyone else uses `foid.farm` or `fee.farm`. Each farm is open enrollment: a person with an X account can become an intern on that farm and apply to launch a team of their own. A farm administers its own team and the child teams created when that farm approves a launch application. It does not administer the other farm's teams. The vast majority of tenants remain external AHA sites. Those sites keep asking `w3rd.io` for the public niche form. Every message this product sends is from W3RD Smith at `smith@W3RD.io`. W3RD Smith is the CEO of every team and is not a user.

### Stakeholders

- **Signed-in person**: a person with an account who is working in one team at a time.
- **Director**: the team role that approves, declines, and shelves applications, edits tenants, opens and edits projects, invites, and changes the team. The stored role name is `director`. The directors of one team are that team's Bored of Directors.
- **Chairman**: the one user in `chairman_id`. Every team has one. The chairman is always a director. The chair is not the CEO.
- **CMO**: the chief marketing officer, the one user in `cmo_id` when that column is set. The seat adds no powers. When it is empty, the chairman holds it.
- **Member**: the team role that can see the team's admin and the roster, and can add and update working records. Members stay plural.
- **Intern**: the team role that can use the account and, on an open team served here, the launch form. An intern does not open the admin.
- **Superadmin**: the prepared platform account after the X account `drewroberts` is linked, recognized by that X account id. On `w3rd.io` this user can manage every team. Spec 001 calls this account the operator.
- **Applicant**: the person named on an application. On a public niche form they are not a user yet. On a launch form they already are.
- **Contact**: the name and email kept on a project. The contact is not a user and holds no role.

### In scope

- The admin home at `/admin`, the pages nested under it, and the account page at `/account`.
- On `w3rd.io`, the W3RD frens admin home as a dashboard for KPI tracking. The superadmin and every director of W3RD frens see unfinished projects, approvals, and other human-in-the-loop items from every open team. A member who is not a director sees W3RD frens only.
- `w3rd.io`, `foid.farm`, and `fee.farm` served by this product. Sign-in on `w3rd.io` is limited to W3RD frens. The superadmin there can manage every team. Each farm can manage that farm and the child teams its approved launch applications created. An unknown host selects no team.
- The prepared teams W3RD frens, Foid Farm, and Fee Farm. W3RD frens is the primary team. Foid Farm is served at `foid.farm`. Fee Farm is served at `fee.farm`.
- `chairman_id` on every team, nullable `cmo_id`, nullable `primary_tenant_id`, and a derived source team. No `source_team_id`.
- `users.username`, taken from the verified X handle and updated on the next X sign-in.
- `tenants.priority`, an integer from 1 to 100 that only a director of W3RD frens can change.
- Every outbound message from W3RD Smith at `smith@W3RD.io`.
- A landing page on each farm, and a login page on all three hosts with the X button. `w3rd.io` uses the W3RD frens blurb. Each farm uses its own blurb.
- Open enrollment as its own setting. Team type stays ordinary or founded.
- A signed-in launch form on an open farm. It asks for a team name, a unique short name, and a pitch. The person's name and email come from the account.
- An email page at `/apply/email` when X returns no email, and one verification message whose link finishes the account.
- Shelving a submitted application, and approving or declining it later.
- One receipt when an application first becomes submitted, and one daily director summary.
- The project tenant type, approval of that type into one project, and the project pages.
- A project the director opens by hand, and a working record that names a project.
- Immediate creation of one founded, invite-only team when a launch application is approved.

### Out of scope

- Changing the public niche form on an external AHA site. That form stays spec 002, including its name and email steps, and it is still requested from `w3rd.io`.
- An Astro site for `foid.farm` or `fee.farm`.
- A tenant type that records whether a site is an apex served here or an external AHA repository. Tenant type stays the approval outcome. The farm is a team admin host. An external AHA tenant keeps its bare domain and its repository slug.
- W3RD Smith or SwampAgent acting on a repository, a constitution draft, a GitHub issue, or a pull request. That later work is described in `docs/gitbots.md`. Spec 003 stores `tenants.priority` for that later queue and does not spend tokens, open a sandbox, or merge a variation.
- A signed-in fragment on an external AHA site. X login for those sites stays a later specification. The anonymous niche form stays spec 002.
- A tokengated DAO, a treasury, or a vote. Teams will become tokengated DAOs in a later specification. `chairman_id` and the Bored of Directors are the seats that specification can attach to.
- A `source_team_id` column. The source team is derived. `source_tenant_id` stays.
- Reading mail sent to `smith@W3RD.io`. This feature only sends.
- A message to the contact when a project is accepted, paused, delivered, or closed.
- A message to the director at the moment an application is submitted. The director summary is the daily summary.
- A join message for a launch approval. The applicant is already a user.
- A second or later repository on one project, and reading issues, pull requests, or deployments from that repository.
- Copying a tenant's site repository onto the project, or copying the project's repository onto the tenant.
- Comments, task boards, scores, ranks, badges, gigs, billing, calendars, and an in-app notification list.
- A light presentation. The admin section keeps the dark presentation the product already uses.
- Editing the contact email on the account, password sign-in, and a public form that creates an account without X.
- A directory of every user in the product.
- A separate analytics product, a chart warehouse, or a new column that ranks human work. The W3RD frens dashboard uses the applications, projects, tenants, and invitations this feature already keeps. It sorts them by the existing `tenants.priority`.
- Backfilling a summary for an Eastern date that has already passed.
- Open enrollment on `w3rd.io`. The CRM host stays invite-only.

### Dependencies

- Spec 001 teams, roles, the working team, tenants, invitations, memberships, working records, close, and unavailable.
- Spec 002 public niche applications, member approval, founding approval through a join message, and the rule that the tenant type in force at approval is the type that is kept.
- The tenant may already store one site repository as `owner/name`. This feature uses that same shape for a project's repository and does not change the tenant's repository.

### Constraints

- The team remains the privacy boundary. A panel host shows only the team that owns that host. The exception is the W3RD frens dashboard on `w3rd.io`: a director of W3RD frens, and the superadmin, see unfinished work from every open team. A member who is not a director does not. A refusal still does not reveal a team that the page is not allowed to name.
- `/` is the homepage of the host. Guests and signed-in people can open it. The role redirect runs only when X sign-in finishes. On `w3rd.io` the homepage is the public welcome, including the headline "CRM run by W3RD Smith".
- Sign-in stays X. A stored password is not a way to sign in.
- One user is one X account. Memberships are per team. A sign-in on one host is not a sign-in on the others.
- An admin host, a team's CRM address, and a tenant's bare domain are three different fields. An admin host must not equal the CRM host or any tenant domain, and a tenant domain must not equal an admin host or the CRM host. Tenant type does not say where the site is hosted.
- A child team has no admin host and no login blurb. Its director can change its display name, short name, CRM address, and join landing message. Enrollment stays invite-only. Its directors administer it on the farm that approved the launch application. A person on W3RD frens can administer it on `w3rd.io` when they belong to it. A director of W3RD frens who opens one of its unfinished items from the W3RD frens dashboard becomes a director of that child team. The superadmin can administer it on `w3rd.io` without a role on it.
- W3RD Smith is the CEO of every team. The chairman is the human chair. The CMO is a human officer, not an agent.
- Closing a project keeps the project. Ordinary lists omit it.
- Most tenants are external sites in other repositories. A tenant served here is the exception, and it is named by its team's admin host.

### Baseline

This document is the baseline. A change to who may open the admin, which host selects a team, who may enroll, which approval outcome a form uses, what a project stores, who receives the daily summary, or which address is the admin home is a change to this specification before it is built.

## Clarifications

### Session 2026-12-22

- Q: When someone asks to launch a team whose name is already used by another team, what should happen? → A: The team's short name must be unique. The display name need not be. The launch form asks for both. A short name already used by any team is refused on the form, and approval refuses again if it was taken later. No team is created and no suffix is added.
- Q: Whose short blurb does the sign-in page on w3rd.io show? → A: The W3RD frens blurb. A farm shows that farm's own blurb.
- Q: If the short name was taken after they applied, and approval therefore creates no team, how does that person pick a new short name? → A: The director changes the short name in the admin before approving. The applicant does not change it after submit.
- Q: What can the director change on a child team's settings page? → A: The display name, the short name, the CRM address, and the join landing message. Enrollment stays invite-only. The child team has no admin host and no login blurb.
- Q: Who may open `/`, and when does sign-in send someone to `/admin` or `/account`? → A: Everyone may open `/` and see that host's homepage. The redirect runs only when X sign-in finishes. After that, the person can return to `/`. The role on the working team decides `/admin`. An intern on the farm can still open a child team where they are a member or a director.
- Q: What does a launch receipt name? → A: The farm's display name. A niche receipt names the tenant's display name. The sentence stays "We received your application to {name}. It is in review."
- Q: What happens when someone signs in on a paused or closed farm? → A: A current member or director reaches `/admin`. An existing intern reaches `/account`. A person with no role gains no user and no intern role and returns to the homepage.
- Q: Can a tenant domain and an admin host be the same name? → A: No. Saving either field refuses the other field's hostname, and refuses the CRM host.
- Q: What short name does a project get when approval creates it? → A: The applicant's name, trimmed and lowercased. If that short name is already a project on the team, approval still creates the one project and stores a unique short name the director can replace. The address is the project id. A duplicate is a field error only when the director saves the form.
- Q: Can the same person launch a second team on one farm? → A: Not while their child team from that farm is still open, including while it is paused. After that child team is closed, they may apply again and approval may create a new team. The closed team stays stored.
- Q: Does the daily summary list shelved applications and older submitted ones? → A: No. The mail is the applications that became submitted in the previous 24 hours and are still submitted at 4:20pm Eastern. Shelved applications, and submitted applications older than that window, stay on `/admin` until the director decides them.

### Session 2026-12-23

- Q: What is the team role that spec 001 calls owner? → A: Director. The directors of a team are its Bored of Directors. Members stay plural. The repository owner in the constitution is a different person and is not renamed.
- Q: Who chairs a team, and who is the CEO? → A: `chairman_id` is required and is one user. That user is a director. W3RD Smith is the CEO of every team and is not a user and not the chairman.
- Q: What is the marketing seat? → A: `cmo_id` is nullable. The label is CMO, the chief marketing officer. Empty means the chairman holds the seat. The seat adds no powers.
- Q: What are the prepared teams? → A: W3RD frens is the primary team, short name `w3rd-frens`. Foid Farm is served at `foid.farm`. Fee Farm is served at `fee.farm`.
- Q: How does a team record its parent? → A: Keep `source_tenant_id`. Do not add `source_team_id`. A founded team's source team is the team that owns that tenant. Every other team except W3RD frens has W3RD frens as its source. W3RD frens has none.
- Q: Who may sign in on w3rd.io? → A: A director, member, or intern of W3RD frens. An invitation to W3RD frens may finish there. A join for a team with no farm host may finish and does not leave a CRM session. That response is the team's custom landing page. Everyone else uses a farm host.
- Q: After a join for a team with no farm host finishes on w3rd.io, what should that person see? → A: The join completes, the session ends, and a custom landing page says the join is done without showing any team's admin.
- Q: Who is the superadmin? → A: The prepared account whose linked X account id is the one that first verified as `drewroberts`. On `w3rd.io` that user can manage every team. The username may change later. The superadmin seat does not follow the handle.
- Q: When does a user get a username? → A: When X sign-in links the account. The username is that X handle, lowercase, without `@`. The next X sign-in updates it. The display name on `/account` stays editable. An application keeps the handle it stored at submit.
- Q: When the next X sign-in returns a handle that another user already stores as their username, what should happen? → A: The signing-in user takes the handle. The other user gets a temporary username until their next X sign-in.
- Q: Does a team have a main tenant? → A: `primary_tenant_id` is optional. The tenant must belong to the team. A launch tenant, which has no public domain, cannot be chosen. It does not select the admin host.
- Q: How do agents know which tenant deserves more work? → A: `tenants.priority` is an integer from 1 to 100, default 10. Higher means more LLM attention later. Only a director of W3RD frens can edit it. Other teams do not see it.
- Q: What is the W3RD.io admin for? → A: While the working team is W3RD frens, `/admin` on `w3rd.io` is that team's dashboard. It tracks KPIs and identifies unfinished projects, approvals, and other human-in-the-loop items. A farm's `/admin` stays that farm's own team admin. The W3RD frens dashboard sorts by `tenants.priority`, then oldest.
- Q: On the W3RD frens dashboard, in what order should the unfinished items from every open team appear? → A: Higher `tenants.priority` first, then oldest.
- Q: When a director or member of W3RD frens opens `/admin` on w3rd.io, whose unfinished projects and approvals should that page show? → A: Every open team's unfinished work, for the superadmin and for every director of W3RD frens. A member of W3RD frens who is not a director sees W3RD frens only. Those directors are not superadmins.
- Q: When a director of W3RD frens chooses an unfinished item from a team they do not belong to, what should the product do? → A: Opening the item gives them the director role on that team.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Open the admin home (Priority: P1)

A member or a director opens `/admin` for the team they are working in. The pages for applications, tenants, projects, records, people, and invitations live under that home. The role on that working team decides the page. An intern on the farm who is working in a child team where they are a director opens that child's admin. The same person, while working in the farm as an intern, is sent to `/account` if they open `/admin`. Everyone can open `/`. On `w3rd.io` it is the public welcome. On a farm it is that farm's landing page. Opening `/` does not redirect a signed-in person.

**Why this priority**: Every later admin page hangs off this home, and the host decides which team that home belongs to.

**Independent Test**: Sign in on `w3rd.io` as a director of W3RD frens, work in W3RD frens, and open `/admin`. Confirm unfinished work from another open team is named. Sign in as a member of W3RD frens who is not a director and confirm that other team's name is absent. Sign in as an intern of the working team and confirm `/admin` sends them to `/account` without those names. Open `/` while signed out and again while signed in. On `w3rd.io` both visits show the public welcome, including "CRM run by W3RD Smith". On `foid.farm` both visits show that farm's landing page.

**Acceptance Scenarios**:

1. **Given** a member or a director working in an open team, **When** they open `/admin`, **Then** the page is that team's admin home and the menu shows that team's name and the person's role.
2. **Given** a person who is not signed in on `w3rd.io`, **When** they open `/`, **Then** the public welcome is shown, including the headline "CRM run by W3RD Smith". Opening `/admin` sends them to sign in with X.
3. **Given** a member, a director, or an intern who is already signed in, **When** they open `/` on `w3rd.io` or on a farm, **Then** they see that host's homepage. They are not sent to `/admin` or `/account`.
4. **Given** a person whose role on the working team is intern, **When** they open `/admin` or any page under `/admin`, **Then** they arrive at `/account` and the admin records are not shown. An intern role on the farm does not do this while they are working in a child team where they are a member or a director.
5. **Given** a director working in a team, **When** they open `/admin`, **Then** they see applications that are still submitted, applications the director has shelved, applications approved and still waiting to join, the team's tenants and whether each has a domain, the team's projects that are still active, and invitations that are still open.
6. **Given** a member working in that team, **When** they open `/admin`, **Then** they see the same applications, tenants, and projects, and they see people. They do not see invitation management, tenant editing, project editing, team settings, or approve, decline, and shelve actions.
7. **Given** a person working in one team who is not a director of W3RD frens and is not the superadmin, **When** another team has applications, tenants, or projects, **Then** `/admin` shows none of those names.
8. **Given** the superadmin is working in a team on `w3rd.io`, **When** they open `/admin`, **Then** they see that team's admin home. The platform list of teams remains at `/admin/teams` and appears in the menu only for the superadmin. The superadmin can open a team they do not belong to from that list without gaining a role. A director of W3RD frens who is not the superadmin cannot open that list.
9. **Given** a signed-in member or director on `w3rd.io` with no open team selected, **When** they open `/admin`, **Then** they are asked to create a team or open an invitation, and no team's applications are shown.
10. **Given** a guest on `foid.farm` or `fee.farm`, **When** they open `/`, **Then** they see that team's landing page. It names that team, shows that team's login blurb, and links to `/login`. It does not show the public W3RD welcome.
11. **Given** a person who is an intern on `foid.farm` and the director of a child team that farm approved, **When** they are working in that child team and open `/admin`, **Then** they see that child's admin. **When** they switch to the farm, where their role is intern, and open `/admin`, **Then** they arrive at `/account`. **When** they open `/` from either team, **Then** they see the farm homepage.
12. **Given** a director of W3RD frens, or the superadmin, working in W3RD frens on `w3rd.io`, **When** they open `/admin`, **Then** the page leads with the KPIs and the unfinished human-in-the-loop items from every open team: projects, approvals, and the other urgent work. Completed work is not the focus. A member of W3RD frens who is not a director sees only W3RD frens on that page. **When** the director is working in another team and opens `/admin`, **Then** they see that team's admin. **Given** a director of a farm on that farm's host, **When** they open `/admin`, **Then** they see that farm's admin and not every team's work. The platform list at `/admin/teams` stays the superadmin's.
13. **Given** a director of W3RD frens with no role on an open team that has a waiting application, **When** they open that item from the W3RD frens dashboard on `w3rd.io`, **Then** they hold the director role on that team, the chairman is unchanged, that team becomes the working team, and the item is shown. An existing intern or member role on that team becomes director. **When** the item is later decided, **Then** the director role remains. **When** a member of W3RD frens who is not a director requests that item, **Then** it is refused and they gain no role. **When** a director of W3RD frens requests another team's admin by a guessed address, **Then** the product refuses and grants no role.

---

### User Story 2 - Sign in on each host (Priority: P1)

Each of `w3rd.io`, `foid.farm`, and `fee.farm` has a login page with a short blurb and the X button. `w3rd.io` shows the W3RD frens blurb. Each farm shows its own. Signing in on a host does not sign the person in on the other hosts. After X, an invitation or a join that was already in progress finishes first. Otherwise the role is judged on the teams that host can administer, and that landing happens once. A person who is only an intern on those teams goes to `/account`. A person who is a member or a director of one of them goes to `/admin` for the team named below. A later visit to `/` shows the homepage. Opening `/login` while already signed in shows the login page again.

**Why this priority**: The farms are served here, so each host needs its own front door. The role on the working team decides `/admin` after that first landing.

**Independent Test**: Open `/login` on `w3rd.io` and confirm the W3RD frens blurb and the X button. Open `/login` on each farm and confirm that farm's blurb and the X button. Sign in as an intern and land on `/account`, then open `/` and see the homepage. Sign in as a member and land on `/admin`, then open `/` and see the homepage. Confirm a session on `foid.farm` does not open `/admin` on `fee.farm`.

**Acceptance Scenarios**:

1. **Given** a guest on `w3rd.io`, **When** they open `/login`, **Then** the page shows the W3RD frens login blurb and the X button. It does not offer a password.
2. **Given** a guest on a farm, **When** they open `/login`, **Then** the page shows that farm's login blurb and the X button. It does not offer a password.
3. **Given** a person who is only an intern on the teams this host administers, **When** X sign-in finishes and no invitation or join is in progress, **Then** they arrive at `/account`.
4. **Given** a person who is a member or a director of a team this host administers, **When** X sign-in finishes and no invitation or join is in progress, **Then** they arrive at `/admin` for the remembered team when they are a member or a director of it. Otherwise they arrive at `/admin` for their only such team. When they are a member or a director of more than one, and the remembered team is not one of those, they arrive at `/admin` for the farm if they hold that role on the farm, and otherwise at `/account` where the menu lists those teams.
5. **Given** a person who is already signed in, **When** they open `/login`, **Then** the page shows that host's blurb and the X button. It does not send them to `/admin` or `/account`. Completing X again uses the sign-in landing above.
6. **Given** a sign-in that was started from an invitation or a join message, **When** X returns, **Then** that invitation or join finishes, and the role landing does not replace it.
7. **Given** a person signed in on `foid.farm`, **When** they open `fee.farm` or `w3rd.io`, **Then** they are a guest there until they sign in on that host.
8. **Given** the director of the primary team saves a new login blurb, **When** a guest opens `/login` on `w3rd.io`, **Then** the new blurb is shown.
9. **Given** the director of a farm saves a new login blurb, **When** a guest opens `/` or `/login` on that farm, **Then** the new blurb is shown.
10. **Given** a person who is not a director, member, or intern of W3RD frens, and no invitation to W3RD frens is in progress, **When** X sign-in finishes on `w3rd.io`, **Then** they receive no CRM session. A join already in progress for a team with no farm host may finish and does not leave them inside the CRM.
11. **Given** that join finishes for a team with no farm host, **When** the response is shown, **Then** the CRM session is gone and the page is that team's landing page. The page names the team and shows the message its director saved. It shows no admin records. **When** the saved message is empty, **Then** the page says "You joined {team display name}." **When** the person opens `w3rd.io` again, **Then** they are a guest on the public welcome.

---

### User Story 3 - Update a name and switch teams (Priority: P1)

A signed-in person can change the display name on their account. The account shows the contact email and the linked X account. On `w3rd.io`, a director, member, or intern of W3RD frens who belongs to more than one open team sees those teams in the menu. The superadmin sees every open team. On a farm, the menu offers the farm and the child teams that farm's approved launch applications created, and only those the person belongs to. It does not offer the other farm's teams.

**Why this priority**: Most people work on a farm. A W3RD frens session on `w3rd.io` can switch among the open teams that person belongs to, and the superadmin can switch to every open team.

**Independent Test**: Change the display name and confirm later pages show it. Confirm the contact email is unchanged. On `w3rd.io`, as a member of W3RD frens who also belongs to a second team, switch and confirm `/admin` shows only the second team. On `foid.farm`, confirm the switch lists that farm and a child team founded there, and omits a team founded on `fee.farm`.

**Acceptance Scenarios**:

1. **Given** a signed-in person, **When** they open `/account` and save a new display name, **Then** that name replaces the previous display name on their account.
2. **Given** the account page, **When** it is shown, **Then** it shows the contact email and the linked X account. Saving the page does not change the email or the X account.
3. **Given** a person with one open team on `w3rd.io`, **When** they view the menu, **Then** the menu shows that team's name and role and offers no team switch.
4. **Given** a director, member, or intern of W3RD frens with two open teams who is working in the first on `w3rd.io`, **When** they choose the second team, **Then** they are working in the second team and `/admin` shows the second team's work only. The list includes the open teams they belong to. The superadmin's list includes every open team.
5. **Given** a closed team or a paused team, **When** a menu lists teams, **Then** that team is not offered as a working team.
6. **Given** a person who is an intern on `foid.farm` and the director of a child team that `foid.farm` approved, **When** they view the menu on `foid.farm`, **Then** the menu offers that farm and that child team, and does not offer a team approved on `fee.farm`. Choosing the child team shows that child's admin.
7. **Given** a person whose only role on a farm and its child teams is intern, **When** they sign in on that farm, **Then** they arrive at `/account`.
8. **Given** a person who is a member or a director of the farm or of one of its child teams, **When** they sign in on that farm, **Then** they arrive at `/admin` by the sign-in landing in Story 2. Their intern role on the farm does not replace a member or director role on a child team.
9. **Given** an intern on an open farm, **When** they open `/account`, **Then** the page links to `/apply` and shows the state of their launch application for that farm.

---

### User Story 4 - Enroll on an open team (Priority: P1)

Enrollment is separate from team type. A team is ordinary or founded, and it is invite-only or open. `foid.farm` and `fee.farm` are open. A person who signs in with X on an open farm becomes an intern when they do not already have a role there. A member or a director is not demoted. `w3rd.io` is invite-only and does not enroll a stranger. A team launched from a farm starts founded and invite-only.

**Why this priority**: The farms exist so a person with an X account can join as an intern and then apply.

**Independent Test**: On `foid.farm`, sign in with an X account that has an email and no role on that team. Confirm one user and one intern role exist, and a second sign-in does not add a second role. On `w3rd.io`, sign in with an unknown X account and confirm no user is created.

**Acceptance Scenarios**:

1. **Given** an open team whose admin host is `foid.farm` or `fee.farm`, **When** a person with no role there finishes X sign-in and X provides an email, **Then** a user is created when none exists for that X account, the email is stored, the intern role is added, and they arrive at `/account`.
2. **Given** that person already has a member or director role on that team, **When** they sign in on the farm, **Then** the role stays as it is and they arrive at `/admin`.
3. **Given** the same X account signs in again, **When** the intern role is already there, **Then** no second user and no second role are created.
4. **Given** a team that is paused or closed, **When** a person with no role signs in on its admin host, **Then** no user is created for a new X account, no intern role is added, and they return to that host's homepage. A current member or director of that farm still signs in and arrives at `/admin` for it. An existing intern still signs in and arrives at `/account`.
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

A signed-in person on `foid.farm` or `fee.farm` can apply to launch a team. The form asks for the team name, a short name, and a short pitch. The short name must be unique across teams. The display name may match another team. It does not ask for the person's name or email. Those are copied from the account. The launch tenant has no public bare domain, so the public niche form on `w3rd.io` is not a second door. Approval creates one founded, invite-only team and makes that person its chairman and a director. They keep the intern role on the farm. The new team has no site of its own. Its directors administer it on the farm that approved it. On `w3rd.io` it can be managed by a W3RD frens member who belongs to it, and by the superadmin.

**Why this priority**: This is why the farms are served here. The applicant is already a user, so approval does not send a join message.

**Independent Test**: Sign in on `foid.farm` as an intern, submit a team name, a free short name, and a pitch, and confirm one submitted application stores the account's name and email. Submit the same display name with a short name another team already uses and confirm nothing is stored. Approve a free short name and confirm one new invite-only team exists, the applicant owns it, the farm role is still intern, and no join message was sent. Confirm `https://w3rd.io/forms/foid.farm` does not show a form.

**Acceptance Scenarios**:

1. **Given** a signed-in intern, member, or director on an open farm, **When** they open `/apply`, **Then** the form asks for a team name, a short name, and a pitch, and does not ask for the person's name or email.
2. **Given** a guest, **When** they open `/apply` on a farm, **Then** they arrive at `/login`.
3. **Given** a completed launch form, **When** it is submitted, **Then** one application is stored for that farm's launch tenant, the person's name and email are copied from the account, the team name, short name, and pitch are stored, and the application is submitted.
4. **Given** a short name already used by any team, **When** the person submits `/apply`, **Then** the form refuses that short name and stores nothing. A display name already used by another team is allowed when the short name is free.
5. **Given** a launch application that is still submitted or shelved, **When** that person submits `/apply` again on the same farm, **Then** nothing new is stored.
6. **Given** a waiting launch application on `foid.farm`, **When** the same person submits one on `fee.farm`, **Then** the second farm stores its own application.
7. **Given** a submitted or shelved launch application whose short name is still free, **When** the director approves it, **Then** one founded team is created with the submitted name and short name, enrollment is invite-only, the applicant is its chairman and a director, the application records founding and the approving director and the time, and the application is joined. No join message is sent. The applicant remains an intern on the farm.
8. **Given** a submitted or shelved launch application, **When** the director sets a different free short name and then approves it, **Then** the team is created with that short name and the submitted display name. The applicant cannot change the short name after submit.
9. **Given** a submitted launch application whose short name is taken, **When** the director approves it without choosing a free short name, **Then** approval refuses, no team is created, and the application stays submitted. No suffix is added.
10. **Given** that new team, **When** the applicant looks for its own site, **Then** it has none. On the farm that approved it, the applicant can switch to that child team and administer it. Launch approval alone does not give them a session on `w3rd.io`. On `w3rd.io` the child is offered to a person on W3RD frens who belongs to it, and to the superadmin. On the other farm, it is not offered. From that child team's settings, its director can change its display name, short name, and CRM address. Enrollment stays invite-only. It has no login blurb, and it cannot gain an admin host.
11. **Given** the same person and the same farm already produced a team that is still open, including a paused team, **When** they submit `/apply` or a later approval would create a second team, **Then** nothing new is stored and the first team stands. **Given** that child team has been closed, **When** they submit a new launch application and the director approves a free short name, **Then** one new founded invite-only team is created and the closed team stays stored.
12. **Given** a launch application, **When** the director declines it, **Then** the decision stores that director and the time, no team is created, and no message is sent. That person may submit a new launch application on that farm.
13. **Given** the launch tenant, **When** a visitor requests its public niche form on `w3rd.io`, **Then** the form is not shown.
14. **Given** a member or an intern, **When** they try to approve a launch application or change its short name, **Then** the product refuses.

---

### User Story 6 - Shelve an application (Priority: P2)

The director can shelve a submitted application from its page. A shelved application stays stored, sends no join message, and still stops a new application for that same person or email on that tenant. The director can later approve or decline it. A public niche form keeps the sentence it already uses for a submitted application.

**Why this priority**: Shelve parks a submitted application on the admin backlog. The daily mail lists only what is still submitted from the last day, so a shelved application has to remain on `/admin` until the director approves or declines it.

**Independent Test**: Shelve a submitted niche application and confirm no account is created and a second public submission for that email and tenant stores nothing. Shelve a launch application and confirm `/apply` stores nothing further. Approve a shelved member-type niche application and confirm the join message is then sent.

**Acceptance Scenarios**:

1. **Given** a submitted application, **When** the director shelves it, **Then** the application is shelved, the director and the time are stored, no join message is sent, and no account is created.
2. **Given** a shelved public application, **When** that email submits the niche form again for that tenant, **Then** nothing is stored and the form shows "This application has already been submitted and is in the approval process."
3. **Given** a shelved launch application, **When** that person opens `/apply` again, **Then** nothing new is stored.
4. **Given** a shelved application on a member-type or founding-type tenant that uses the public niche form, **When** the director approves it, **Then** spec 002's approval for that type runs, including the join message.
5. **Given** a shelved launch application, **When** the director approves it, **Then** Story 5's launch approval runs.
6. **Given** a shelved application, **When** the director declines it, **Then** the decision stores that director and the time and no join message is sent. A public email may apply again. A launch applicant may apply again.
7. **Given** a started application, **When** someone tries to shelve, approve, or decline it, **Then** the application stays started.
8. **Given** a member or an intern, **When** they try to shelve, **Then** the product refuses. A member can still see the application. An intern is sent to `/account`.
9. **Given** a director working in another team, **When** they try to shelve an application, **Then** the product refuses without showing that application's details.

---

### User Story 7 - Receive a receipt and a daily director summary (Priority: P2)

The applicant receives one message when the application first becomes submitted. A niche receipt names the tenant they applied to. A launch receipt names the farm they applied on. The message says the application was received and is in review. It does not link into the admin and does not ask them to sign in. At 4:20pm Eastern local time, every current director of an open team that still has applications submitted during the previous 24 hours receives one summary. That mail is not the backlog. Shelved applications, and submitted applications older than the window, stay listed on `/admin`. Each link opens that application's admin page on the team's admin host, or on `w3rd.io` when the team has no admin host.

**Why this priority**: The applicant needs to know the application arrived, and the director needs one daily list of what is still waiting from that day rather than a message for every submission.

**Independent Test**: Submit one niche application and one launch application. Confirm the niche receipt names that tenant, the launch receipt names that farm, and both messages are from W3RD Smith at `smith@W3RD.io`. At 4:20pm Eastern, confirm each director receives one summary from that same address and that a shelved application from the same window is absent. Confirm a link for a farm or for a child team of that farm opens on the farm, and a link for any other team opens on `w3rd.io`. Confirm an older submitted application is still on `/admin` and is absent from the mail.

**Acceptance Scenarios**:

1. **Given** an application that first becomes submitted, **When** it is saved, **Then** one receipt goes to the application email. A niche receipt names that tenant's display name. A launch receipt names that farm's display name and does not name the requested team. The receipt says the application was received and is in review. It offers no admin link and no sign-in.
2. **Given** an application that is already submitted, **When** it is posted again, **Then** no second receipt is sent.
3. **Given** a started application that is saved and not submitted, **When** the day continues, **Then** no receipt is sent for it.
4. **Given** an open team with at least one application that became submitted in the previous 24 hours and is still submitted at send time, **When** 4:20pm Eastern local time is reached, **Then** every current director of that team receives one summary. A member and an intern do not receive it.
5. **Given** that summary, **When** a director reads it, **Then** the applications are grouped by tenant and each one shows the applicant name, email, the launch team name, short name, and pitch when it is a launch application, the specialty, objective, timeline, stage, budget, and brief when it is a niche application, the submitted time, and a link to that application's page.
6. **Given** a director who is not signed in, **When** they open a link in the summary, **Then** they sign in with X on the farm when the team is that farm or one of its child teams, or on `w3rd.io` for any other team, and arrive on that application, working in that team.
7. **Given** a director who is working in a different team on `w3rd.io` and already belongs to the application's team, **When** they open the link, **Then** that team's application is shown and that team is the one they are working in.
8. **Given** a person who does not belong to the application's team, **When** they open the link, **Then** the product refuses without showing the application or the team.
9. **Given** an application in that window that is already shelved, approved, declined, accepted, or joined at send time, **When** the summary is sent, **Then** that application is omitted.
10. **Given** an open team with no application still waiting from that window, **When** 4:20pm Eastern passes, **Then** that team receives no summary.
11. **Given** the summary for an Eastern date was already sent, **When** the summary runs again on that same Eastern date, **Then** it is not sent again. A later Eastern date can send its own summary. A missed earlier date is not sent later.
12. **Given** the summary runs before 4:20pm Eastern on that date, **When** it runs, **Then** it sends nothing for that date.
13. **Given** a team that is paused or closed at send time, **When** the summary runs, **Then** that team receives no summary.

---

### User Story 8 - Approve an application as a project (Priority: P1)

Some external forms accept an application as work for the team. The director marks that tenant's type as project, the same way they mark a tenant as member or founding. Approval creates one project and marks the application accepted. It does not create a user, add a role, send a join message, or create a team. Member approval and public founding approval stay as spec 002 defines them. A launch application follows Story 5, not this story.

**Why this priority**: This is the reserved third outcome for a public niche form. It must stay distinct from launching a team.

**Independent Test**: Set an external tenant's type to project, submit a niche application, and approve it. Confirm one project exists, the application is accepted, the applicant has no account from this approval, and no team was created. Approve a launch application and confirm that path creates a team and no project.

**Acceptance Scenarios**:

1. **Given** a tenant, **When** the director sets its type to project, **Then** that type is what a later approval of a new niche application on that tenant will follow.
2. **Given** a submitted or shelved niche application whose tenant type at approval is project, **When** the director approves it, **Then** one project is created for that team, the application stores the type project, the approving director, and the time, and the application is accepted.
3. **Given** that approval, **When** it completes, **Then** no user is created, no role is added, no join message is sent, and no team is created. The contact on the project is not a person on the team.
4. **Given** a submitted niche application whose tenant type at approval is member, **When** the director approves it, **Then** spec 002's member join is used and no project is created.
5. **Given** a submitted niche application whose tenant type at approval is founding, **When** the director approves it, **Then** spec 002's founding join is used and no project is created.
6. **Given** an accepted project application, **When** that email submits the niche form again for that tenant, **Then** a new application may be started. The accepted application and its project stay as they are.
7. **Given** the director changes the tenant type after an application was approved, **When** a later reader opens that application, **Then** the stored type from approval still explains the outcome. The change affects only applications approved after it.
8. **Given** a member or an intern, **When** they try to approve a project-type application, **Then** the product refuses.
9. **Given** two directors approve the same project-type application, **When** the second approval arrives, **Then** the first approval stands and a second project is not created.

### Approval outcomes

| Form | Tenant type at approval | What approval creates | What the applicant becomes | Application afterward |
| --- | --- | --- | --- | --- |
| Public niche | Member | A join message, then a member role when the person finishes with X | A user with the member role on that team | Approved, then joined |
| Public niche | Founding | A join message, then one new team when the person finishes with X | A user who owns that new team | Approved, then joined |
| Public niche | Project | One project on the existing team | A contact on that project. No user and no role | Accepted |
| Launch, on a farm | Founding | One founded, invite-only team now | The signed-in user becomes that team's chairman and a director and keeps the farm role | Joined |

---

### User Story 9 - Keep a project (Priority: P2)

The director can open a project that did not come from a form, and can edit a project that did. The project keeps the contact, one repository, a description, a project constitution, and the MVP requirements. The director can pause it, mark it delivered, or close it. A member of the working team can view it. A working record can name the project.

**Why this priority**: Project approval creates the record. The team still needs a place to keep the engagement, including work that never came through a form.

**Independent Test**: Open a project by hand with a pasted GitHub address and confirm the stored repository is `owner/name`. Edit the constitution and the MVP requirements. Mark it delivered, close it, and confirm it stays stored and leaves the ordinary list. Confirm a member can read it and an intern is sent to `/account`.

**Acceptance Scenarios**:

1. **Given** a director working in a team, **When** they open a project by hand, **Then** the project belongs to that team, its type is external, and it has no application. The tenant is optional.
2. **Given** a project created from a niche application, **When** it is first saved, **Then** the name starts as the applicant's name, the short name starts as that name trimmed and lowercased, the contact name and contact email start as the application's name and email, the description starts as the brief, and the repository, project constitution, and MVP requirements start empty. The project remembers that application and that tenant. The address is the project id. When that short name is already used by a project on the team, the project is still created and the stored short name is one the director can replace.
3. **Given** a director, **When** they edit the project, **Then** they can change the name, short name, contact name, contact email, repository, description, project constitution, MVP requirements, the one target date, and the status.
4. **Given** a repository entered as `drewroberts/website` or as `https://github.com/drewroberts/website`, **When** it is saved, **Then** the stored value is `drewroberts/website`. An empty repository stays empty.
5. **Given** a tenant that has its own site repository, **When** a project is created from that tenant's application, **Then** the project's repository stays empty until the director sets it. The tenant's repository is unchanged. The project page shows the two repositories as separate facts when both are set.
6. **Given** a director, **When** they mark an active project paused, **Then** it stays on the team and is not delivered. **When** they mark it delivered, **Then** the delivered time is stored. **When** they return it to active, **Then** the delivered time is cleared.
7. **Given** a director, **When** they close a project, **Then** the project stays stored and ordinary lists omit it.
8. **Given** a member, **When** they open the project, **Then** they can read it. **When** they try to change, deliver, or close it, **Then** the product refuses.
9. **Given** an intern, **When** they open the project's address, **Then** they arrive at `/account`.
10. **Given** a person working in another team, **When** they open the project's address, **Then** the product refuses without showing the contact, the constitution, or the repository.
11. **Given** a director or a member, **When** they keep a working record and name a project on that team, **Then** the record belongs to the team and names that project. An intern cannot open the record.
12. **Given** a short name already used by a project on that team, **When** the director saves another project with that short name, **Then** the save is refused and the first project is unchanged.

---

### Edge Cases

- A person with no role on the application's team opens a summary link. The product refuses without the application's name or the team's name.
- The director who was removed from the team opens a summary link from an earlier day. The product refuses without confirming the team.
- Two directors belong to the team. Both receive the summary. Approving or shelving is still one decision, and the first decision stands.
- The summary time is 4:20pm US Eastern local time, including the summer hour. It is the same clock for every team. A run before 4:20pm Eastern sends nothing. Saturday and Sunday are included.
- An application submitted at 4:19pm Eastern is in that day's summary when it is still waiting. An application submitted at 4:20pm Eastern or 4:21pm Eastern waits for the next day's summary.
- A project-type approval and a launch approval on the same day do not interfere. Each follows its own form and the tenant type stored at approval.
- The same person can hold an intern role on both farms and a director role on a team they launched. Each farm sign-in uses the roles on the teams that farm administers. The working team's role decides `/admin`.
- A signed-in person returns to `/` on `w3rd.io`, `foid.farm`, or `fee.farm`. The homepage is shown. The sign-in landing does not run again.
- A shelved application, and a submitted application older than the summary window, stay on `/admin`. The daily mail does not repeat them.
- A person with no role signs in on a paused or closed farm. The homepage is shown, and no intern role is added. A member or director of that farm still reaches `/admin`.
- Saving a tenant domain that equals an admin host, or saving an admin host that equals a tenant domain, is refused. The CRM host is refused in both fields.
- A closed project is omitted from ordinary lists and from the admin home. Its working records stay.
- The superadmin's platform list remains `/admin/teams`. Opening `/admin` does not replace that list, and opening `/admin/teams` does not become the working team's settings. Those settings are `/admin/team`. Spec 001 calls this account the operator. A director of W3RD frens sees the same unfinished-work dashboard as the superadmin while working in W3RD frens, and does not gain that platform list.
- A member of W3RD frens who is not a director opens the dashboard. Unfinished work from every other team is omitted, including the team name.
- A director of W3RD frens opens an unfinished item from the dashboard for an open team where they have no role. They become a director of that team, not its chairman, and any member or intern role they already held there is replaced. The role remains after the item is finished. A guessed address for a team that is not that item does not grant the role. A paused or closed team is not on the dashboard and does not gain this director.
- A join for a team with no farm host finishes on `w3rd.io` for a person who is not on W3RD frens. The response ends the session and shows that team's custom landing page. The page has no admin records. Opening the site again shows the public welcome. An invitation to W3RD frens still finishes inside the CRM.
- X sign-in returns a handle already stored as another user's username. The signing-in user keeps that handle. The other user's username becomes `{handle}-{their user id}` until their next X sign-in. The superadmin seat stays on the same X account id.
- Two unfinished items are on the W3RD frens dashboard. The one whose tenant has the higher priority is first. Equal priorities show the older item first. An item with no tenant sorts as priority 10. A farm's admin home does not use this order.
- A pasted repository with an extra path, a query, or a host other than GitHub is refused and is not stored.
- The project constitution is the rules of that engagement. It is a different document from this product's constitution.
- An unknown host, and a host that is only a team's CRM address or a tenant's public domain, selects no team and does not confirm that a team exists.
- A child team of `foid.farm` is opened on `fee.farm`. The product does not offer that team and does not confirm it. The same person can open it on `foid.farm`. On `w3rd.io` it can be opened by a person on W3RD frens who belongs to it, and by the superadmin.
- The director of a child team tries to turn enrollment open, add a login blurb, or set an admin host. The product refuses. The display name, short name, CRM address, and join landing message can still be changed. A short name already used by another team is refused.
- Two launch applications use the same team name and different short names. Both can be approved. Two applications that ask for the same short name cannot both create a team. The director of the later one can set a free short name and then approve. Approving the taken short name creates nothing. The applicant cannot edit the short name after submit.
- `www` in front of an admin host is not a second admin host. The product answers the bare host.
- A verification link does not enroll anyone on an invite-only team.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The admin home MUST be `/admin` for the team the person is working in. The role on the working team decides that page. A member or a director of the working team MAY open `/admin`. A person whose role on the working team is intern and who opens `/admin` MUST arrive at `/account`, and the admin records MUST NOT be shown. An intern role on the farm MUST NOT remove access to a child team where that person is a member or a director. `/` MUST be the homepage of the host for a guest and for a signed-in person. Opening `/` MUST NOT redirect. On `w3rd.io` the homepage MUST be the public welcome, including the headline "CRM run by W3RD Smith". On a farm the homepage MUST be that farm's landing page.
- **FR-002**: `/admin` MUST list, for the working team, submitted applications that are still waiting, including those older than the daily summary window, shelved applications, approved applications still waiting to join, active projects, and tenants with or without a domain. A director MUST also see open invitations. Another team's records MUST NOT appear, except on the W3RD frens dashboard in FR-046. A person whose role on the working team is intern MUST NOT see this page. This list is the backlog. The daily summary is not a second copy of it. On `w3rd.io`, when the working team is W3RD frens, this list is the dashboard in FR-046.
- **FR-003**: The menu for a member or a director MUST offer Admin, Applications, Tenants, Projects, and Records. It MUST offer People to members and directors. It MUST offer Invitations and team settings to directors. It MUST offer account to every signed-in person. It MUST offer tenant approval only to a director of W3RD frens, on `w3rd.io`. It MUST offer the platform team list only to the superadmin, at `/admin/teams` on `w3rd.io`.
- **FR-004**: On `w3rd.io` the menu MUST show the working team's name and the person's role, and it MUST offer a switch among every open team that person belongs to when there is more than one. On a farm the menu MUST offer only that farm and the open child teams created by that farm's approved launch applications, and only those the person belongs to. A team created on the other farm MUST NOT appear. Closed teams and paused teams MUST stay out of the switch on a host that is not that team's own admin host. On a paused or closed farm's own host, a current member or director MUST still be able to open `/admin` for that farm. The sign-in landing in FR-008 runs only when X sign-in finishes. A later request for `/` MUST show the homepage.
- **FR-005**: `/account` MUST let the signed-in person change their display name and MUST show the contact email and the linked X account. The contact email and the X account MUST stay as they are. On an open farm it MUST link an intern, a member, and a director to `/apply` and show that person's launch application for that farm.
- **FR-006**: `w3rd.io` MUST be the CRM host. A session there MUST be limited to a director, member, or intern of W3RD frens, and that person MUST be able to manage every open team they belong to. The superadmin on `w3rd.io` MUST be able to manage every team. `foid.farm` and `fee.farm` are the farm admin hosts. Each farm MUST be able to administer its own team and the child teams created when that farm approves a launch application, and MUST NOT administer any other team. A child team MUST NOT have an admin host of its own. A team's CRM address MUST NOT select a team. A tenant's bare domain MUST NOT select a team. Any other host MUST select no team and MUST NOT confirm that a team exists. Most people use a farm and MUST NOT receive a session on `w3rd.io`.
- **FR-007**: Anyone who opens `/` on `foid.farm` or `fee.farm` MUST see that farm's landing page, including the farm's name, its login blurb, and a link to `/login`. `/login` on a farm MUST show that farm's login blurb and the X button. `/login` on `w3rd.io` MUST show the W3RD frens login blurb and the X button. A person who is already signed in and opens `/login` MUST see that page and MUST NOT be redirected. Each blurb is stored on that team.
- **FR-008**: After X sign-in, an invitation or a join already in progress MUST finish first. Otherwise the landing is judged on the teams this host administers. A person who is a member or a director of the remembered team arrives at `/admin` for that team. Otherwise a person who is a member or a director of exactly one such team arrives at `/admin` for it. Otherwise a person who is a member or a director of the farm arrives at `/admin` for the farm. Otherwise a person who is a member or a director of more than one child team arrives at `/account`, and the menu lists those teams. A person whose only roles on those teams are intern arrives at `/account`. This landing MUST NOT run on a later visit to `/` or `/login`. A sign-in on one host MUST NOT sign the person in on another host.
- **FR-009**: Team type MUST remain ordinary or founded. Enrollment MUST be invite-only or open, independent of team type. `foid.farm` and `fee.farm` MUST be open. `w3rd.io` MUST stay invite-only. A team created from a launch application MUST be founded and invite-only.
- **FR-010**: On an open farm, X sign-in that includes an email MUST create the user when that X account is new, MUST store that email, and MUST add the intern role when the person has no role on that team. It MUST NOT replace a member or director role. A second sign-in MUST NOT create a second user or a second role. A paused or closed team MUST NOT gain a new intern. A person with no role who signs in on that paused or closed host MUST return to the homepage, and a new X account MUST NOT become a user. A current member or director of that farm MUST still reach `/admin`. An existing intern MUST still reach `/account`. `w3rd.io` MUST NOT create a user for an X account that has no invitation, no join, and no existing user.
- **FR-011**: When X sign-in on an open farm returns no email, the person MUST arrive at `/apply/email` and no user MUST be created yet. Submitting an email there MUST send one verification message to that address. The link MUST be single-use and MUST expire 24 hours after it is sent. Opening a live link MUST create the user with that email and the X account from the attempt, adding the intern role when they have none, and MUST then send them to `/account`. When that X sign-in is gone, the link MUST start X sign-in and MUST create the account only for the same X account. An email already held by a different X account MUST NOT be taken. `/apply` and `/apply/email` on `w3rd.io` MUST refuse and MUST send no message.
- **FR-012**: `/apply` on an open farm MUST be available to a signed-in intern, member, or director of that team. A guest MUST arrive at `/login`. The form MUST ask for a team name, a short name, and a pitch, and MUST NOT ask for the person's name or email. The stored application MUST copy the person's name and email from the account and MUST store the team name, short name, and pitch. A display name already used by another team MUST be allowed. A short name already used by any team MUST be refused and MUST NOT be stored.
- **FR-013**: A launch tenant MUST belong to the farm's team, MUST be the founding type, and MUST have no public bare domain. The public niche form MUST NOT answer for it. One person MUST have at most one submitted or shelved launch application on that farm. While that person has a child team from that farm that is not closed, including a paused child team, `/apply` MUST store nothing further. The other farm is a separate application.
- **FR-014**: The director MUST be able to replace the short name on a submitted or shelved launch application before approving it. The replacement MUST be unique across teams or the change is refused. The applicant MUST NOT change the short name after submit. Approving a submitted or shelved launch application whose short name is free MUST create one founded, invite-only team with the submitted display name and the short name then stored, MUST make the applicant its chairman and a director, MUST leave their farm role in place, MUST mark the application joined, and MUST store the approving director and the time. It MUST NOT send a join message and MUST NOT add a suffix on its own. If the stored short name is taken, approval MUST refuse and MUST leave the application submitted. The same person and the same farm MUST NOT produce a second team while their child team from that farm is not closed. After that child team is closed, a new approved launch MAY create another team, and the closed team MUST stay stored. A paused child team still blocks the second team. The new team MUST have no admin host and MUST be administered on the farm that approved it and on `w3rd.io`. Decline MUST store the director and the time, MUST create no team, and MUST send no message. A declined applicant who has no unclosed child team from that farm MAY apply again.
- **FR-015**: The director MUST be able to shelve a submitted application from that application's page. Shelving MUST store the director and the time, MUST send no join message, and MUST create no account. A shelved public application MUST keep that email from starting another niche application on that tenant, and the public form MUST show "This application has already been submitted and is in the approval process." A shelved launch application MUST keep that person from starting another launch application on that farm.
- **FR-016**: The director MUST be able to approve or decline a shelved application. Decline of a public application MUST allow that email to apply again. Approve of a public application MUST follow the tenant type in force at that approval. A started application MUST NOT be shelved, approved, or declined.
- **FR-017**: The application list MUST be openable as the full list, the waiting list, the shelved list, and the decided list. Waiting means submitted. Shelved means shelved. Decided means approved, declined, accepted, or joined.
- **FR-018**: The first time an application becomes submitted, one receipt MUST be sent to the application email. The sentence MUST be "We received your application to {name}. It is in review." For a niche application, `{name}` MUST be that tenant's display name, and the receipt MUST NOT name the team. For a launch application, `{name}` MUST be that farm's display name, and the receipt MUST NOT name the requested team. The receipt MUST NOT include an admin link or a sign-in link. A later post, a shelve, a decline, and a project acceptance MUST NOT send another receipt.
- **FR-019**: At 4:20pm US Eastern local time, including the summer hour, every current director of an open team MUST receive one summary when that team has at least one application that became submitted in the previous 24 hours and is still submitted. The window starts at 4:20pm Eastern on the previous date and includes every submission from that moment until, but not including, 4:20pm Eastern on this date. Members, interns, and applicants MUST NOT receive the summary.
- **FR-020**: The summary MUST group those applications by tenant and MUST include the applicant name, email, the answers that form collected, the submitted time, and a link to that application's page. Applications that are shelved, approved, declined, accepted, or joined by send time MUST be omitted. Submitted applications older than the window MUST be omitted from the mail and MUST remain on `/admin`. A team with nothing still submitted inside the window MUST receive no summary. A link for a farm or for a child team of that farm MUST open on that farm and select that team. A link for any other team MUST open on `w3rd.io`.
- **FR-021**: Opening a summary link MUST sign the person in with X when they are not signed in, MUST select the application's team when they belong to it, and MUST show that application. Approve and shelve happen on that page. A person who does not belong to the team MUST be refused without the application's details or the team's name.
- **FR-022**: A team MUST be summarized once for an Eastern date. A run before 4:20pm Eastern MUST send nothing for that date. A later run on the same Eastern date MUST send the summary if it has not been sent. A missed earlier date MUST NOT be sent later. A paused or closed team MUST NOT receive that day's summary.
- **FR-023**: The director MUST be able to set a niche tenant's type to project. Approval of a submitted or shelved niche application MUST follow the tenant type in force at approval and MUST store that type on the application. A launch application MUST follow FR-014 even though its tenant type is founding.
- **FR-024**: Project approval of a niche application MUST create one project on the application's team, MUST mark the application accepted, and MUST store the approving director and the time. It MUST NOT create a user, add a role, send a join message, or create a team. A second approval of the same application MUST NOT create a second project.
- **FR-025**: Public member approval and public founding approval MUST remain the spec 002 outcomes and MUST NOT create a project. A later change to the tenant type MUST affect only applications approved after the change.
- **FR-026**: After a niche application is accepted as a project, that email MUST be allowed to start a new niche application for that tenant. The accepted application and its project MUST stay.
- **FR-027**: A project MUST belong to one team. Its type in this feature MUST be external. It MUST have a name and a short name unique on that team. Its address MUST be the project id. It MUST be active, paused, or delivered. It MAY name one tenant and one application. One application MUST produce at most one project. A short name already used on that team MUST be a field error when the director saves the project form, and the earlier project MUST stay unchanged. That collision MUST NOT refuse project approval.
- **FR-028**: An external project MUST store a contact name and a contact email. Those values MUST NOT create a user or a role. A project created from a niche application MUST start with the applicant's name and email, with the brief as its description, and with a short name made by trimming and lowercasing that applicant name the way a team short name is stored. When that short name is already a project on the team, approval MUST still create the one project and MUST store a different short name that is unique on the team and that the director can replace.
- **FR-029**: A project MAY store one repository as `owner/name`, such as `drewroberts/website`. A pasted `https://github.com/drewroberts/website` MUST be stored as that slug. The project's repository and the tenant's site repository MUST stay independent.
- **FR-030**: A project MUST store a description, a project constitution, and MVP requirements as text the director can edit. It MAY store one target date. It MUST store when it was opened and, when delivered, when it was delivered.
- **FR-031**: The director MUST be able to open a project with no application, edit a project, pause it, mark it delivered, return it to active, and close it. Closing MUST keep the project and MUST omit it from ordinary lists. A member MUST be able to view an open project of the working team and MUST NOT be able to change it. An intern MUST NOT open it.
- **FR-032**: A working record MAY name one project of its team. Viewing and editing that record MUST follow spec 001 for members and directors. An intern MUST NOT open the admin record.
- **FR-033**: The director of a farm MUST be able to set that farm's enrollment and its login blurb from `/admin/team`. The director of the primary team MUST be able to set that team's login blurb from `/admin/team` on `w3rd.io`. The director of a launched child team MUST be able to change its display name, its short name, its CRM address, and its join landing message from `/admin/team` while working in that child team on the farm that created it, or on `w3rd.io` when that director also holds a W3RD frens session or is the superadmin. That short name MUST stay unique across teams. Enrollment for a child team MUST stay invite-only. A child team MUST NOT gain an admin host or a login blurb. An admin host MUST be one bare hostname, unique across the product, and different from the CRM host, from every tenant domain, and from every other admin host. A tenant domain MUST be refused when it equals an admin host or the CRM host. A name that starts with `www`, or that includes a scheme or a path, MUST be refused. `foid.farm` and `fee.farm` are prepared as those hosts.
- **FR-034**: The addresses a person opens MUST be:

| Place | Address | Who can open it |
| --- | --- | --- |
| Public welcome | `/` on `w3rd.io` | Everyone. Signed-in people see the same welcome. Opening it does not redirect. |
| Farm landing | `/` on `foid.farm` or `fee.farm` | Everyone. Signed-in people see the same landing page. Opening it does not redirect. |
| Login | `/login` | Everyone on each of the three hosts. A signed-in person sees the blurb and the X button. The role redirect runs only when X sign-in finishes. |
| Account | `/account` | The signed-in person. |
| Launch form | `/apply` | A signed-in person on an open farm. A guest goes to `/login`. |
| Email verification | `/apply/email` | A person on an open farm whose X sign-in returned no email. |
| Admin home | `/admin` | A member or a director of the working team. A person whose role on that team is intern goes to `/account`. |
| Applications | `/admin/applications` and `/admin/applications/{application}` | A member or a director. The waiting, shelved, and decided lists are views of the list. |
| Tenants | `/admin/tenants` and `/admin/tenants/{tenant}` | A member or a director. Editing stays with the director. |
| Projects | `/admin/projects`, `/admin/projects/create`, `/admin/projects/{project}`, and `/admin/projects/{project}/edit` | A member or a director may view the list and an open project. Create and edit stay with the director. |
| Records | `/admin/team-records` and `/admin/team-records/{record}` | A member or a director may view. Adding and editing stay with the member and the director. |
| People | `/admin/memberships` | Members and directors. |
| Invitations | `/admin/invitations` | Directors. The link in an invitation message still opens the invitation itself so a person who is not yet a member can accept it. |
| Working team | `/admin/team` | The director of the team they are working in. |
| Teams | `/teams` and `/teams/{team}` | The existing team pages on `w3rd.io` for a person who is creating a team or accepting the teams they belong to. |
| Approve a tenant | `/admin/tenant-approvals/create` | A director of the admin team, on `w3rd.io`. |
| Platform teams | `/admin/teams` | The superadmin, on `w3rd.io`. |

- **FR-035**: Every message this product sends MUST use the from name W3RD Smith and the address `smith@W3RD.io`. That includes the receipt, the verification message, the director summary, a join message, and an invitation. This feature MUST NOT create a user for that address and MUST NOT read replies sent to it. W3RD Smith is the CEO of every team and MUST NOT be stored as a chairman, a CMO, or a director.
- **FR-036**: The stored team role that spec 001 calls `owner` MUST be `director`. The directors of a team are its Bored of Directors. Members and interns stay as they are. The last director MUST NOT be demoted. The repository owner who accepts a specification is not a team director.
- **FR-037**: Every team MUST have `chairman_id`, one user, and that user MUST be a director of that team. Setup MUST make the superadmin the chairman of W3RD frens. Creating a team, approving a launch, and finishing a public founding join MUST set `chairman_id` to that person and MUST give them the director role. Only the current chairman MAY name another director as chairman. A chairman MUST NOT be demoted or removed until the chair has moved. Deleting a user who is chairman of any team MUST be refused. `founded_by_user_id` is not a column.
- **FR-038**: `cmo_id` MAY name one user who is already a member or a director of that team. Empty means the chairman holds the marketing seat. The product MUST NOT copy `chairman_id` into `cmo_id`. Clearing the seat, or removing that person from the team, returns the seat to the chairman. The seat MUST NOT add a role or a permission.
- **FR-039**: The source team MUST be derived and MUST NOT be stored. A founded team, including a launched child, uses the team that owns `source_tenant_id`. Every other team except W3RD frens uses W3RD frens. W3RD frens has no source team. `source_tenant_id` stays the tenant whose application created a founded team.
- **FR-040**: `primary_tenant_id` MAY name one tenant that belongs to the team. A team MAY have none. A launch tenant, and any tenant with no public domain, MUST NOT be chosen. The pointer MUST NOT select an admin host. Closing that tenant clears the pointer.
- **FR-041**: X sign-in on `w3rd.io` MUST leave a session only when the user is a director, member, or intern of W3RD frens, or when an invitation to W3RD frens is finishing. A join already in progress for a team with no farm host MAY finish. When that person is not a director, member, or intern of W3RD frens, the response MUST end the CRM session and MUST show the landing page in FR-048. A person with no role on W3RD frens MUST sign in on a farm host.
- **FR-042**: The superadmin is the prepared account whose `provider_id` is the X account that first signed in with the handle `drewroberts`. On `w3rd.io` that user MUST be able to open and manage any team without a role on it. On a farm host that user MUST be limited to teams they belong to. A later change of the X handle MUST update `username` and MUST NOT move the superadmin seat. Other directors of W3RD frens are not superadmins.
- **FR-043**: `users.username` MUST stay empty until an X sign-in has stored `provider_id`. It MUST then be that X handle, lowercase, without `@`, and unique. The person MUST NOT type a different username. The next X sign-in MUST replace it with the handle X returns. When that handle is already another user's username, the signing-in user MUST take it. The other user's username MUST become `{handle}-{their user id}`, lowercase. If that temporary value is already taken, `{their user id}` MUST be appended again until the value is free. The temporary username MUST remain until that other user's next X sign-in, which replaces it with the handle X returns for them and MUST follow this same rule if that handle is taken. The change MUST keep both rows unique. It MUST NOT send mail, MUST NOT move the superadmin seat, and MUST NOT change an application's stored `x_username`. `users.name` remains the display name edited on `/account`.
- **FR-044**: `tenants.priority` MUST be an integer from 1 to 100, required, default 10. A higher number means a later agent may spend more LLM tokens on that tenant. It is not an estimate of effort and it is not a deadline. Only a director of W3RD frens MAY edit it, including while working in another team. A posted value from anyone else MUST be refused. Members of W3RD frens MAY see it. Other teams MUST NOT see it. A tenant with no repository is still stored with a priority, and agents skip it until it has a repository. This repository is not a tenant and this number does not rank it.
- **FR-045**: The prepared primary team MUST be named W3RD frens with short name `w3rd-frens`. The prepared farm teams are Foid Farm at `foid.farm` and Fee Farm at `fee.farm`. Application code MUST NOT contain those hostnames. Foid Farm and Fee Farm MUST source to W3RD frens by FR-039.
- **FR-046**: On `w3rd.io`, when the working team is W3RD frens, `/admin` MUST be that team's dashboard. It MUST track the KPIs of unfinished human work and MUST lead with that work. For the superadmin, and for every director of W3RD frens, the unfinished work MUST include every open team: waiting and shelved applications, approvals still waiting to join, active projects, and open invitations. A member of W3RD frens who is not a director MUST see only W3RD frens's own unfinished work and MUST NOT see another team's name on that dashboard. A director of W3RD frens is not the superadmin. The platform list at `/admin/teams` MUST stay the superadmin's. The page MUST NOT add a second store or a second priority column. On this dashboard the unfinished items MUST be ordered by `tenants.priority` descending, then oldest first, then lower id. An application uses its tenant's priority and `submitted_at`. A project uses its tenant's priority, or 10 when it names no tenant, and the time it was opened. An open invitation uses 10 and the time it was created. `tenants.priority` remains the later agents' token weight. It is still not an effort estimate and not a deadline. Other admin homes MUST NOT use this order. When the working team is not W3RD frens, `/admin` stays that working team's own admin. A farm host's `/admin` MUST stay that farm's own team admin. An intern of W3RD frens MUST NOT open the dashboard.
- **FR-047**: When a director of W3RD frens opens an unfinished item that FR-046 lists for an open team where they have no director role, the product MUST assign them the director role on that team, MUST leave `chairman_id` and `cmo_id` unchanged, MUST make that team the working team, and MUST show the item. An existing member or intern role on that team MUST be replaced by director. The role MUST remain after the item is finished and MUST be removable only by the normal membership actions. A request that is not that dashboard item, including a guessed address, MUST be refused and MUST grant no role. A paused or closed team MUST NOT gain a director this way. A member of W3RD frens who is not a director MUST NOT gain a role this way. The superadmin MAY still open a team from `/admin/teams` without gaining a role. Opening a dashboard item as a director of W3RD frens, including when that person is also the superadmin, MUST grant the director role.
- **FR-048**: A team with no admin host MAY store a join landing message. A director of that team MUST be able to edit it from `/admin/team`. A team with an admin host MUST NOT store one, and a posted value MUST be refused. The response that finishes a no-farm-host join for a person who remains outside W3RD frens MUST render that message, MUST name the team, and MUST show no admin records and no other team's records. An empty message MUST show "You joined {team display name}." The session MUST be gone when the response is sent. A later visit to `w3rd.io` MUST show the public welcome to a guest. This page MUST NOT replace an invitation to W3RD frens, and it MUST NOT replace a join that finishes on a farm host.

### Key Entities

- **W3RD frens**: The primary team. Display name W3RD frens, short name `w3rd-frens`. Its directors, members, and interns are the only people who can hold a session on `w3rd.io`. It has no source team.
- **Bored of Directors**: The directors of one team. The name is the product's Bored Ape pun on a board of directors. Sentences and errors say director.
- **Chairman**: The required `chairman_id` user. Always a director. Not the CEO.
- **CMO**: The nullable `cmo_id` user, the chief marketing officer. Empty means the chairman holds the seat.
- **Superadmin**: The prepared account linked to the X account id that first verified as `drewroberts`. On `w3rd.io` this user can manage every team.
- **Admin home**: The signed-in page at `/admin` for one working team. Members and directors use it. Interns do not. It is not the superadmin's platform list. On `w3rd.io`, while the working team is W3RD frens, this page is the dashboard. The superadmin and every director of W3RD frens see unfinished projects, approvals, and other human-in-the-loop items from every open team. A member who is not a director sees W3RD frens only.
- **Account**: The signed-in person's display name, contact email, and linked X account. This feature changes only the display name.
- **Homepage**: `/` on the host. On `w3rd.io` it is the public welcome. On a farm it is that farm's landing page. Guests and signed-in people can open it. The sign-in landing does not run again there.
- **Admin host**: The bare hostname of a farm. `foid.farm` is Foid Farm and `fee.farm` is Fee Farm. Each one administers that farm and the child teams that farm's approved launch applications created. It is not the team's CRM address and it is not a tenant's public domain. A tenant domain cannot reuse it. A child team has no admin host.
- **Source team**: Derived. The team that owns `source_tenant_id` when that column is set. Otherwise W3RD frens, except for W3RD frens itself.
- **Primary tenant**: The optional `primary_tenant_id`. The team's main public tenant. Not the launch tenant and not the admin host.
- **Priority**: `tenants.priority`, from 1 to 100, default 10. Only a director of W3RD frens edits it. Higher means more later agent attention. Other teams do not see it.
- **Login blurb**: The short text stored on a team. `w3rd.io` shows the W3RD frens blurb on `/login`. A farm shows its own blurb on `/` and on `/login`.
- **Enrollment**: Invite-only or open. Independent of team type. Open enrollment on a farm adds the intern role at sign-in. A launched team starts invite-only.
- **Application**: The spec 002 application, with the added outcomes and the launch form. Shelved means the director parked a submitted application. Accepted means a project approval finished it. Joined on a launch application means the team was created. The type stored at approval is member, founding, or project. A launch application also stores the requested team name, the requested short name, and the pitch, and the user who submitted it. The short name must be unique across teams. The display name may be shared. A public niche application still has no user until a join creates one.
- **Launch tenant**: The founding tenant on a farm through which signed-in people ask to launch a team. It has no public bare domain.
- **Project**: External work kept for one team. It has a name, a short name unique on that team, a type of external, and a status of active, paused, or delivered. People open it by its id. It may name one tenant and one source application. It stores the contact name, the contact email, an optional repository as `owner/name`, a description, a project constitution, the MVP requirements, an optional target date, the time it was opened, the time it was delivered, and the person who opened it. Approval stores a short name from the applicant's name and still creates the project when that short name is taken. Closing it keeps it and removes it from ordinary lists. The contact is not a user.
- **Receipt**: One message to the application email when the application first becomes submitted. A niche receipt names the tenant's display name. A launch receipt names the farm's display name. It says the application was received and is in review.
- **Verification message**: One message to an email address entered at `/apply/email`. Its link finishes creating the user from the X sign-in that returned no email.
- **Director summary**: One daily message to each current director of an open team that still has applications submitted during the previous 24 hours ending at 4:20pm Eastern local time and still submitted at send time. Shelved applications and older submitted applications stay on `/admin` and are not in the mail. A farm or its child team links to that farm. Any other team links to `w3rd.io`. The message is from W3RD Smith at `smith@W3RD.io`, as is every other message.
- **Working record**: The spec 001 record. It may also name one project of its team. Members and directors open it under `/admin`. Interns do not.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A member or a director can open `/admin` and see only the working team's waiting applications, including older submitted ones, shelved applications, tenants, and active projects on the first screen. A person whose role on the working team is intern and who opens `/admin` arrives at `/account` without those records. An intern on a farm who is a director of a child team can open that child's admin.
- **SC-002**: A guest and a signed-in person can open `/` on `w3rd.io` and read the public welcome, including "CRM run by W3RD Smith". A guest and a signed-in person can open `/` on `foid.farm` and on `fee.farm` and read that farm's landing page. Neither visit redirects.
- **SC-003**: A guest can open `/login` on `w3rd.io` and see the W3RD frens blurb and the X button. A guest can open `/login` on each farm and see that farm's blurb and the X button. A sign-in on one host leaves the person signed out on the other two.
- **SC-004**: A new X sign-in on an open farm creates one user and one intern role. A repeated sign-in creates neither a second user nor a second role. An unknown X sign-in on `w3rd.io` creates no user.
- **SC-005**: An X sign-in on a farm that returns no email creates no user until the person opens the verification link from `/apply/email`. After that link, exactly one user exists with that email and that X account.
- **SC-006**: A signed-in person can submit one launch application on a farm, and approval of it creates exactly one founded invite-only team, makes that person its chairman and a director, leaves the farm role in place, and sends no join message. That director can administer the new team on the farm that approved it and cannot administer it on the other farm. They can administer it on `w3rd.io` only when they also belong to W3RD frens or are the superadmin. A second team is refused while the first is open or paused. After the first is closed, a new approval can create another team.
- **SC-007**: A director can shelve a submitted application and later approve or decline it from that application's page, and the applicant receives no message from the shelve itself.
- **SC-008**: An applicant receives exactly one receipt when the application first becomes submitted, and receives none for a repeated submit. A niche receipt names the tenant. A launch receipt names the farm.
- **SC-009**: On a day with applications still submitted from that window, each current director of that open team receives one summary after 4:20pm Eastern local time. On a day with nothing still submitted in the window, they receive none, even when shelved or older submitted applications remain on `/admin`. A second preparation of the same day's summary sends nothing further.
- **SC-010**: Approving one project-type niche application creates exactly one project, including when the starting short name is already used on that team, and adds no user, no role, and no team. Approving one member-type niche application still follows the member join and creates no project.
- **SC-011**: A director can open a project by hand, store `drewroberts/website` from either the slug or the GitHub address, edit the project constitution and the MVP requirements, mark it delivered, and close it while the closed project remains on record.
- **SC-012**: A person working in another team cannot see a project's contact, constitution, or repository, and cannot see another team's admin home, except for the unfinished items the W3RD frens dashboard names for a director of W3RD frens or the superadmin. A host that is not `w3rd.io`, `foid.farm`, or `fee.farm` shows no team.
- **SC-013**: Every receipt, verification message, director summary, join message, and invitation shows the from name W3RD Smith and the address `smith@W3RD.io`.
- **SC-014**: Every team has a chairman who is a director. W3RD frens is the primary team and its chairman is the superadmin. Foid Farm and Fee Farm source to W3RD frens. A launched child sources to its farm. A person who is not on W3RD frens cannot finish a normal sign-in on `w3rd.io`.
- **SC-015**: After X links an account, `username` matches that handle. A later handle change updates `username` on the next sign-in and leaves the superadmin on the same X account id. When that handle is already stored for another user, the signing-in user has the handle and the other user's username is `{handle}-{their user id}` until that other user signs in with X again.
- **SC-016**: A new tenant has priority 10. A director of W3RD frens can change it to another integer from 1 to 100. A director of Foid Farm or Fee Farm cannot, and that team does not see the number.
- **SC-017**: On `w3rd.io`, a director of W3RD frens, and the superadmin, working in W3RD frens can open `/admin` and see unfinished approvals, active projects, and the other urgent items from every open team, with the counts of that work, ahead of completed work. A member of W3RD frens who is not a director sees only W3RD frens and does not see the other team's name. The same director working in another team sees that team's admin. A farm's `/admin` stays that farm's own team admin. An intern of W3RD frens still arrives at `/account`. The platform list stays the superadmin's.
- **SC-018**: A director of W3RD frens who opens a waiting application from that dashboard for an open team where they were only an intern becomes a director of that team, keeps that role after the application is decided, and does not become its chairman. A guessed address for another team grants no role. A member of W3RD frens who is not a director receives a refusal and gains no role.
- **SC-019**: A person who is not on W3RD frens finishes a join on `w3rd.io` for a team with no farm host. The response has no CRM session, names that team, and shows the saved landing message, or "You joined {team display name}." when the message is empty. The page shows no admin records. The next request to `w3rd.io` is the public welcome. An invitation to W3RD frens still leaves a session.
- **SC-020**: On the W3RD frens dashboard, an unfinished item for a tenant with priority 20 appears before one for a tenant with priority 10. Two items with the same priority appear with the older one first. A project with no tenant sorts as priority 10. A farm's `/admin` does not use this order.

## Assumptions

- On `w3rd.io`, the W3RD frens admin home is a dashboard. It tracks KPIs. The superadmin and every director of W3RD frens see unfinished projects, approvals, and other human-in-the-loop items from every open team. A member who is not a director sees W3RD frens only. Opening one of those items gives that director the director role on that team and does not change its chairman. Those directors are not superadmins. Farm admin screens stay the farm's own team admin. On the W3RD frens dashboard, `tenants.priority` orders the unfinished items, highest first, then oldest. It is still the later agents' token weight, not an effort estimate, and not a deadline.
- The CRM host is `w3rd.io`. A session there belongs to W3RD frens. A director, member, or intern of W3RD frens can manage the open teams they belong to. The superadmin can manage every team. The farm hosts are `foid.farm` and `fee.farm`. Each farm manages itself and the child teams its approved launch applications created. Most people use a farm and do not sign in on `w3rd.io`.
- A farm landing page uses the farm's display name and the same login blurb as that farm's `/login`. It is not a second piece of copy. The sign-in page on `w3rd.io` uses the W3RD frens login blurb. Signed-in people see those same homepages when they return to `/`.
- The verification link lasts 24 hours and works once. The sentence is "Confirm {email} to finish your account for {team display name}."
- The receipt sentence is "We received your application to {name}. It is in review." `{name}` is the tenant display name for a niche application and the farm display name for a launch application.
- "4:20pm est" means 4:20pm Eastern local time, including the summer hour. The previous 24 hours end at that moment. A submission at exactly 4:20pm waits for the next day. The mail is that window only. `/admin` keeps the older submitted rows and the shelved rows.
- Approve and shelve are actions on the application page after the director is signed in with X. The summary links there. It is not the backlog.
- A project form is a niche tenant whose type is project. The director does not choose a different outcome on a single application.
- A launch form is the founding tenant on an open farm. Approval creates the team immediately because the applicant is already signed in.
- The first project type is external. A later specification may add another type. This feature does not add one.
- An external project's contact name and contact email are required. They are copied from the niche application when the project comes from one, and the director can edit them afterward.
- A project opened by hand is in this feature. It has no application. Its tenant is optional.
- Accepting a project sends the contact no further message. The receipt, when the application was submitted, is the message the applicant already has.
- The tenant's site repository and the project's repository are separate. This feature does not manage the codebase beyond storing the one slug.
- The admin section uses the dark presentation the product already has. A light presentation is not part of this feature.
- Invitation, join, and summary links for a farm or for a child team of that farm use the farm host. Links for every other team use `w3rd.io`.
- Every message is sent as W3RD Smith `<smith@W3RD.io>`. That address is the product's correspondence address. It is not a user in this feature, and replies to it are not read here.
- Tenant type stays member, founding, or project. It is the approval outcome. It does not mark an apex served by this product or an external AHA repository. A farm is a team admin host. An external AHA tenant has a bare domain and may store one repository slug. A launch tenant has no public domain.
- An email address returned by X is trusted. Only a missing email is verified through `/apply/email`.
- Spec 001 and spec 002 stay in force for every behavior this specification does not change. Where this specification names a host, an enrollment rule, an intern's admin access, a launch form, or a project approval, this specification is the later one.
