# Git bots

This note describes later work. Spec 003 does not build it. Spec 003 sends the product's mail as W3RD Smith at `smith@W3RD.io` and stores `tenants.priority`. It does not spend tokens, open a sandbox, or merge a variation.

## W3RD Smith

W3RD Smith is the name on the product's correspondence and the CEO of every team and of every later DAO unit. The play on the name is wordsmith. Smith is not a user, not a chairman, not a director, and not a stored role. The product does not read mail sent to `smith@W3RD.io`.

The chairman is the user in `chairman_id`. Every team has one, and that person is a director. The directors of a team are its Bored of Directors. The CMO is the person in `cmo_id` when that seat is set. The label is chief marketing officer. The CMO is a human officer, not an agent. An empty seat means the chairman holds it, and the product does not copy `chairman_id` into `cmo_id`. In spec 003 the seat adds no powers.

Later, Smith writes the spec. SwampAgent builds from that spec. Members try the tenant sandbox. The CMO approves. The chairman approves the merge into the tenant repository or into this repository. Smith remains the CEO. Amp with orbs is one allowed way SwampAgent may run. Completed dev environments, variations, and that merge are later pipeline. Spec 003 does not add columns for them.

`tenants.priority` is an integer from 1 to 100. A new tenant starts at 10. A higher number means Smith and SwampAgent may spend more LLM tokens on that tenant. It is not a feature-size estimate and not a deadline. On `w3rd.io`, the W3RD frens dashboard in spec 003 also sorts that team's unfinished queue by this number, highest first, then oldest, then lower id. That dashboard shows every open team's unfinished projects, approvals, and other human items to the superadmin and to every director of W3RD frens. Opening one of those items assigns the director role on that team. A member who is not a director sees W3RD frens only. Other admin homes do not use this order. Only a director of W3RD frens may edit it. Members of W3RD frens may see the number. Other teams do not. Agents skip a tenant that has no repository. Work on this Laravel repository is not a tenant.

## SwampAgent

SwampAgent is the GitHub bot that will carry a spec's task list through to completion in a repository: issues, pull requests, and the checks those pull requests need. Smith writes the spec. SwampAgent does the task list. A person stays in the loop. The CMO approves the result. The chairman approves the merge.

Most AHA stack repositories will live in the `github.com/tokensites` organization. A tenant's stored repository slug, such as `tokensites/website`, is the pointer. The current product only stores that slug. It does not open issues or pull requests.

## Where the agents run

Both agents will be implemented in this Laravel Rust application. The jobs will call the Grok API. GitHub is the place the work lands. This application is the place the jobs are queued and reviewed.

Nothing in that chain is part of the admin, the farm sites, or the launch form.

## External sign-in

A signed-in fragment on an external AHA site is a later specification, not spec 003. The anonymous niche form stays spec 002. OAuth cannot finish inside an HTMX swap. Callbacks stay on `w3rd.io`, `foid.farm`, or `fee.farm`. The product does not register every tenant domain as an X redirect. The external site cannot read this application's session cookie. The later design is a normal link to sign in here, then a redirect back. This application returns a small HTML fragment with the display name and the X username for that tenant's team. The external repository stores no token and sees no email.

## Tokengated DAOs

Teams will become tokengated DAOs in a future specification. Spec 003 adds no token, treasury, or proposal fields. `chairman_id` and the Bored of Directors are the human seats that specification can attach to.
