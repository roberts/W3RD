# Research: Applications

> **Spec 003 vocabulary (2026-12-23).** This document keeps the words it was written with. A team role written here as `owner` is the stored role `director` in spec 003. The directors of a team are its Bored of Directors. `founded_by_user_id` becomes required `chairman_id` on every team, including ordinary teams and the primary team. Nullable `cmo_id` is the chief marketing officer, and empty means the chairman holds that seat. The primary team is W3RD frens, short name `w3rd-frens`. The farm hosts are `foid.farm` and `fee.farm`. Spec 001 calls the prepared account the operator. Spec 003 calls that account the superadmin and recognizes it by the linked X account id. A session on `w3rd.io` is for W3RD frens. Where this document and spec 003 differ, spec 003 applies. Spec 003 is still Draft. Do not unmark tasks in spec 001 or spec 002.


## Predecessor

### Decision

Follow [spec.md](spec.md) and spec 001's specification plus [tasks.md](../001-single-db-tenancy/tasks.md) and [data-model.md](../001-single-db-tenancy/data-model.md). Ignore spec 001's plan, research, contracts, and quickstart where they still describe the earlier host-selected tenancy.

### Rationale

Spec 001's plan, research, contracts, and quickstart were not rewritten when the product noun became team. The data model was. Spec 001's tasks already name `finish_member_join` and `finish_founding_join` in `src/actions/tenancy.rs` as the hook this feature calls.

### Alternatives considered

- Planning 002 on top of those older documents. The join would target the wrong tables.
- Rewriting spec 001's design documents inside this command. That is a different feature's cleanup. Spec 001's task T045 already owns it.

## Public form transport

### Decision

`GET` and `POST /forms/{domain}/{specialty}` return HTTP 200 HTML fragments for every visitor-facing result: the form, the period-ended sentence, "This application has already been submitted and is in the approval process.", "A join message was already sent.", "This form is unavailable.", and a form with field errors. `{domain}` is the tenant's bare hostname. `{specialty}` is one name from the list the owner set on that tenant's form. The niche page for that specialty asks with HTMX on load and swaps the fragment in place. A request with no specialty segment is "This form is unavailable." Routes are excluded from `resolve_team` and from `PreventRequestForgery`. They set no CRM session cookie. `credentials` stays false.

### Rationale

Spec 001 leaves the working team empty on a non-CRM host and then stores nothing. The form must write the application for the tenant's team without that context. A 403, 404, or 429 would tell the page which failure happened and would not swap into the form area. Session CSRF cannot travel cross-origin without credentials.

### Alternatives considered

- Putting the form behind `resolve_team`. The non-CRM host would store nothing.
- Using the framework `Throttle` middleware. Its 429 page is a different visitor result from the generic sentence.
- Returning 404 for an unknown domain. The status would distinguish that domain from a closed tenant.

## Which tenant is being asked

### Decision

The path carries the bare domain, looked up on `tenants.domain`. The browser `Origin` must equal `https://` plus that same domain. Both must match before the period-ended sentence or the form is returned. A different address, a missing origin, or an unknown domain receives "This form is unavailable." The AHA site redirects `www` to the bare domain before it asks W3RD. A `www` origin that still arrives matches no row and receives the generic sentence. `www` is not stored as a second domain.

### Rationale

The domain is visible in the static site. Origin binding stops another page from using that path to learn that a cohort has ended. The spec requires the period-ended sentence only for that tenant's own bare-domain request.

### Alternatives considered

- A separate `form_key` and a `sites` table. The owner asked for one bare domain on the tenant and no second address.
- Looking the tenant up by `Origin` alone. The path and the origin must still agree, so a probe that names a different host does not learn that a period ended.
- Storing `www` as its own row. The public website already redirects it, and the owner wants one domain per tenant.
- A static CORS allow-list. Owners set domains as data. `src/config/cors.rs` cannot list them. `src/http/middleware/form_origin.rs` answers the preflight and sets `Access-Control-Allow-Origin` only when the origin is `https://` plus `tenants.domain` for that path. The domain is the first path segment. The specialty segment is not part of the origin check. Form paths are not added to the `api/*` CORS allow-any rule.

## Which specialty is being asked

### Decision

`tenants.step_one_choices` is a list of `{ "specialty", "objectives" }`. The path specialty is decoded and compared with those names. A match returns the form with that entry's objectives. Step 2 uses `tenants.step_two_choices` for the tenant. Each question is `{ "key", "label", "choices" }`. The niche form accepts only `timeline`, `stage`, and `budget`. A missing specialty, or a name that is not in the list, returns "This form is unavailable." and stores nothing. That check happens before any sentence that would reveal a submitted or approved application. The form proof encrypts the tenant id, the bare domain, the specialty, and the expiry. A post whose specialty does not match the proof is the generic sentence.

### Rationale

The owner sets the specialty list when the form is configured, and the niche site asks from a page for one of those specialties. A general-choices fallback would show a form the owner did not place on that page. Checking the list before the application-state sentences keeps a bad specialty from revealing that an application exists.

### Alternatives considered

- A general specialty flag inside the document. The clarification removed that fallback.
- Showing the whole specialty list when the request omits one. The form is requested from one specialty page.
- Using the period-ended sentence for an unlisted specialty. That sentence is reserved for a closed tenant, a closed team, and an unavailable team.

## Proof, challenge, and pace

### Decision

The form proof is `crypt::encrypt` of the tenant id, the bare domain, the specialty, and an expiry two hours from `laravel::now()`. Submit decrypts with `crypt::decrypt`. Failure, a different tenant, or a different specialty receives the generic sentence and stores nothing. A proof that decrypts and is older than two hours follows the expired-proof decision below. The invisible challenge is `spatie-laravel-honeypot` 0.1.5, registered with `spatie_honeypot::service_provider()` in `src/app.rs`. The fragment renders `{{ honeypot_fields() }}`. `ProtectAgainstSpam` checks the empty trap and the timing token on each step POST. A filled trap, a missing or modified token, a submission that is too fast, and an expired token are the failed challenge. The responder returns `This form is unavailable.` with HTTP 200 and stores nothing. It does not use the package's empty page, redirect, or 422 text. Pace is `rate_limit::attempt` with `Limit::per_hour(10)` keyed by tenant id and client IP, counting step 1 and step 2 posts. The handler catches `TooManyAttempts` and returns the generic fragment with status 200. Tests move the clock with `app.travel` and the address with `with_ip`. Trusted proxies stay the production requirement already in `src/app.rs`.

### Rationale

`url::temporary_signed_route` signs the URL, not the body. The proof has to travel in the form. `laravel::crypt` already MACs the value with `APP_KEY`. `spatie-laravel-honeypot` supplies the invisible field and the timing token. The form proof stays separate because it binds the fragment to the tenant and specialty. Counting inside the handler keeps the visitor sentence stable.

### Alternatives considered

- A stored proof row. Encryption already detects tampering and avoids a write on every form view.
- A CAPTCHA. The spec says the visitor sees no challenge.
- One global pace bucket. A busy tenant would block the others.

## What a valid step returns

### Decision

Step 1 for a listed specialty runs in one transaction. It updates the `started` row for that email and tenant, or inserts one `started` row when the email has no open row and no approved row still waiting to join. The fragment then shows step 2 and the answers from that request. The first step 2 on that `started` row writes `step_two_answers` for timeline, stage, and budget, writes `brief`, and sets `submitted`. The row's `form` is `niche`, set on insert. `x_username` and `github_username` stay null. A later step 1 or step 2 on a `submitted` row stores nothing and returns "This application has already been submitted and is in the approval process." A submission while an `approved` row is not yet `joined` stores nothing, leaves the offer in place, and returns "A join message was already sent." After that row is `joined` or `declined`, the same email may start a new application. The HTML of a stored step does not include fields loaded from the stored row. The two notice sentences name no team and no tenant. An expired proof redisplays the posted answers, stores nothing, and tells the visitor to ask for a fresh form. A later step 1 after that fresh form updates only a `started` row. Campaign details are a JSON object stored as the niche site sent them.

### Rationale

FR-006 allows one public update, and only while the application is `started`. A submitted application is the one the owner reviews. An approved application already has a join message. Showing either notice is the visitor result the owner chose. The page still does not receive the stored row.

### Alternatives considered

- Updating a submitted application and leaving it submitted. The owner could approve a brief written for the previous step 1.
- Returning the application to `started` when step 1 is repeated. The owner asked to leave the submitted application unchanged and tell the visitor it is in approval.
- Using "This form is unavailable." while a join is waiting. The owner asked the page to say a join message was already sent.
- Prefilling the fresh form from the stored application. That would let the channel read a kept record.

## When a tenant is not accepting

### Decision

There is no site close. A tenant is not accepting when `tenants.domain` is null, `tenants.deleted_at` is set, `teams.deleted_at` is set, or `teams.suspended_at` is set. A null domain has no form path, so a request for a domain that is not stored, including `www`, is the generic sentence. A request whose path and origin match a stored domain, and whose tenant or team is closed or whose team is unavailable, is the period-ended sentence. The fragment includes no team name, tenant name, or reason. Making the team available clears only `teams.suspended_at`, which spec 001 owns. It does not clear `tenants.deleted_at` or `teams.deleted_at`. An open sibling tenant of an open team, with its own domain, still returns the form.

### Rationale

The owner asked for one bare domain on the tenant. Tenant and team close already have their spec 001 columns. This feature reads them and does not invent a second lifecycle.

### Alternatives considered

- A `sites` table with `closed_at`. That is a second address list, which the owner refused.
- A different sentence for close and unavailable. The spec forbids telling those states apart.

## Decisions and join offers

### Decision

Approve and decline run in one transaction. The first writer to move `submitted` to `approved` or `declined` wins. The row stores `decided_by_user_id` and `decided_at`. Approval also stores `tenant_type_at_approval` (`member` or `founding`) and inserts one live `join_offers` row. The message is `mail::to(...).queue(...)` after that transaction commits. The link is `url::temporary_signed_route` for seven days and carries the offer id. A resend sets `replaced_at` on the previous offer and inserts a new one. Finishing sets `consumed_at` and marks the application `joined`, including when the membership does not change. Rows are not erased. Decline queues no mail.

The join page is on the CRM host. It calls `finish_member_join` or `finish_founding_join` from `src/actions/tenancy.rs` using the stored type. `finish_member_join` leaves an owner or member in place and replaces an intern on that team with member, because `place_offered_role` assigns member unless the live role is already owner or member. The page reads that live role before the call. An intern sees that the member role was added. An owner or member is told they already belong. An invitation offer calls spec 001's invitation accept and passes the invited role. It does not read a tenant type and does not create a founded team. An unavailable team still accepts an invitation. A closed team, a closed tenant, or an unavailable team stops an application join and the page says the period has ended.

X sign-in stays the spec 001 provider. The join page stores `join_offer_id` in the session before `social::redirect`. The CRM callback, after a successful X login, finishes that offer when the session holds one. Stopping on the provider's consent screen leaves the offer unconsumed. A new account's contact email is the application or invitation email, including when X returns another address or none. The account stores a password hash that no route accepts. An existing account keeps its contact email.

### Rationale

A signed URL alone cannot be retired when the owner sends a new message. The offer row is that retirement. Queueing mail waits for the transaction, which `mail.md` already does. One X callback avoids a second provider.

### Alternatives considered

- Creating the user at approval time. The spec says approval sends a link and creates no account.
- Binding the offer to the application email's existing user. The spec says the X account that finishes the link is the person, and email alone is not identity.
- Using `ValidateSignature`'s default 403 page for a closed team. The join page has its own sentence, and the signature may still be valid.

## Expired proof and a paused team

### Decision

A proof that decrypts and is older than two hours follows FR-024: store nothing, show the answers from that post, and ask for a fresh form. A proof that is missing, altered, or issued for another tenant follows the generic sentence in FR-003. An application offer is not consumed while its team is unavailable. When spec 001 clears `suspended_at`, an unexpired offer can still be finished. A closed team or a closed tenant does not become finishable again.

### Rationale

FR-003 groups every bad proof under one sentence. FR-024 and the edge case describe the visitor who still has the brief on screen. Showing that post does not read a stored application. A pause is temporary. Close is not.

### Alternatives considered

- Using the generic sentence for an expired proof. The visitor would lose the brief the edge case keeps on the page.
- Consuming the offer when the team is paused. The applicant would need a new approval after the same people come back.

## One applications table for later forms

### Decision

`applications.form` stores `ApplicationForm::Niche` when the row is created. Every variant requires `specialty` and `objective`, and the variant names the rest of that form's required information. The niche variant requires `applicant_name` and `email` before a row is stored, and `timeline`, `stage`, `budget`, and `brief` before `submitted`. `step_two_answers` is a list of `{ "key", "label", "value" }`. `value` is a string for the niche form and may be a list of strings for a later form. `brief`, `x_username`, and `github_username` are nullable columns. The niche form leaves both usernames null. A later specification adds an `ApplicationForm` variant, still requires specialty and objective, and names the keys that variant may save in `step_two_choices` and which nullable columns that variant requires. It uses this table. A handle is stored without one leading `@`. It is not unique, it does not select the X account that finishes the join, and it is not copied onto the user.

### Rationale

The questions that vary by form stay in the answer document. The fields most forms will show, and that the review screen will read directly, are columns. Copying the label onto the answer keeps a stored application readable after the owner renames a choice. The status set stays `started`, `submitted`, `approved`, `declined`, and `joined` until a form actually skips one of those outcomes.

### Alternatives considered

- Columns for timeline, stage, and budget. A later form that omits them would leave three unused columns, and the review screen would read answers from two places.
- A forms table. One form does not need a second catalog. The enum is the closed set, and a new variant arrives with the specification that defines it.
- Collecting the two usernames on the niche form. This form does not ask for them.

## Review screen

### Decision

Application queries for signed-in people use `query_for_current()` on the working team. Any role can list and open applications. Only an owner of the admin team can add a tenant, and only the owner of the working team can set that tenant's domain and choices, approve, or decline. A new team has no tenants. The domain fields are the spec 001 tenant screen. Adding the tenant is the spec 001 admin approval. Policies return 404 for another team's id, and the body omits that name. Lists eager-load the tenant and the deciding user, and order by `id`. HTMX swaps the review row after a decision. Comment threads are not built. The comment permissions remain the ones spec 001 seeds.

### Rationale

That matches team privacy and the role grid. A stable `id` order keeps pages from shuffling.

### Alternatives considered

- A separate approver permission on a person. The spec says approval belongs to the owner role.
