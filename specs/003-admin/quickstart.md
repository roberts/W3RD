# Quickstart: Admin

Validation guide for [plan.md](plan.md). Table shapes are in [data-model.md](data-model.md). HTTP results are in [contracts/](contracts/).

Spec 003 is still Draft. These scenarios are the proof list for implementation. They are not written, and the application is not changed, until the repository owner accepts the spec. This command does not add `tasks.md`.

## Prerequisites

- Postgres available to the application, the same database as spec 001.
- Spec 001 and spec 002 behavior in place: W3RD frens, the superadmin, X sign-in, tenants, the public niche form, and join offers. The team role in this feature is `director`.
- `APP_KEY` set. The verification link is signed.
- `MAIL_FROM_NAME` and `MAIL_FROM_ADDRESS` set. Tests read the configured pair. Production and `.env.example` use W3RD Smith and `smith@W3RD.io`.
- Tests use `mail::fake` and `app.travel_to`.

## Setup

There is no farm seeder. A test, or a manual check, creates the farm as rows:

1. Create a team on the CRM host.
2. Approve a founding tenant onto that team with no public domain.
3. On `/admin/team` on the CRM host, set `admin_host`, `enrollment` to `open`, `login_blurb`, and `launch_tenant_id`.

Use a bare hostname that is not `CRM_HOST` and not a tenant domain. Application code does not contain `foid.farm` or `fee.farm`.

Nothing in this feature is shipped, so the create migrations are edited in place. `000000` gains `username`. `000003` gains `chairman_id`, `cmo_id`, `enrollment`, `admin_host`, `login_blurb`, and `join_landing`. `000008` gains `priority` and, after tenants exist, `teams.primary_tenant_id` and `teams.launch_tenant_id`. `000009` becomes the partial unique index on `(chairman_id, source_tenant_id)`. Application, project, record, summary, and verification columns stay forward migrations `000013` through `000018`. There is no `000019`. `migrate:fresh` is not part of this work.

## Commands

`--no-fail-fast` is a Cargo flag and comes before `--`.

```bash
cargo test --no-fail-fast --test admin --test account --test launch --test projects --test application_summaries --test forms --test applications --test team_address
cargo clippy --all-targets -- -D warnings
```

The five new targets are the proof files named in the plan. `forms`, `applications`, and `team_address` are the existing targets this feature changes. `tests/forms.rs` today expects no mail on niche submit. After implementation it expects the one receipt in [contracts/mail.md](contracts/mail.md).

This guide does not click the UI. The screens are Jinja, and there is no browser check in this plan.

## Scenarios

1. **Admin home and homepage.** As a member or director of the working team, open `/admin` and see only that team's waiting applications, including older submitted ones, shelved applications, approved-and-not-joined applications, active projects, and tenants. A director also sees open invitations. An intern of the working team who requests `/admin` arrives at `/account` with none of those names. An intern of the farm who is a director of a child team still sees that child's admin. Open `/` as a guest and again while signed in. Both visits show the homepage and neither redirects. On the CRM host the homepage includes `CRM run by W3RD Smith`. The role redirect runs only when X sign-in finishes. A person who is not on W3RD frens gets no session on that host. The superadmin on that host can open a team they do not belong to. While the working team is W3RD frens, a director of W3RD frens and the superadmin see unfinished work from every open team on `/admin`. A tenant with priority 20 appears before a tenant with priority 10. Equal priorities show the older item first, and equal times show the lower id. A project with no tenant, and an invitation, sort as 10. Opening one of those items makes that person a director of that team, replaces an intern or member role there, and leaves its chairman unchanged. The role remains after the item is finished. A guessed address grants no role. A member who is not a director does not see the other team's name and gains no role. A farm's `/admin` stays that farm's own team admin and does not use this order. Outcomes: [contracts/admin.md](contracts/admin.md).
2. **Hosts and the switcher.** On the CRM host the switch lists every open team the person belongs to, and for the superadmin every open team. On a farm host it lists that farm and the open child teams whose source tenant belongs to that farm, and only those the person belongs to. A host that is not the CRM host and not an `admin_host` selects no team and shows no team name. `teams.address` and `tenants.domain` do the same. A session on one host does not open another host.
3. **Login blurb and join landing.** CRM `/login` shows the primary team's blurb and the X button. A farm's `/` and `/login` show that farm's blurb. A child team's settings have no login blurb and no admin host. A team with no admin host can save `join_landing`. A farm cannot, and a posted value is refused.
4. **Open enrollment.** An X sign-in with an email on an open farm adds one intern role when the person has none there, and does not demote a member or director. A second sign-in adds nothing. A missing email creates no user and opens `/apply/email`. The verification link creates the user. The CRM host returns 404 for `/apply` and `/apply/email` and sends no mail. Outcomes: [contracts/launch.md](contracts/launch.md).
5. **Launch.** Submit a free short name and confirm one `submitted` launch application and one receipt that names the farm. Submit a taken short name and confirm nothing is stored. As the director, replace the short name, then approve, and confirm one founded invite-only team, the applicant as its chairman and a director, the farm role unchanged, and no join message. Approve a still-taken short name and confirm the application stays `submitted` and no team exists. While that child team is open or paused, a second launch stores nothing. After it is closed, a new approval can create another team and the closed row stays. Outcomes: [contracts/launch.md](contracts/launch.md) and [contracts/mail.md](contracts/mail.md).
6. **Shelve and project approval.** Shelve a submitted niche application and confirm no mail and no user, and confirm it remains on `/admin`. Approve a shelved member-type application and confirm spec 002's join message. Set a tenant's type to `project`, approve a submitted niche application, and confirm one project, status `accepted`, no user, no role, and no team. Approve again when the starting project short name is taken and confirm the project still exists. Approve a launch application on the same day and confirm that path creates a team and no project. Saving a tenant domain equal to an admin host is refused. A new tenant has priority 10. A director of W3RD frens can change it. A farm director cannot, and the farm page does not show it. After X links an account, `username` is that handle, and the next sign-in updates it. When that handle is already another user's username, the signing-in user keeps it and the other user's username is `{handle}-{their user id}` until that other user signs in with X again. If that temporary username is already taken, the id is appended again until the value is free. The superadmin seat stays on the same X account id. Outcomes: [contracts/projects.md](contracts/projects.md) and [contracts/admin.md](contracts/admin.md).
7. **Project pages.** Open a project by hand, store `drewroberts/website` from the slug and from the GitHub address, edit the constitution and the MVP requirements, mark it delivered, and close it. The closed row stays and leaves the ordinary list. A member can read it. A member's edit is refused. A record can name a project of the working team. Create may still store an empty body.
8. **Summary.** Call the summary action with `app.travel_to`. Before 16:20 `America/New_York`, nothing is sent. At 16:20, each director of an open team with a still-`submitted` row in the half-open window receives one message from the configured from-address. A shelved row and an older submitted row are absent from the mail and still listed on `/admin`. A farm link and a child-team link use that farm's origin. Any other link uses the CRM host. A second run on that Eastern date sends nothing. A missed earlier date is not sent later. A paused team receives nothing. Do not use `schedule:run`. Outcomes: [contracts/mail.md](contracts/mail.md).
9. **Join landing.** A person who is not on W3RD frens finishes a join on the CRM host for a team with no farm host. The response names that team, shows the saved `join_landing` message, or "You joined {team display name}." when it is empty, and shows no admin records. The next request is the public welcome. An invitation to W3RD frens still leaves a session. A farm join still finishes on the farm. Outcomes: [contracts/launch.md](contracts/launch.md).
