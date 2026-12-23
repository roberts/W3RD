# Quickstart: Single-Database Multi-Tenancy

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


Validation guide for [spec.md](spec.md) and [plan.md](plan.md). Table shapes are in [data-model.md](data-model.md). Resolution, HTTP, and roles are in [contracts/](contracts/).

## Prerequisites

- Postgres available to the application. Every team uses that one database.
- `CRM_HOST`, `OPERATOR_EMAIL`, and `PERMISSION_GUARD=web` set before setup. `.env.example` uses `localhost` and `drew@drewroberts.com`.
- `spatie-laravel-permission` 0.1.5 on `laravel-rust` 0.3, with `PermissionConfig.teams = true` before the permission migration.
- Optional `OPERATOR_PROVIDER_ID` when the deployment should match the seeded operator to an X account on the first login.
- `X_CLIENT_ID` and `X_CLIENT_SECRET` for a real X login. Tests set placeholders and use `social::fake`.

## Setup

```bash
npm install
cargo run -- migrate
cargo run -- db:seed
npm run dev
```

`npm run dev` starts the HTTP server, the queue worker, and Vite.

The default seeder calls `ensure_setup`. That seeds the three roles and creates the primary team `W3RD Admin` (`w3rd-admin`) with no tenants, owned by `OPERATOR_EMAIL`. Feature tests call `ensure_catalog` or `ensure_setup` themselves. `refresh_database` does not run the seeder.

Sign in at `/login` with X. A stored password is not a sign-in method.

## Scenarios

These are the `#[laravel::test]` feature tests. Each file runs on its own.

1. **Create a team.** `tests/teams.rs`. After `ensure_catalog`, a signed-in person posts a name and a unique slug. The team is ordinary, `is_primary` is false, and it has no tenants. The person is `owner`. A second slug collision fails validation. The same display name may be used again. A guest on `/teams` is redirected to `/login`.

2. **Isolation.** `tests/teams.rs`. Two owners and two teams. The second owner opens the first team's URL and receives 404, and the body omits the hidden team's name. `tests/tenants.rs` repeats that for a tenant the caller does not belong to.

3. **Working record.** `tests/teams.rs`. `queue::fake` records `StoreWorkingNote` and does not run it. After the fake is dropped, the sync driver writes the row with the working `team_id`. A post with no working team redirects and stores nothing.

4. **Invite and accept.** `tests/invitations.rs`. `mail::fake` records the message. The response is the same whether the email has an account. A second invite while one is pending fails. Revoking allows a later invite. Accepting `member` and then an `intern` invite leaves `member`. The working team stays the team the person was already in: the page shows `owner · Home Wind` and does not show `owner · North Wind`. `app.travel` past seven days refuses acceptance. `tests/auth.rs` covers the X callback that creates the account from the invitation email, the callback that creates nobody, and the login page.

5. **Switch.** `tests/current_team.rs`. One open team is selected and stored. Switching updates the working-team label. Opening the other team's page returns 404. Joining a second team through an invitation leaves the first team selected.

6. **Address.** `tests/team_address.rs`. An owner saves a lowercase address and the session team id stays the same. A member cannot open the editor. A request whose host is not `CRM_HOST` returns the teams index without team navigation, shows "Select a team before its information is shown.", and omits the team name.

7. **Roster.** `tests/memberships.rs`. An owner and a member see names and emails. An intern receives 403. A member cannot invite or remove. An owner removal ends the live role, and the former member's next view of that team is 404.

8. **Last owner, demotion, close, and rename.** `tests/team_lifecycle.rs`. A member may leave. The last owner may not leave or be demoted. A second owner allows demotion. Closing keeps the owner history page and returns 404 to a former member. Accepting the closed team's invitation is a field error. Renaming keeps the same id and memberships. A duplicate slug fails validation.

9. **Primary team and the operator.** `tests/primary_team.rs`. `ensure_setup` creates one primary team owned by the operator. A person-created team is not primary. The operator can pause and resume another team. The admin show withholds a member email when the operator does not belong to that team. Resume leaves a closed team's `deleted_at` set. Pause and close of the primary team are refused. Anyone else receives 404 on `/admin/teams`, and the body omits "Team records" and "W3RD Admin".

10. **Tenants and joins.** `tests/tenants.rs`. A new team's owner cannot approve a tenant. The operator, as owner of the primary team, approves two tenants and gains no role on the receiving team. Owner, member, and intern each see both. The intern cannot open the roster. A `www` name, a scheme, and a path fail validation. A duplicate domain fails. Two tenants may have no domain. `finish_member_join` adds one member and does not replace an owner. `finish_founding_join` creates one founded team with no tenants, leaves the source tenant on its team, adds no role on the source team, and a repeat returns the same team. Closing one tenant hides it and leaves its sibling.

`tests/welcome.rs` and `tests/proxies.rs` stay as they were. The welcome headline remains `CRM run by W3RD Smith`.

## Commands that must pass before review

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
npm run check
```

`npm run types:check` applies when TypeScript changes. These screens are Jinja. HTMX swaps the invitation list and the roster. The rules are in `docs/frontend.md`.

Deployment notes from the Laravel for Rust 0.3 upgrade: a CSRF mismatch is HTTP 403, and the server idle timeout used in production is 75 seconds. Neither requires an extra application setting in this feature.
