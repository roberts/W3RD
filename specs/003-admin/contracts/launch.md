# Contract: Open enrollment and launch

These routes exist only on a farm host. On the CRM host they are 404 and they send no mail.

## Sign-in on an open farm

The farm is open when `deleted_at` and `suspended_at` are empty and `enrollment` is `open`.

| X result | Effect |
| --- | --- |
| Email present, no user for that X account | Create the user with that email and the X display name. Add the intern role on the farm. Go to `/account`. |
| Email present, user exists, no role on the farm | Add the intern role. Do not change another team's roles. |
| Email present, already member or director of the farm | Do not change the role. Go to `/admin`. |
| No email | Create nothing. Redirect to `/apply/email`. |
| Farm paused or closed, no role | Create no user and no intern role. Show `/`. |
| Farm paused or closed, already a member or director | Do not change the role. The sign-in landing goes to `/admin`. |
| Farm paused or closed, already an intern | Do not add a role. The sign-in landing goes to `/account`. |

A second sign-in does not insert a second user or a second role. `w3rd.io` creates a session only for a director, member, or intern of W3RD frens, for an invitation to W3RD frens, or for the superadmin link. A join for a team with no farm host may finish and does not leave a CRM session. That response is the team's custom landing page: the team name, the saved `join_landing` message or "You joined {team display name}." when it is empty, and no admin records. The next request is the public welcome. An invitation to W3RD frens still leaves a session. A farm join still finishes on the farm.

## Email verification

`GET /apply/email` shows the email field when this sign-in has no email. `POST /apply/email` stores one verification for that X account and queues one message to the typed address. The message is from the configured from-address. The link expires 24 hours after it is sent.

| Open the link | Result |
| --- | --- |
| Live, and the X sign-in is still in the session | Create the user with the verified email and that X account. Add the intern role if they have none on the farm. Mark the verification consumed. Go to `/account`. |
| Live, and the session is gone | Start X. Create the account only when the returned X account is the one stored on the verification. |
| A different X account | Do not attach the email. Do not add a role. |
| Email already belongs to a user with a different X account | Refuse. Do not attach it. |
| Consumed or expired | Do not create a second user. The person may submit the email again. |

No user exists before a live link is completed.

## Apply

`GET /apply` for a signed-in intern, member, or director of the farm. A guest goes to `/login`. The form fields are team display name, short name, and pitch. It does not ask for the person's name or email. Those are copied from the account.

| Submit | Result |
| --- | --- |
| Short name free | One `launch` application, status `submitted`, `submitted_at` set, pitch in `brief`, `user_id` set. One receipt. |
| Short name already on a team | Field error. Nothing stored. |
| Display name already on a team, short name free | Stored. |
| This person already has `submitted` or `shelved` on this launch tenant | Nothing stored. |
| This person already has an unclosed child team from this launch tenant, including a paused one | Nothing stored. |
| That child team is closed | A new application may be stored. |
| Same person, the other farm | A separate application. |

The launch tenant is `teams.launch_tenant_id`. Its public niche URL on the CRM host does not render a form.

## Director decision

On `/admin/applications/{application}` the director may replace `team_slug` with another free short name while the row is `submitted` or `shelved`. A member or intern who posts that change receives 403. The applicant has no edit after submit.

| Action | Result |
| --- | --- |
| Approve, short name free, no unclosed team yet for this user and launch tenant | One founded invite-only team, this user as chairman and a director, `cmo_id` empty, farm role unchanged, application `joined`, no join message. |
| Approve, short name taken | No team. Status unchanged. No suffix. |
| Approve again while that child team is open or paused | The first team remains. No second team. |
| Approve after that child team is closed, short name free | One new founded invite-only team. The closed team stays stored. |
| Decline | `declined`, director and time stored, no team, no message. The person may submit a new launch application when they have no unclosed child team from this farm. |
| Shelve | Only from `submitted`. No message and no team. A later approve or decline is allowed. |
