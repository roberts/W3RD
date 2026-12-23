# Contract: Mail

Every message uses the process from-address, `MAIL_FROM_NAME` and `MAIL_FROM_ADDRESS`. No mailable sets its own from-address. Production and `.env.example` set that pair to W3RD Smith and `smith@W3RD.io`. That address is not a user. This feature does not read replies.

The verification message uses this from-address. Its sentence, its 24-hour single-use link, and its refusals are [launch.md](launch.md). Invitation and join bodies stay spec 001 and spec 002. Their links follow the host rule below.

## Receipt

One receipt is queued after the transaction that first sets `submitted` commits. Niche step 2 and launch submit both do this. The message goes to the application email.

The sentence is `We received your application to {name}. It is in review.`

`{name}` is the tenant display name for a niche application. It is the farm display name for a launch application. A niche receipt does not name the team. A launch receipt does not name the requested team. The body has no admin link and no sign-in link. A save that leaves the row `started` sends nothing. A later post, a shelve, a decline, a project acceptance, and a launch approval send no second receipt.

`tests/forms.rs` currently expects no mail on niche submit. When this feature is implemented, that test expects this one receipt.

## Daily summary

The command is `summarize_applications` in `src/console/summarize_applications.rs`. The action is `src/actions/summaries.rs`. The schedule is hourly at minute 20. The action returns immediately until the clock in `America/New_York` is 16:20 or later, including the summer hour. Saturday and Sunday are included.

The window is half-open: from 16:20 Eastern yesterday up to, and not including, 16:20 Eastern today. A row counts when `submitted_at` is inside that window and the status is still `submitted`. A submission at 16:19 Eastern is in that day's summary. A submission at 16:20 or 16:21 Eastern waits for the next Eastern date. Shelved rows, and `submitted` rows older than the window, are absent from the mail and remain on `/admin`. The mail is not the backlog.

| Situation | Result |
| --- | --- |
| An open team has at least one counted row | Each current director receives one message. Members, interns, and applicants receive none. The body groups the rows by tenant. Each row shows the applicant name, email, submitted time, and a link. A launch row also shows the requested team name, short name, and pitch. A niche row also shows specialty, objective, timeline, stage, budget, and brief. |
| Nothing still `submitted` in the window | No message. No ledger row. |
| The team is paused or closed | No message. No ledger row. |
| The run is before 16:20 Eastern | No message. No ledger row. A later run on that same Eastern date sends the summary when it has not been sent. |
| `(team_id, sent_on)` already exists | No second message. `sent_on` is that Eastern date. A later Eastern date can send its own summary. A missed earlier date is not sent later. |

The ledger row is inserted only when the mail for that team is queued. One row covers every director of that team.

A link for a farm, or for a child team whose source tenant belongs to that farm, uses `https://` plus that farm's `admin_host`. Every other team uses `https://` plus `CRM_HOST`. The path is `/admin/applications/{id}`.

Opening the link:

| Opener | Result |
| --- | --- |
| Not signed in | X sign-in on that host. An invitation or a join already in progress finishes first. |
| Signed in, belongs to the team, and this host may administer it | The session stores that team, then the response redirects to the same application path. `resolve_team` has already run for this request, so the application is shown on the redirected request. |
| No role on that team, including a former director | Refusal. The body omits the application's name and the team's name. |

Tests call the action with `app.travel_to`. They do not call `schedule:run`.

## Messages this feature does not send

| Event | Mail |
| --- | --- |
| Member or founding niche approval, including from `shelved` | The existing `ApplicationApproved` message. It uses the process from-address. |
| Launch approval | None. The team is created in the decision. |
| Project acceptance | None. The receipt at submit is the applicant's message. |
| Decline or shelve | None. |
| Pause, deliver, or close a project | None. |
