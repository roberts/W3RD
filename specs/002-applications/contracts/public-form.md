# Contract: Public Form

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


The cross-origin fragment for a niche site. Templates live in `resources/views/forms/` and do not extend `layouts.app`. Handlers live in `src/http/handlers/forms.rs`. Routes live in `src/routes/web.rs` and are excluded from `resolve_team` and `PreventRequestForgery`.

Every response is HTTP 200 and `text/html`. The body is one of the results below. It contains no team name and no tenant name except the choices the owner configured, which are labels for the form and not a statement of which tenant exists.

## Caller

The niche page for one specialty includes the snippet the owner copies when that specialty is on the tenant's list and the tenant's bare domain is set. The AHA site redirects `www` to that bare domain before this request.

```html
<div hx-get="{form_url}" hx-trigger="load" hx-swap="outerHTML"></div>
```

`{form_url}` is the CRM origin plus `/forms/{domain}/{specialty}`. `{domain}` is `tenants.domain`, for example `drewroberts.com`. `{specialty}` is one `specialty` name from `tenants.step_one_choices`, percent-encoded. Example: `/forms/drewroberts.com/design`. The page asks again each time the visitor opens it. HTMX on that page posts the fragment's own form back to the same path and swaps the result over the fragment. A request to `/forms/{domain}` with no specialty segment is `This form is unavailable.`

`src/http/middleware/form_origin.rs` handles `OPTIONS` and sets `Access-Control-Allow-Origin` to the request origin only when that origin equals `https://` plus the bare domain in the first path segment. It does not set `Access-Control-Allow-Credentials`. A missing or different origin, including `https://www.{domain}`, receives the generic fragment and no allow-origin header. Form paths are not listed in `src/config/cors.rs`.

## Check order

1. Unknown domain, `www`, origin mismatch, missing origin, proof failure, a specialty that does not match the proof, honeypot failure, or pace limit: `This form is unavailable.` Store nothing.
2. Path domain and origin match, and the tenant is closed or its team is closed or unavailable: `Applications for this period have ended. Check back later.` Store nothing.
3. The specialty segment is missing or is not in `step_one_choices`: `This form is unavailable.` Store nothing. This check comes before any sentence that names an application.
4. The posted email already has an `approved` application for that tenant that is not yet `joined`: `A join message was already sent.` Store nothing. The application and its live offer stay.
5. The posted email already has a `submitted` application for that tenant: `This application has already been submitted and is in the approval process.` Store nothing. `step_two_answers` and `brief` stay.
6. A genuine form whose proof is still valid, with a required answer missing or the email unusable: the same form, the visitor's posted answers, and `error('field')` on each problem. No second application.
7. A valid step for a listed specialty: the form for the next step and the answers from that submission.

The already-submitted sentence and the join-message sentence include no team name and no tenant name.

## Results

| Condition | Body |
| --- | --- |
| Listed specialty, accepting tenant, and no blocking application | The two-step form for the current step, that specialty's objectives, the posted page address, a hidden proof, and `{{ honeypot_fields() }}` from `spatie-laravel-honeypot`. Step 2 is the body after a valid step 1 and uses the tenant's step 2 choices. |
| Path domain and origin match, and the tenant is closed or its team is closed or unavailable | The sentence `Applications for this period have ended. Check back later.` No fields and no proof. |
| Unknown domain, `www`, origin mismatch, missing origin, missing specialty, unlisted specialty, proof failure, honeypot failure, or pace limit | The sentence `This form is unavailable.` No fields and no proof. |
| Listed specialty, and the email's application for that tenant is `submitted` | The sentence `This application has already been submitted and is in the approval process.` No fields and no proof. |
| Listed specialty, and the email's application for that tenant is `approved` and not `joined` | The sentence `A join message was already sent.` No fields and no proof. |
| Genuine form, proof still valid, a required answer missing or the email unusable | The same form, the visitor's posted answers, and `error('field')` on each problem. No second application. |

A tenant is accepting only when `domain` is set, `tenants.deleted_at` is null, `teams.deleted_at` is null, and `teams.suspended_at` is null. A pace failure uses the generic sentence even when the tenant is open. Field errors use `old('field', '')` for the values of that request.

## Step 1

Required: specialty, objective, name, email. Every form requires specialty and objective. The niche form, `ApplicationForm::Niche`, also requires the name and email before a row is stored, and timeline, stage, budget, and brief before `submitted`. The specialty must match the path and the proof, and it must be in `step_one_choices`. The objective must be one of that specialty's objectives. Optional: campaign object. For a `started` row, the action updates that row. When the email has no open row and no `approved` row still waiting to join, the action inserts one `started` row with `form` set to `niche` and both usernames null. A `joined` or `declined` row does not block that insert. The response shows the posted answers. It does not load the stored row into the HTML. This form does not post an X username or a GitHub username.

## Step 2

Required: timeline, stage, budget, brief, and the proof from step 1. Each of timeline, stage, and budget must be one choice from the question with that key in `step_two_choices`. The first step 2 on a `started` application writes `step_two_answers` as a list of `{ "key", "label", "value" }` for those three keys, writes `brief`, and sets `submitted`. `label` is the label on the tenant at that moment. A later step 2 on a `submitted` application stores nothing and returns the already-submitted sentence. `step_two_answers` and `brief` stay. A proof older than two hours stores nothing and shows the posted answers with the instruction to request a fresh form. A later step 1 after that fresh form updates only a `started` application. A proof that is missing, altered, issued for another tenant, or issued for another specialty is the generic sentence and stores nothing.

## Nothing else is written

A result other than a valid step 1 or the first valid step 2 writes no application. A started application already stored stays stored when a later request is refused.
