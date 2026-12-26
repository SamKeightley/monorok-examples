# Monorok Examples & Showcases

Official standalone GPU showcases and **65 first-principles primitive demos** for [**Monorok Engine**](https://github.com/SamKeightley/Monorok) (`v0.21.0`), consolidated into a single zero-external-dependency Safe Rust Cargo workspace.

**Engine Repository:** [github.com/SamKeightley/Monorok](https://github.com/SamKeightley/Monorok) · **Developer Portal:** [samkeightley.github.io/Monorok](https://samkeightley.github.io/Monorok/)

---

## 4 Interactive 3D GPU Showcases

Every showcase includes full 360° Walk / Free-Fly exploration, `512×512` procedural normal-mapped PBR materials, live lighting/weather controls, and 3D spatial audio via the shared [`monorok-explorer`](./crates/monorok-explorer) crate.

| Showcase | Crate | Highlights | Run Command |
| :--- | :--- | :--- | :--- |
| **Brutalist Foundry** | [`showcases/foundry`](./showcases/foundry) | Disney PBR steel, `ChronoSurfaceHistory` temper-oxide iridescence, `EntropySHARC` furnace GI & GPU sparks | `cargo run --release -p monorok-showcase-foundry` |
| **Basalt Canyon** | [`showcases/canyon`](./showcases/canyon) | Procedural terrain, GPU meshlet LOD hierarchy, wind-instanced foliage & 4-cascade VSM shadows | `cargo run --release -p monorok-showcase-canyon` |
| **RTGI Cathedral** | [`showcases/cathedral`](./showcases/cathedral) | Hardware `VK_KHR_ray_query` / DXR 1.1 multi-bounce ReSTIR GI, stained-glass caustics & wet speculars | `cargo run --release -p monorok-showcase-cathedral` |
| **Volcanic Monoliths** | [`showcases/monolith`](./showcases/monolith) | Twilight volumetric rays, wet basalt reflections & SVGF denoising | `cargo run --release -p monorok-showcase-monolith` |

---

## 65 First-Principles Primitive Demos

All 65 runnable examples (`prim_01` through `prim_65`) live under [`primitives/`](./primitives) (`monorok-primitive-examples`) and support both interactive 3D windowed exploration and deterministic headless verification:

```bash
# Interactive 3D walk-around + spatial audio
cargo run --release -p monorok-primitive-examples --example prim_01_multiverse_engine

# Deterministic headless CLI verification
cargo run --release -p monorok-primitive-examples --example prim_01_multiverse_engine -- --headless
```

See [`primitives/README.md`](./primitives/README.md) for the complete catalog of all 65 primitive demos (`prim_01_multiverse_engine` through `prim_65_relativistic_deep_space_comms`).

---

## Workspace Layout

- [`crates/monorok-explorer`](./crates/monorok-explorer) — Shared 3D Walk/Free-Fly explorer, procedural `512×512` PBR texture generator, and WASAPI spatial audio rig.
- [`showcases/`](./showcases) — 4 standalone GPU visual & physics showcases (`foundry`, `canyon`, `cathedral`, `monolith`).
- [`primitives/`](./primitives) — All 65 standalone first-principles engine primitive examples.

## License

Dual-licensed under **MIT OR Apache-2.0**, matching [Monorok Engine](https://github.com/SamKeightley/Monorok).
