# Architecture Overview — Monorok Examples & Showcases

> Keep this document concise and high-signal so any engineer or coding agent can understand the system in one read. Update it when boundaries or data flows change.

## System Summary

Cargo workspace comprising `crates/monorok-explorer` (shared 360-degree walk/free-fly camera, procedural PBR texture synthesis, and spatial audio), `showcases/{foundry,canyon,cathedral,monolith}` (standalone 3D GPU scenes), and `primitives/` (runnable engine primitive demos with interactive and `--headless` modes).

## Components & Boundaries

| Component | Location | Responsibility |
| :--- | :--- | :--- |
| _TBD_ | _TBD_ | _Populate as core modules are created._ |

## Key Invariants & Contracts

Zero external crates.io dependencies beyond `monorok`, Safe Rust across every member crate, deterministic `--headless` verification for primitive examples, and shared explorer reuse across showcases.

## External Integrations & Data Stores

- _List external APIs, databases, queues, or third-party services as they are added._

## Decision History

Significant architectural choices are recorded in [`docs/decisions/`](./decisions/0000-template.md).
