# Example: drewroberts.com forms

Worked example of `ApplicationForm` for the four forms on the `drewroberts.com` tenant. Spec 002 still stores one variant, `niche`. This file does not replace that variant, and it does not add lead scoring, a calendar embed, a general fallback, or a second applications table.

Each variant requires `specialty` and `objective`. Each variant also requires `applicant_name` and `email` before a row is stored, and `timeline`, `stage`, `budget`, and `brief` before `submitted`. `x_username` and `github_username` stay empty. `campaign` may hold the page address and campaign details the site passes. The specialty stored on the row is the variant's slug. The objective must be one of that variant's objectives. The stage answer must be one of that variant's stage choices. Timeline and budget use the shared choice lists below.

A request whose specialty is missing, or is not one of these four, stores nothing and shows "This form is unavailable."

## Enum

```rust
#[derive(Clone, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "kebab-case")]
pub enum ApplicationForm {
    WebApps,
    Blockchain,
    AiAgents,
    FractionalCto,
}
```

Stored names: `web-apps`, `blockchain`, `ai-agents`, `fractional-cto`.

## Required by every variant

| When | Fields |
| --- | --- |
| Before a row is stored | `specialty`, `objective`, `applicant_name`, `email` |
| Before `submitted` | `timeline`, `stage`, `budget`, `brief` |
| Left empty | `x_username`, `github_username` |

`stage` choices belong to the variant. `timeline` and `budget` are shared.

| Key | Choices named for these forms |
| --- | --- |
| `timeline` | `immediate`, `exploratory` |
| `budget` | `$10k–$25k`, `$25k+` |

## `web-apps`

| Field | Choices |
| --- | --- |
| `objective` | Build a new 0-to-1 MVP; Scale or refactor existing platform; Add mobile app to web product |
| `stage` | Pre-code / Spec phase; Live MVP needing scale; Mature system with tech debt |

## `blockchain`

| Field | Choices |
| --- | --- |
| `objective` | Smart contract architecture or audit; DAO governance & tokenomics; Layer 2 / cross-chain integration |
| `stage` | Pre-mainnet / Testnet; Live on Ethereum / L2s; Enterprise / Private chain |

## `ai-agents`

| Field | Choices |
| --- | --- |
| `objective` | Cut LLM token & inference costs; Build deterministic agent workflows; Deploy local / private models |
| `stage` | Exploring use cases; Prototype / Wrapper hitting limits; Production app with high API spend |

## `fractional-cto`

| Field | Choices |
| --- | --- |
| `objective` | Spec-driven delivery & roadmap; Manage human + AI dev team; Technical due diligence / architecture |
| `stage` | Solo / Non-technical founder; 1–5 Engineers; 6+ Engineers |
