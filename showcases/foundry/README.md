# Monorok Showcase — Brutalist Foundry PBR, `EntropySHARC` Furnace & GPU Sparks

Standalone SI material-physics and blackbody furnace showcase built on **[Monorok Engine `v0.21.0`](https://github.com/SamKeightley/monorok)** (`#![forbid(unsafe_code)]`, zero external Rust crate dependencies).

![Rendered live in Monorok v0.21.0](docs/preview.png)

## Highlights
- **Full 360° Walk-Around & Free-Fly Exploration**: Walk across the oiled diamond-plate steel deck right up to the `ChronoSurfaceHistory` metallurgical billet rack, interlocking flywheels, and `1,340 K` induction crucible (`[V]` grounded Walk mode with metallic `FOOTSTEP_METAL` clanks).
- **High-Resolution `512×512` 7-Mip PBR Texture Sets (`gHiResPbrArray`)**: Multi-map `Albedo + Tangent-Space Normal + Metallic/Roughness` textures for industrial diamond-plate steel decking, board-formed brutalist concrete, and lathe-brushed forged metals.
- **SI `PhysicalSubstance` + `ChronoSurfaceHistory` + `EntropySHARC`**: Authentic Archard sliding burnish and Airy thin-film temper oxides (`502 K` straw, `546 K` violet, `590 K` blue), `1,340 K` Planck blackbody crucible radiance, and floor-bouncing GPU compute sparks.
- **3D WASAPI Foundry Acoustics**: Procedural 48 kHz transformer hum, 3D spatialized induction furnace roar & flywheel emitters, industrial `ReverbZone3D`, periodic 3D `MODAL_METAL` forge rings, and metallic footsteps.

## Interactive Controls

| Input | Action |
|---|---|
| `W A S D` / `Arrows` | Walk foundry deck or fly (`Shift` to sprint) |
| `Q` / `E` / `Space` | Ascend / descend (or jump in grounded Walk mode) |
| `V` | Toggle **Grounded Walk** vs **6-DOF Free-Fly** |
| `Right-Mouse Hold` or `Tab` | `360°` yaw / `±85°` pitch mouselook (`I J K L` keyboard look) |
| `Mouse Wheel` / `R` | Smooth zoom dolly / Reset to hero viewpoint |
| `Y` / `M` / `T` | Cycle `ArtStyleMode` / Cycle all 6 `WeatherMode`s / Cycle `DisplayTonemap` |
| `[ ]` / `F` / `H` / `F12` | Sweep live Sun azimuth / Emit 3D wavefront / Toggle HUD / Live Studio |

## Run Interactively or Capture a Reference Frame

```bash
cargo run --release
cargo run --release -- --frames 40 --screenshot docs/preview.png
```
