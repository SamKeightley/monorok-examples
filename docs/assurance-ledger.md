# Assurance Ledger — Monorok Examples & Showcases

> Finite coverage record for bounded, convergent security and fault audits (`convergent-audit`). Keep this file concise: agents skip `Accepted Risk` entries and unchanged `Verified` surfaces instead of re-auditing from scratch.

## Threat Model & Severity Floor

- **Trust Boundaries:** Workspace source, the pinned `monorok` git tag `v0.21.0`, and local `--headless` CLI flags are trusted inputs. Window/input events, GPU drivers (Vulkan 1.3 / DX12 Ultimate / Metal 3), and the local filesystem are untrusted.
- **Out of Scope / Attacker Assumptions:** Local root compromise, physical hardware access, and vulnerabilities inside the pinned Monorok engine itself are out of scope for this examples workspace.
- **Release Gate:** `0 open Blocker / High findings`, deterministic gates green, convergence delta `= 0`.

## Attack-Surface & Invariant Coverage Matrix

| Surface / Invariant | Location | Lane | Status | Verified Commit | Notes / Proof |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Safe Rust (`#![forbid(unsafe_code)]`) | workspace member crates | Memory Safety | Pending | — | Present on explorer, showcases, and primitive crates; re-check after member changes. |
| Zero crates.io dependencies beyond pinned `monorok` | [`Cargo.toml`](../Cargo.toml) | Supply Chain | Pending | — | Workspace dependencies are `monorok` `v0.21.0` and local `monorok-explorer`. |
| Primitive dual contract: interactive + `--headless` | [`primitives/examples/`](../primitives/examples) | Determinism | Pending | — | Headless path is the documented Single Test; CI currently compile-checks rather than running every demo. |
| Format and compile gate | [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) | CI | Pending | — | CI runs `cargo fmt --all -- --check` and `cargo check --workspace --all-targets` on Windows. |

> Allowed statuses: `Pending` · `Verified (Tool + Test)` · `Verified (Audit + Retraction)` · `Accepted Risk` · `Open Finding`

## Accepted Risks (Do Not Re-Report Unless Assumptions Change)

| ID | Risk Summary | Rationale / Compensating Control | Approved By & Date |
| :--- | :--- | :--- | :--- |
| — | None recorded | — | — |

## Audit Sign-Off History

| Date | Commit | Scope | Deterministic Gate | Confirmed Blocker/High | Verdict |
| :--- | :--- | :--- | :--- | :--- | :--- |
| — | — | No convergent audit recorded yet | — | — | — |
