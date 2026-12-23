# Data Model: Applications

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


Schema for [spec.md](spec.md). Types are Laravel for Rust schema types on Postgres. `table.id()` is an auto-incrementing big integer. Models use `u64`. Migrations are forward-only under `database/migrations/`.

Teams, tenants, users, invitations, and `model_has_roles` are spec 001. This feature reads `teams.suspended_at`, `teams.deleted_at`, `tenants.deleted_at`, `tenants.team_id`, `tenants.name`, `tenants.domain`, `tenants.step_one_choices`, and `tenants.step_two_choices`. It does not add a tenant pause column and it does not add a `sites` table. Closing a tenant is spec 001's `deleted_at`. Applications and join offers are not soft-deleted. They stay on the review list in their final state.

`query_for_current()` on `Application` filters `team_id` to the working team. Public form writes set `team_id` from the matched tenant and do not call `query_for_current()`.

Closed sets follow constitution principle IX. Each is a Rust enum deriving `Enum`, stored in a `string` column under its Serde name. The migration does not list the names again and does not add a Postgres enum type. `#[serde(rename_all = "snake_case")]`.

| Enum | File | Column | Stored names |
| --- | --- | --- | --- |
| `ApplicationStatus` | `src/models/application.rs` | `applications.status` | `started`, `submitted`, `approved`, `declined`, `joined` |
| `ApplicationForm` | `src/models/application.rs` | `applications.form` | `niche` |
| `TenantType` | `src/support/tenancy.rs` | `applications.tenant_type_at_approval` | `member`, `founding` |

`TenantType` is the spec 001 enum. This feature does not define a second type for the same names. `ApplicationForm` has one variant, `niche`. A later form adds a variant in its own specification. Every variant requires `specialty` and `objective`, and the variant names the rest of the information that form requires. Specialty and objective stay strings because the tenant's choice documents supply them. Step 2 answers are JSON because each answer carries the key, the label shown, and the value.

The niche form requires, before a row is stored, `specialty`, `objective`, `applicant_name`, and `email`. It requires, before `submitted`, step 2 keys `timeline`, `stage`, and `budget`, plus `brief`. It leaves `x_username` and `github_username` empty. `campaign` may be empty. A later variant keeps the specialty and objective requirements and names its own additional answers.

[examples/drewroberts-forms.md](examples/drewroberts-forms.md) shows four variants for the `drewroberts.com` tenant. Each requires specialty and objective, plus the same name, email, timeline, stage, budget, and brief. Stage choices differ by variant. This specification still stores only `niche`.

## Tenant columns this feature uses

Spec 001 task T031 creates these columns on `tenants`. This feature does not migrate them again.

| Column | Rust schema | Null | Rules |
| --- | --- | --- | --- |
| `team_id` | `foreign_id` to `teams.id` | no | Exactly one team. A team has many tenants. |
| `name` | `string` | no | Display name. This is the name visitors see on the form, the join page, and the approval message. |
| `domain` | `string` unique | yes | One bare hostname, stored lowercase. Example: `drewroberts.com`. No scheme, no path, no port, and no `www` prefix. Null until the owner sets it. A unique index allows many nulls. `www.drewroberts.com` is refused and is not a second row. |
| `step_one_choices` | `json` | yes | The specialty list the owner sets on the tenant's form. Each entry is `{ "specialty": string, "objectives": [string] }`. A request names one `specialty`. The form shows that entry's objectives. A missing specialty, or a specialty that is not in the list, stores nothing. There is no general entry. |
| `step_two_choices` | `json` | yes | Questions for step 2. Each entry is `{ "key": string, "label": string, "choices": [string] }`. The niche form allows the keys `timeline`, `stage`, and `budget`. A key outside that set is refused when the owner saves the tenant. The questions do not vary by specialty. A later form may allow other keys in the same document. |
| `deleted_at` | `soft_deletes()` | yes | Set when the owner closes the tenant. Null while the tenant is open. Making a team available does not clear it. |

A tenant is accepting applications only when `domain` is set, `deleted_at` is null, its team's `deleted_at` is null, and its team's `suspended_at` is null. There is no `form_key` and no `closed_at`. The public form path is `/forms/{domain}/{specialty}`. A request with no specialty segment shows "This form is unavailable." and stores nothing.

## applications

| Column | Rust schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | Primary key. |
| `team_id` | `foreign_id` to `teams.id` | no | Working-team scope. |
| `tenant_id` | `foreign_id` to `tenants.id` | no | The tenant at submission. Changing `tenants.domain` leaves this row on the same tenant. |
| `email` | `string` | no | Contact email from the form. |
| `applicant_name` | `string` | no | The name on step 1. Column name avoids the reserved `name` on the tenant. |
| `specialty` | `string` | no | The specialty page that asked for the form. It must be one name from that tenant's `step_one_choices`. Every form requires it. Set on step 1 and kept. A missing or unlisted specialty stores no row. |
| `objective` | `string` | no | The visitor's choice from the objectives configured for that specialty. Every form requires it. Set on step 1 and kept. It must be one of that specialty's objectives. A missing objective stores no row. |
| `x_username` | `string` | yes | Empty for the niche form. A later form stores the typed handle with one leading `@` removed. Not unique. Not the X account that finishes the join, and not copied onto the user. |
| `github_username` | `string` | yes | Empty for the niche form. A later form stores the typed handle with one leading `@` removed. Not unique. Not a sign-in. |
| `campaign` | `json` | yes | Details the niche site passed. Stored, not interpreted. Kept apart from the step 2 answers. |
| `form` | `string` | no | Model field `ApplicationForm`. Stored text `niche` for this feature. Set when the row is created and left unchanged. |
| `step_two_answers` | `json` | yes | Null until step 2. Each entry is `{ "key": string, "label": string, "value": string or [string] }`. The niche form stores one string for `timeline`, `stage`, and `budget`, using the label shown on that form. A later form may leave those keys absent and store other keys. |
| `brief` | `text` | yes | The visitor's own words. The niche form requires it before `submitted`. A later form may leave it empty. |
| `status` | `string` | no | Model field `ApplicationStatus`. Stored text `started`, `submitted`, `approved`, `declined`, or `joined`. |
| `tenant_type_at_approval` | `string` | yes | Model field `TenantType`. Stored text `member` or `founding`. Set only on approval, from the tenant's type at that moment. Null until then. |
| `decided_by_user_id` | `foreign_id` to `users.id` | yes | The owner who approved or declined. |
| `decided_at` | `timestamp` | yes | |
| `joined_at` | `timestamp` | yes | Set when a live offer is finished. An owner or member keeps that role. An intern on that team becomes a member. |
| `created_at`, `updated_at` | `timestamps()` | no | |

Open means `status` is `started` or `submitted`. One open row per `tenant_id` and `email` is enforced by the step 1 transaction: lock the open row if it exists. A `started` row is updated. A `submitted` row is left unchanged. When no open row exists, an `approved` row that is not yet `joined` is left unchanged and no new row is inserted. Otherwise step 1 inserts one `started` row. A partial unique index on `(tenant_id, email)` where `status` is `started` or `submitted` backs that rule. Confirm the partial-index helper in the installed schema docs before writing the migration. If that helper is absent, the transaction lock remains the rule and the migration uses a normal index on `(tenant_id, email, status)`.

There is no `deleted_at`. A joined or declined row stays listable.

## join_offers

| Column | Rust schema | Null | Rules |
| --- | --- | --- | --- |
| `id` | `id()` | no | Primary key. Carried in the signed URL. |
| `application_id` | `foreign_id` to `applications.id` | yes | Set for an application offer. Null for an invitation offer. |
| `invitation_id` | `foreign_id` to `invitations.id` | yes | Set for an invitation offer. Null for an application offer. |
| `expires_at` | `timestamp` | no | `laravel::now()` plus seven days when the offer is created. The signed URL uses the same instant. |
| `replaced_at` | `timestamp` | yes | Set on the previous offer when a new one is sent. |
| `consumed_at` | `timestamp` | yes | Set when the X sign-in finishes the offer. |
| `created_at`, `updated_at` | `timestamps()` | no | |

Exactly one of `application_id` and `invitation_id` is set. An application offer and an invitation offer do not replace each other. One live offer per application: `replaced_at` and `consumed_at` are both null. Sending again sets `replaced_at` on the live row and inserts the new row in the same transaction.

## State transitions

Application:

1. Step 1 for a specialty on the list inserts `started`, or updates the step 1 fields of the `started` row for that email and tenant. A later step 1 on a `submitted` row stores nothing and leaves that row. A step 1 while an `approved` row for that email and tenant is not yet `joined` stores nothing and leaves that row and its offer. A missing or unlisted specialty stores nothing.
2. The first step 2 on a `started` niche-form row sets `step_two_answers` and `brief`, then sets `submitted`. A later step 2 on a `submitted` row stores nothing and leaves that document and the brief.
3. Owner approval of `submitted` sets `approved`, `decided_by_user_id`, `decided_at`, and `tenant_type_at_approval`.
4. Owner decline of `submitted` sets `declined`, `decided_by_user_id`, and `decided_at`.
5. A second decision finds the row no longer `submitted` and leaves the first decision in place.
6. Finishing the live offer sets `joined` and `joined_at`. A member join replaces an intern on that team with member and leaves an owner or member in place. A repeat of a consumed offer does not move the row again.

`started` cannot enter `approved` or `declined`.

## Relationships

- `Tenant` belongs to `Team`. `Team` has many `Tenant`.
- `Application` belongs to `Tenant`, `Team`, and optionally the deciding `User`.
- `Application` has many `JoinOffer`.
- `Invitation` has many `JoinOffer`.
- Eager-load these with `.with(...)`. Laravel for Rust does not lazy-load relationships.

## Context and session

Public form handlers do not read `team_id` from `laravel::context`. CRM handlers do.

Session key `join_offer_id` remembers the offer across the X redirect. It is not a membership and it is not a working team. Spec 001's `current_team_id` still chooses the working team after the join function returns.
