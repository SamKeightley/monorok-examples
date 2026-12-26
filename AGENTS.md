# Monorok Examples & Showcases

> Standalone 3D GPU visual showcases and first-principles primitive demos for Monorok Engine in a Safe Rust Cargo workspace.

- **Stack:** Rust 2021 (MSRV 1.85, Cargo workspace), Monorok Engine (pinned git tag), Vulkan 1.3 / DX12 Ultimate / Metal 3 + spatial audio
- **Single Source of Truth:** This file and `.agents/` govern all coding agents. Check `.agents/handoff.md` (if present) and any local `AGENTS.md` in subdirectories you touch.

## Commands

| Task | Command |
| :--- | :--- |
| Install | `cargo fetch` |
| Dev | `cargo run --release -p monorok-showcase-foundry` |
| Single Test | `cargo run --release -p monorok-primitive-examples --example prim_01_multiverse_engine -- --headless` |
| Affected / Package Test | `cargo check -p <crate> --all-targets` |
| Full Test | `cargo test --workspace --all-targets` |
| Lint / Format | `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings` |
| Typecheck | `cargo check --workspace --all-targets` |
| Build | `cargo build --workspace --release` |

## Boundaries

| Policy | Scope |
| :--- | :--- |
| **Do freely** | Read code, trace callers/graphs, run local tests/linters/builds, make focused edits on a feature branch, and execute approved plans continuously to completion without pausing between subtasks (recording reversible `[ASSUMPTION]` defaults for optional user override instead of stalling). |
| **Ask first** | *(Unless already covered by an approved plan)* Add/upgrade dependencies, alter public APIs or DB schemas, rename/delete shared modules, change CI/infra, edit `AGENTS.md` or `.agents/`, merge PRs, or do broad refactors. |
| **Never do** | Push directly to `main`, pass `--no-verify`, force-push shared branches, commit secrets/env files, run unapproved destructive resets (`reset --hard`, `DROP`), weaken checks/characterization tests, imitate quarantined legacy code, or guess past 2 failed bug hypotheses. |

## Task-Tier Routing

| Tier | Scope | Required Rigor |
| :--- | :--- | :--- |
| **Tier 1** | Localized fix / 1–2 files | Edit directly, run single test + lint, atomic commit, report concisely. No ceremony. |
| **Tier 2** | Multi-file feature or refactor | **Multi-Agent Default (`agent-orchestration`):** Conductor freezes contracts (`orchestrate plan`) → parallel disjoint-lease Workers → `orchestrate verify` + Fresh-Context Two-Stage Verifier, affected suite, `sync-docs` if public surface changed, Draft PR *(phase-isolated sequential fallback if single-agent runtime)*. |
| **Tier 3** | Schema, auth, infra, architecture | Explicit approval upfront + **Mandatory Multi-Agent Pipeline:** `spec-feature`/`threat-model` + Wave 0 contracts → parallel isolated Workers (or Clean-Room Specifier/Builder) → `orchestrate verify` + Fresh-Context Two-Stage Verifier, full suite, `sync-docs`, Draft PR, log ADR (`record-decision`). |

## Canonical Examples vs. Legacy Quarantine

| Pattern | Canonical Reference (Mirror This) |
| :--- | :--- |
| Shared 3D walk/fly explorer, PBR generator & spatial audio | [`crates/monorok-explorer`](./crates/monorok-explorer) |
| Standalone interactive GPU showcase | [`showcases/foundry`](./showcases/foundry) |
| First-principles primitive demo catalog | [`primitives/README.md`](./primitives/README.md) |

- **Legacy Quarantine (Do Not Imitate):** None (clean Safe Rust workspace; do not introduce third-party crates.io dependencies outside `monorok`).

## Known Landmines & Non-Obvious Rules

- **Interactive + Headless Dual Contract:** Every primitive demo in `primitives/examples/` must support both interactive 3D exploration and deterministic `-- --headless` CLI verification.
- **Zero External Crates:** Workspace dependencies are strictly `monorok` (pinned git tag) and workspace-local `monorok-explorer`; maintain Safe Rust across all showcases and demos.
- **Coordinates & Line Endings:** Preserve `.gitattributes` LF line endings, Monorok right-handed `+Y` up / `-Z` forward coordinates, Reverse-Z `[1.0, 0.0]`, and zero steady-state frame allocations.

## On-Demand Context Hub

- **Rules & Skills Catalog:** [`.agents/INDEX.md`](./.agents/INDEX.md) *(skills under `.agents/skills/` are auto-discovered natively; read `INDEX.md` for all installed core, stack, and domain packs)*
- **Project Docs:** [`docs/architecture.md`](./docs/architecture.md) · [`docs/assurance-ledger.md`](./docs/assurance-ledger.md) · [`docs/decisions/`](./docs/decisions/0000-template.md) · [`.github/pull_request_template.md`](./.github/pull_request_template.md)
