# Contract: Public Form

The cross-origin fragment for a niche site. Templates live in `resources/views/forms/` and do not extend `layouts.app`. Handlers live in `src/http/handlers/forms.rs`. Routes live in `src/routes/web.rs` and are excluded from `resolve_team` and `PreventRequestForgery`.

Every response is HTTP 200 and `text/html`. The body is one of the four results below. It contains no team name and no tenant name except the choices the owner configured, which are labels for the form and not a statement of which tenant exists.

## Caller

The niche page includes the snippet the owner copies when the tenant's bare domain is set. The AHA site redirects `www` to that bare domain before this request.

```html
<div hx-get="{form_url}" hx-trigger="load" hx-swap="outerHTML"></div>
```

`{form_url}` is the CRM origin plus `/forms/{domain}`, where `{domain}` is `tenants.domain`, for example `/forms/drewroberts.com`. The page asks again each time the visitor opens it. HTMX on that page posts the fragment's own form back to the same path and swaps the result over the fragment.

`src/http/middleware/form_origin.rs` handles `OPTIONS` and sets `Access-Control-Allow-Origin` to the request origin only when that origin equals `https://` plus the bare domain in the path. It does not set `Access-Control-Allow-Credentials`. A missing or different origin, including `https://www.{domain}`, receives the generic fragment and no allow-origin header. Form paths are not listed in `src/config/cors.rs`.

## Results

| Condition | Body |
| --- | --- |
| Path domain and origin match, and the tenant is accepting | The two-step form for the current step, the tenant's choices, the posted page address, a hidden proof, and an empty honeypot field. Step 2 is the body after a valid step 1. |
| Path domain and origin match, and the tenant is closed or its team is closed or unavailable | The sentence `Applications for this period have ended. Check back later.` No fields and no proof. |
| Unknown domain, `www`, origin mismatch, missing origin, proof failure, honeypot failure, or pace limit | The sentence `This form is unavailable.` No fields and no proof. |
| Genuine form, proof still valid, a required answer missing or the email unusable | The same form, the visitor's posted answers, and `error('field')` on each problem. No second application. |

A tenant is accepting only when `domain` is set, `tenants.deleted_at` is null, `teams.deleted_at` is null, and `teams.suspended_at` is null. A pace failure uses the generic sentence even when the tenant is open. Field errors use `old('field', '')` for the values of that request.

## Step 1

Required: specialty, objective, name, email. Optional: campaign object. The action updates the open application for that email and tenant, or inserts one `started` row. The response shows the posted answers. It does not load the stored row into the HTML.

## Step 2

Required: timeline, stage, budget, brief, and the proof from step 1. The action updates that same application to `submitted`. A proof older than two hours stores nothing and shows the posted answers with the instruction to request a fresh form. A proof that is missing, altered, or issued for another tenant is the generic sentence and stores nothing.

## Nothing else is written

A result other than a valid step 1 or step 2 writes no application. A started application already stored stays stored when a later request is refused.
