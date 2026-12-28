# Architecture Overview — Monorok Examples & Showcases

> Keep this document concise and high-signal so any engineer or coding agent can understand the system in one read. Update it when boundaries or data flows change.

## System Summary

Cargo workspace comprising `crates/monorok-explorer` (shared 360-degree walk/free-fly camera, procedural PBR texture synthesis, and spatial audio), `showcases/{foundry,canyon,cathedral,monolith}` (standalone 3D GPU scenes), and `primitives/` (runnable engine primitive demos with interactive and `--headless` modes).

## Components & Boundaries

| Component | Location | Responsibility |
| :--- | :--- | :--- |
| Shared explorer | [`crates/monorok-explorer`](../crates/monorok-explorer) | 360-degree walk/free-fly camera, procedural `512×512` PBR generation, and spatial audio reused by showcases and primitive demos. |
| Brutalist Foundry | [`showcases/foundry`](../showcases/foundry) | Standalone GPU showcase for Disney PBR steel, temper-oxide iridescence, furnace GI, and GPU sparks. |
| Basalt Canyon | [`showcases/canyon`](../showcases/canyon) | Standalone GPU showcase for procedural terrain, meshlet LOD, wind-instanced foliage, and cascaded shadows. |
| RTGI Cathedral | [`showcases/cathedral`](../showcases/cathedral) | Standalone GPU showcase for ray-query / DXR multi-bounce GI, stained-glass caustics, and wet speculars. |
| Volcanic Monoliths | [`showcases/monolith`](../showcases/monolith) | Standalone GPU showcase for volumetric rays, wet basalt reflections, and SVGF denoising. |
| Primitive demos | [`primitives/`](../primitives) | 65 Safe Rust examples (`prim_01`–`prim_65`) with interactive 3D mode and deterministic `--headless` verification. |

## Key Invariants & Contracts

Zero external crates.io dependencies beyond `monorok`, Safe Rust across every member crate, deterministic `--headless` verification for primitive examples, and shared explorer reuse across showcases.

## External Integrations & Data Stores

- [`monorok`](https://github.com/SamKeightley/monorok) pinned at git tag `v0.21.0` is the only third-party engine dependency.
- GPU backends are Vulkan 1.3, DX12 Ultimate, and Metal 3 through Monorok; this workspace has no database, queue, or network service.

## Decision History

Significant architectural choices are recorded in [`docs/decisions/`](./decisions/0000-template.md).
