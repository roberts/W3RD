# Contract: Review

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


Signed-in CRM screens on the CRM host, behind `resolve_team`. Another team's id returns 404, and the body omits that name. A member or intern who attempts an owner action on the working team receives 403. Guests follow the framework login redirect.

Screens extend `layouts.app`. HTMX swaps the list or the row the action changed. Rules for those screens are `docs/frontend.md`.

## Tenant domain

The bare domain, the specialty list, and the two choice documents are fields on the spec 001 tenant form in `src/http/handlers/tenants.rs` and `resources/views/tenants/`. The specialty list is `step_one_choices`: each entry names one specialty and the objectives shown for it. Step 2 is `step_two_choices`: each entry is a key, a label, and its choices. The niche form accepts the keys `timeline`, `stage`, and `budget`. Another key is refused on save. Adding a tenant is spec 001: an owner of the admin team approves it in `src/http/handlers/tenant_approvals.rs`, and a team may receive more than one. A new team has no tenants. This feature does not add a sites handler. The working-team owner edits an existing tenant. Member and intern are refused. A team owner is refused when they try to add a tenant. The operator receives 404 on the working-team edit in a team they do not belong to.

| Action | Result |
| --- | --- |
| `edit`, `update` | Display name, short name, tenant type, one bare `domain`, the specialty list, and the two choice documents on a tenant the admin team already added. `domain` is normalized to a lowercase hostname. A scheme, a path, a `www` prefix, and a domain another tenant already uses are refused. Empty stays null. |
| Changing `domain` | Applications keep the same `tenant_id`. The previous domain no longer matches. |
| `destroy` | Spec 001 sets `tenants.deleted_at` and keeps the row. The public form for that domain then uses the period-ended sentence. |

The visitor-facing name is `tenants.name`. There is no second name and no `form_key`.

## Applications

Handlers in `src/http/handlers/applications.rs`. Any role on the working team.

| Action | Result |
| --- | --- |
| `index` | Every tenant's applications in the working team, including `started`. Columns include tenant, email, status, deciding owner, and `decided_at`. Eager-load those relations. Order by `id`. |
| `show` | One application in the working team. It shows the form name, the step 2 labels and values, the brief, and an X username or GitHub username when one is present. The niche form leaves both usernames empty, so those lines are omitted. A started application has no approve or decline control. |

## Decisions

| Handler | Action | Result |
| --- | --- | --- |
| `application_approvals.rs` | `store` | Owner. The row must be `submitted`. Stores the owner, the time, and the tenant type, inserts the live join offer, and queues one `ApplicationApproved` mail to the application email. The mail names that team and that tenant, and links to the join page. A row that is no longer `submitted` stays as the first decision and queues no second mail. |
| `application_declines.rs` | `store` | Owner. The row must be `submitted`. Stores the owner and the time. Queues no mail and creates no account. |
| `application_join_offers.rs` | `store` | Owner. The application is `approved` and not `joined`. Sets `replaced_at` on the live offer and queues one new message. The previous link stops finishing the join. |

A started application has no route that approves or declines it. Calling the decision route returns the review page with the application still `started`.
