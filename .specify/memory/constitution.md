<!--
Amendment 2.0.0 (2026-12-14)
- Stack & Boundaries: product UI is server-rendered Jinja, HTMX, and Alpine.js.
  New product UI must not use React, Vue, Svelte, or Inertia.js.
- Previously required Inertia + React UI is no longer compliant for new work.
- The welcome route renders `resources/views/welcome.html`. HTML errors render `resources/views/errors/`.
-->

# W3RD Constitution

W3RD (`github.com/roberts/W3RD`) is the system of record that receives applications for niche tenants and carries approved work through managed software and smart-contract delivery. Public acquisition sites live in other repositories. This charter is the supreme, versioned law for contributors and agents.

## Core Principles

### I. Spec Before Implementation

Contributors and agents MUST NOT implement a feature, public endpoint, or smart contract until a specification under `specs/` is approved. A specification is approved when its status is no longer Draft and the repository owner has accepted it. Plans, task lists, and pull requests MUST cite that specification.

**Rationale**: Scope is reviewed before code exists, and implementation stays downstream of a validated specification.

### II. Owner Approval Gate

Agents MAY draft specifications, plans, and pull requests. Agents MUST stop at a pull request whose required checks pass. The repository owner MUST approve every merge to the default branch and every smart-contract deployment.

**Rationale**: Drafting and verification can be delegated. Authority to change production and to deploy contracts stays with the owner.

### III. Team Privacy

Work in this product MUST use this application and one shared store of information. The team is the privacy boundary. A person MUST be able to view and change a team's information only while that team is the one they are working in.

A team MAY have many tenants. A tenant belongs to exactly one team. A person who holds any role on the team they are working in MUST be able to view every tenant in that team. A refusal MUST NOT reveal whether another team's information exists.

A niche acquisition site is a channel in another repository that submits applications into this product. The specification for that channel defines how a site attaches to a tenant. A channel MAY add a new record to the tenant it is attached to. A channel MUST NOT view or change records already kept.

**Rationale**: People share one product and work in one team at a time. Anyone on that team can see its tenants. Another team's information stays hidden.

### IV. Root-Anchored Application

The Laravel Rust application MUST live at the repository root (`Cargo.toml`, `src/`, `database/`, `resources/`). Nesting the core application into a sub-crate is prohibited. Domain code MUST follow `AGENTS.md`: routes, resource handlers, models with their factories and policies, migrations, and tests.

**Rationale**: One root application keeps the framework layout intact and keeps agents from inventing a second crate structure.

### V. Contract Workspaces

When a specification introduces chain work, EVM code MUST live in `foundry/` and MUST be proven with `forge test`. Solana code MUST live in `anchor/` and MUST be proven with `anchor test`. Application code MUST bind those build artifacts directly. A wrapper crate whose only job is to sit between the application and those workspaces is prohibited. Those directories are created by the specification that introduces the work.

**Rationale**: Each chain keeps its own toolchain and tests. The application consumes the artifacts those toolchains already produce.

### VI. Tests Prove Behavior

Application changes MUST include feature tests of this application's behavior. Contract changes MUST include that toolchain's tests. A pull request MUST record the commands that passed. Tests MUST exercise this application's behavior. Framework behavior is left to the framework.

**Rationale**: A passing pull request shows evidence about W3RD's behavior, which the owner can review without re-running the framework's own suite.

### VII. Small Surface

Contributors and agents MUST prefer the existing Laravel Rust patterns, a shallow structure, and the feature's domain names. A new directory MUST appear only when a specification introduces that domain. An abstraction MUST be added only when a specification shows a second concrete caller.

**Rationale**: Empty modules and speculative wrappers cost more to maintain than the feature they were meant to serve.

### VIII. Historical Data

The application values historical data. A stored record MUST remain. A removal MUST be a soft delete: ordinary use stops offering the record, and the record is not erased. Closing a record and making a record unavailable are not deletes, and those actions MUST keep the record as well.

**Rationale**: Applications, memberships, and decisions stay available for later review. Erasing a row would destroy that history.

### IX. Closed Values

A column that stores one of a fixed set of names MUST be a Rust enum on the model that owns the column. The enum MUST derive `Clone`, `Debug`, `Serialize`, `Deserialize`, and `Enum`. `#[serde(rename_all)]` or `#[serde(rename)]` MUST decide the stored text. The migration MUST store that text in a text column. The same enum MUST be the form field and the query value for that set.

The enum MUST live in the model file that owns the column. An enum used by more than one model MUST live in `src/support/`.

The application MUST NOT add a Postgres enum type for these names, and the migration MUST NOT list the names a second time on the column. A variant that carries data MUST use `db::Json` and a JSON column. Names, addresses, emails, and other free text stay strings.

**Rationale**: One list defines the names. The compiler rejects an unknown value when the row is read or written, and the database does not keep a second list.

## Stack & Boundaries

- Product UI MUST be server-rendered Jinja templates under `resources/views/`, styled with Tailwind. HTMX MUST drive server-backed interaction. Alpine.js MUST be limited to light client-side state.
- New product UI MUST NOT use React, Vue, Svelte, or Inertia.js.
- Real-time product UI MUST use broadcasting and refresh the affected HTML fragment.
- A cross-origin HTML fragment surface for external sites MUST be introduced by its own specification.
- Public acquisition sites MUST live in other repositories. They are untrusted callers of this application. Their pages use Astro, HTMX, and Alpine.js.
- Credentials, private keys, and other secrets MUST stay out of the repository.
- A webhook receiver MUST authenticate the sender before it changes application state.
- Postgres is the shared store of application information.

## Development Workflow

Feature work follows Spec Kit in this order: specify, clarify when a material choice is still open, plan, tasks, then implement.

- Each plan MUST name the principles it touches and how the work complies.
- A pull request MUST cite its `specs/` directory.
- Before a pull request is offered for the owner's review, the author MUST run the applicable checks and record the result:
  - `cargo fmt --check`
  - `cargo clippy --all-targets`
  - `cargo test`
  - `npm run types:check` and `npm run check` when frontend files change
  - `forge test` when `foundry/` changes
  - `anchor test` when `anchor/` changes

## Governance

This constitution supersedes `AGENTS.md` where they conflict. `AGENTS.md` remains the day-to-day guide for Laravel Rust conventions, commands, and skills.

The repository owner amends this constitution. An amendment updates the version and the last-amended date in the same change.

Version numbers follow semantic versioning:

- **MAJOR**: a principle is removed or redefined so that previously compliant work becomes non-compliant.
- **MINOR**: a principle is added, or an existing principle is materially expanded.
- **PATCH**: wording changes and the rule stays the same.

Plans and reviews MUST check the work against these principles. Work that predates an amendment is brought into compliance by the next specification that touches it, or by an exception recorded in that specification and accepted by the owner.

**Version**: 2.0.0 | **Ratified**: 2026-12-07 | **Last Amended**: 2026-12-14
