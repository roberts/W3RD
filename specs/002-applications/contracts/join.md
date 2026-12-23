# Contract: Join

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


The join page is on the CRM host. Handlers live in `src/http/handlers/join_offers.rs`. The URL is `url::temporary_signed_route` for the offer's `expires_at`, validated with `ValidateSignature`. The offer row decides whether the link still finishes a membership. Signature failure, a missing offer, `replaced_at`, `consumed_at`, or `expires_at` in the past renders the page that says a new approval is required and creates no account.

## Application offer

The page shows the team's name and mark and the tenant's name. The mark is the team's display name and short name from spec 001, not the primary-team flag. The tenant's name is `tenants.name`.

The visitor starts X with a control on this page. The handler stores `join_offer_id` in the session and calls the spec 001 social redirect. The existing `/auth/{provider}/callback` signs the person in and, when that session key is present, redirects to this offer's finish action. Leaving the provider's consent screen leaves `consumed_at` null.

Finish, in one transaction:

| Stored type and current membership | Result |
| --- | --- |
| `member`, no user for this X account | Create the user. Contact email is the application email. Store a password hash no route accepts. Call `finish_member_join`. Mark the application `joined`, set `consumed_at`, and this team becomes the working team. |
| `founding`, no user | Create the user the same way. Call `finish_founding_join`. Mark `joined`. The new team is the working team. |
| Existing user, `member`, with no role or with intern on that team | Keep the contact email and the current working team. Call `finish_member_join`. An intern becomes a member. The page says the member role was added. Mark `joined`. They hold one role on that team. |
| Existing user already owner or member | Do not call a second assignment. Tell them they already belong. Mark `joined` and set `consumed_at`. |
| Existing founded team for this person and source tenant | Do not call a second create. Tell them no second team was created. Mark `joined` and set `consumed_at`. |

X returning no email, or a different email, does not change the contact-email rule above.

When the offer's team is closed, the team is unavailable, or the tenant is closed, the page says the period has ended, the finish action does not run, and `consumed_at` stays null so a later reopen of a pause can still use an unexpired offer. A closed team and a closed tenant do not reopen. An offer whose team is only unavailable becomes finishable again when spec 001 clears `suspended_at`, until the offer expires.

## Invitation offer

The page shows the team name and the invited role, `member` or `intern`. Finish calls spec 001's invitation accept for that role. It does not call `finish_member_join` or `finish_founding_join`. A new account uses the invitation email as the contact email. An existing owner or member stays in place under spec 001.

An unavailable team still finishes the invitation. The person cannot work in that team until it is available. A closed team shows the period-ended sentence and adds no role.

## Shared rules

The page offers no email registration, no password sign-in, and no password reset. The prepared operator from spec 001 uses the same X sign-in. A public registration route is absent.
