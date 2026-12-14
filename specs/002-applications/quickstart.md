# Quickstart: Applications

Validation guide for [plan.md](plan.md). Table shapes are in [data-model.md](data-model.md). HTTP results are in [contracts/](contracts/).

Spec 002 is Draft. Run these checks after the owner accepts the spec and the tasks are implemented. Spec 001's team, tenant, role, and X sign-in tasks are a prerequisite.

## Prerequisites

- Postgres available to the application, the same database as spec 001.
- Spec 001 migrated and seeded: Spatie teams enabled, global roles `owner`, `member`, and `intern`, the primary team, and the operator.
- `APP_KEY` set. The form proof and the signed join link both depend on it.
- Mail and queue available. Tests use `mail::fake` and `queue::fake`.
- X provider configured for a join test. The feature tests may stub the social callback the way `social-login.md` describes, and still assert the account fields this feature stores.

## Setup

```bash
cargo run -- migrate
cargo test forms applications joins tenants
```

`npm run check` when a CRM template or the embed stylesheet hooks change.

## Scenarios

1. **Set one bare domain.** Confirm a new team has no tenants. As an owner of the admin team, approve a tenant onto that team. As that team's owner, store `drewroberts.com` and the two choice documents on that tenant. Adding a second tenant is another admin approval. A team owner adding a tenant is refused. Open `/forms/drewroberts.com` with origin `https://drewroberts.com` and see the form. Open the same path with origin `https://www.drewroberts.com`, and open `/forms/www.drewroberts.com`, and see `This form is unavailable.` As a member, setting a domain is refused. A second tenant on the same team uses a different bare domain.
2. **Two steps.** Submit step 1 and find one `started` application. Submit step 2 and find that same row `submitted`. The HTML of each response contains the posted answers and does not contain a value that was only on the stored row.
3. **One open application.** Submit step 1 again for the same email and tenant. The open row is updated. Submit step 1 for the same email on another tenant. That tenant has its own open row.
4. **Refusals.** An unknown domain, a `www` name, a mismatched origin, a tampered proof, a filled honeypot, and an eleventh post from the same IP within one hour each return `This form is unavailable.` and add no row. `app.travel` and `with_ip` cover the clock and the address. A missing required field returns the form with that field marked.
5. **Period ended.** Close the tenant, close the team, and mark the team unavailable, one case at a time. Each returns `Applications for this period have ended. Check back later.` with no form and no new row. Another open tenant of an open team, with its own bare domain, still returns a form. A request that uses a different origin, including `www`, does not receive the period-ended sentence.
6. **Approve and decline.** An owner approves a submitted application. One mail is queued, one live offer exists, and the decision stores that owner, the time, and the tenant type. A member's approval is refused. A second owner finds the first decision unchanged. A decline stores the owner and the time and queues no mail. A started application cannot be approved or declined.
7. **Member join.** Finish the offer with an X account that has no user. One user exists, the contact email is the application email, one `member` role exists on that team, and the application is `joined`. Finish a second tenant in the same team with the same account. One member role remains and both applications are `joined`.
8. **Founding join.** Finish a founding offer. One founded team exists with no tenants, the applicant is owner, and the source team gains no role. Finish that founding offer again. No second team exists, and the application is `joined`.
9. **Already a member, and another team.** An owner or member who finishes a member offer keeps that role, the offer is consumed, and the application is `joined`. A person working in team A who finishes a member offer for team B stays working in team A.
10. **Invitation.** Finish an intern invitation and a member invitation on the join page. The roles match the invitations. Neither creates a founded team. An unavailable team still finishes the invitation. A closed team shows the period-ended sentence and adds no role.
11. **Closed registration.** No route presents email registration or password sign-in. The operator signs in with the X account from spec 001.

## Commands that must pass before review

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
npm run check
```

Run `npm run check` when Tailwind or a script entry changes. The public fragment does not add a JavaScript entry. The CRM screens follow `docs/frontend.md`.
