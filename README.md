# W3RD

W3RD is the CRM and backend for a family of niche lead-generation sites, the project-management home for software engineering teams, and the multi-chain deployer for the Web3 work those teams approve.

Most public acquisition sites live in their own repositories. Each of those sites is a static Astro, HTMX, and Alpine.js site. W3RD is the shared backend those sites call: it receives applications, keeps the tenant record, and carries approved work through delivery. Application data lives in one Postgres store. A few teams are served by this same product. `w3rd.io` is the CRM. `foid.farm` and `tax.farm` are the first open-enrollment teams, specified in [specs/003-admin/spec.md](specs/003-admin/spec.md).

## Product UI

The screens in this repository are HTML rendered by the application on each request. A person can read the page and follow its links and forms with JavaScript off. When a screen changes server data, HTMX asks for a new fragment and swaps it in. Alpine.js is for local interface state, such as a menu or a dialog. Tailwind CSS v4 styles the pages from the tokens in `resources/css/app.css`.

The public landing page is `resources/views/welcome.html`. Client errors and server errors use `resources/views/errors/4xx.html` and `resources/views/errors/5xx.html`. The working rules are in [docs/frontend.md](docs/frontend.md).

## Lead generation backend

Niche sites collect interest from a specific audience. W3RD is their common backend.

- An external site submits an application into this CRM. The site itself stays in its own repository and is treated as an untrusted caller. In this CRM the site is a tenant, it has at most one bare domain, and that tenant belongs to one team. `foid.farm` and `tax.farm` have no external site. Their launch form is a signed-in page in this product.
- W3RD stores the lead, the niche it came from, and the tenant and team the work belongs to.
- Anyone working in a team reviews every tenant of that team. Each team's information stays separate.
- An accepted applicant from an external site signs in with X on this product. The usual tenant type adds them as a member of that tenant's team. A founding tenant type creates a new team with no tenants and makes the applicant its owner. A person may belong to more than one team and works in one team at a time. Password sign-in is not offered. Open enrollment on a farm is specified in spec 003 and is still sign-in with X.
- The application flow for those sites is specified in [specs/002-applications/spec.md](specs/002-applications/spec.md).

## Team project management

A team is the gamification-based project-management group and can have many tenants. A new team starts with none. Setup creates one ordinary primary team, the admin team, with no tenants, and makes the prepared operator its owner. An owner of that admin team approves each later tenant. Approving a tenant does not give the admin a role on the team that receives it. A person may belong to several teams and works in one at a time. On W3RD.io the signed-in CRM can manage every team the person belongs to. Most people never sign in there. A team's CRM address does not choose it. `foid.farm` and `tax.farm` are farm sites: each one administers that farm and the child teams created when that farm approves a launch application, and not the other farm's teams. Any other host selects no team. Mail from this product is sent as W3RD Smith at smith@W3RD.io.

Team type is ordinary or founded. Enrollment is separate and is invite-only or open. The two farms are open. A person with an X account can become an intern there. A team they launch starts founded and invite-only. They manage it on the farm that approved it, and it can also be managed on W3RD.io.

Owner, member, and intern are roles on the team. The permissions belong to the role and are the same on every team. A member or an owner uses `/admin` and can see every tenant of the working team. A member can also see the roster and add or update working records. An owner can also invite, change roles, remove people, edit the team's address, rename the team, edit and close tenants, set one bare domain and the form choices, and close the team. An intern uses `/account` and does not open `/admin`. The usual tenant type adds an approved applicant as a member. A founding tenant on an external site creates a founded team after the applicant finishes with X. A launch application on a farm creates that team when the owner approves it. A project tenant type keeps the work as a project and does not add a user.

Closing a team or a tenant keeps the row and stops that public form. Closing the team also stops every tenant's form. Making a team unavailable is an operator pause: memberships and invitations stay, public forms stop, and the same people return when the operator makes it available. Making a team available does not reopen a close. The primary team cannot be closed or paused.

- The tenant, the engagement, and the delivery status live in the same CRM as the original lead, attached to that team.
- Specifications are written under `specs/` and accepted by the repository owner before implementation.
- Agents may draft specifications, plans, and pull requests. The owner approves every merge to the default branch.
- Delivery status stays attached to the team that owns the engagement, from first application through shipped work.
- Scores, ranks, task boards, and gigs are later work on that same team.

## Multi-chain deployer

Approved Web3 work is deployed from this repository, on the chains that engagement needs.

- EVM contracts live in `foundry/` and are proven with `forge test`.
- Solana programs live in `anchor/` and are proven with `anchor test`.
- The Laravel Rust application binds those build artifacts directly.
- Those directories are created by the specification that introduces the chain work.
- The repository owner approves every smart-contract deployment.

## How work lands

Feature work follows Spec Kit: specify, clarify when a material choice is still open, plan, tasks, then implement. The charter in [`.specify/memory/constitution.md`](.specify/memory/constitution.md) is the law for contributors and agents. Day-to-day Laravel Rust conventions live in [`AGENTS.md`](AGENTS.md).

A pull request cites its `specs/` directory. Before it is offered for review, the author runs the checks that apply:

- `cargo fmt --check`
- `cargo clippy --all-targets`
- `cargo test`
- `npm run types:check` and `npm run check` when frontend files change
- `forge test` when `foundry/` changes
- `anchor test` when `anchor/` changes

## Local development

Install JavaScript dependencies, then start the application server, queue worker, and Vite dev server together:

```bash
npm install
npm run dev
```

`npm run dev` runs three processes: `cargo run` for the HTTP server, `cargo run -- queue:work` for the queue, and Vite for the Tailwind CSS.

Framework reference: [Laravel for Rust documentation](https://laravel.com/rust/docs).

## Production

Production is one container image on Google Cloud. CI on a pull request runs the Rust and frontend checks and does not deploy. A push to `main` deploys only after those checks pass, and only once the repository variables in [docs/deployment.md](docs/deployment.md) are set. Until then, the deploy workflow reports that it is waiting.

The build file is `Containerfile`. Podman is the local builder. The GitHub deploy builds that same file with `docker build --file Containerfile` on the hosted runner. The long-term host is the [homelab K3s cluster](https://github.com/drewroberts/homelab): Arch Linux machines, Traefik in front, Podman building images, and K3s running the pods. The layout and the reason for the split are in [docs/deployment.md](docs/deployment.md).

Cloud SQL for PostgreSQL holds the application data, the sessions, the cache, and the queue. The web process, the queue worker, and the migration job are three Cloud Run processes from the same image. The setup, the environment, and rollback are in [docs/deployment.md](docs/deployment.md).

## Security

Report vulnerabilities privately to the repository owner. Credentials, private keys, and other secrets stay out of this repository. A webhook receiver authenticates its sender before it changes application state.

## License

W3RD is licensed under the MIT License. See [LICENSE.md](LICENSE.md).
