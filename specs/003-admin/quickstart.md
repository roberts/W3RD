# Quickstart: Admin

Validation guide for [plan.md](plan.md). Table shapes are in [data-model.md](data-model.md). HTTP results are in [contracts/](contracts/).

Spec 003 is still Draft. These scenarios are the proof list for implementation. They are not written, and the application is not changed, until the owner accepts the spec. This command does not add `tasks.md`.

## Prerequisites

- Postgres available to the application, the same database as spec 001.
- Spec 001 and spec 002 behavior in place: the primary team, the operator, X sign-in, tenants, the public niche form, and join offers.
- `APP_KEY` set. The verification link is signed.
- `MAIL_FROM_NAME` and `MAIL_FROM_ADDRESS` set. Tests read the configured pair. Production and `.env.example` use W3RD Smith and `smith@W3RD.io`.
- Tests use `mail::fake` and `app.travel_to`.

## Setup

There is no farm seeder. A test, or a manual check, creates the farm as rows:

1. Create a team on the CRM host.
2. Approve a founding tenant onto that team with no public domain.
3. On `/admin/team` on the CRM host, set `admin_host`, `enrollment` to `open`, `login_blurb`, and `launch_tenant_id`.

Use a bare hostname that is not `CRM_HOST` and not a tenant domain. Application code does not contain `foid.farm` or `tax.farm`.

New columns are migrations `0001_01_01_000013` through `0001_01_01_000018`. Shipped migrations `000008` through `000012` stay as they are. `migrate:fresh` is not part of this work.

## Commands

`--no-fail-fast` is a Cargo flag and comes before `--`.

```bash
cargo test --no-fail-fast --test admin --test account --test launch --test projects --test application_summaries --test forms --test applications --test team_address
cargo clippy --all-targets -- -D warnings
```

The five new targets are the proof files named in the plan. `forms`, `applications`, and `team_address` are the existing targets this feature changes. `tests/forms.rs` today expects no mail on niche submit. After implementation it expects the one receipt in [contracts/mail.md](contracts/mail.md).

This guide does not click the UI. The screens are Jinja, and there is no browser check in this plan.

## Scenarios

1. **Admin home.** As a member or owner, open `/admin` and see only the working team's waiting applications, shelved applications, approved-and-not-joined applications, active projects, and tenants. An owner also sees open invitations. An intern's request under `/admin` arrives at `/account` with none of those names. A guest on the CRM host who opens `/` still sees the welcome, including `CRM run by W3RD Smith`. Outcomes: [contracts/admin.md](contracts/admin.md).
2. **Hosts and the switcher.** On the CRM host the switch lists every open team the person belongs to. On a farm host it lists that farm and the open child teams whose source tenant belongs to that farm, and only those the person belongs to. A host that is not the CRM host and not an `admin_host` selects no team and shows no team name. `teams.address` and `tenants.domain` do the same. A session on one host does not open another host.
3. **Login blurb.** CRM `/login` shows the primary team's blurb and the X button. A farm's `/` and `/login` show that farm's blurb. A child team's settings have no blurb field.
4. **Open enrollment.** An X sign-in with an email on an open farm adds one intern role when the person has none there, and does not demote a member or owner. A second sign-in adds nothing. A missing email creates no user and opens `/apply/email`. The verification link creates the user. The CRM host returns 404 for `/apply` and `/apply/email` and sends no mail. Outcomes: [contracts/launch.md](contracts/launch.md).
5. **Launch.** Submit a free short name and confirm one `submitted` launch application and one receipt. Submit a taken short name and confirm nothing is stored. As the owner, replace the short name, then approve, and confirm one founded invite-only team, the applicant as its owner, the farm role unchanged, and no join message. Approve a still-taken short name and confirm the application stays `submitted` and no team exists. Outcomes: [contracts/launch.md](contracts/launch.md) and [contracts/mail.md](contracts/mail.md).
6. **Shelve and project approval.** Shelve a submitted niche application and confirm no mail and no user. Approve a shelved member-type application and confirm spec 002's join message. Set a tenant's type to `project`, approve a submitted niche application, and confirm one project, status `accepted`, no user, no role, and no team. Approve a launch application on the same day and confirm that path creates a team and no project. Outcomes: [contracts/projects.md](contracts/projects.md).
7. **Project pages.** Open a project by hand, store `drewroberts/website` from the slug and from the GitHub address, edit the constitution and the MVP requirements, mark it delivered, and close it. The closed row stays and leaves the ordinary list. A member can read it. A member's edit is refused. A record can name a project of the working team. Create may still store an empty body.
8. **Summary.** Call the summary action with `app.travel_to`. Before 16:20 `America/New_York`, nothing is sent. At 16:20, each owner of an open team with a still-`submitted` row in the half-open window receives one message from the configured from-address. A farm link and a child-team link use that farm's origin. Any other link uses the CRM host. A second run on that Eastern date sends nothing. A missed earlier date is not sent later. A paused team receives nothing. Do not use `schedule:run`. Outcomes: [contracts/mail.md](contracts/mail.md).
