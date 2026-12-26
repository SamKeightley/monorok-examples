# Monorok Showcase — Meshlet Basalt Column Canyon & Virtual Shadow Maps

Standalone outdoor terrain, foliage, and 4-cascade `VSM` showcase built on **[Monorok Engine `v0.21.0`](https://github.com/SamKeightley/Monorok)** (`#![forbid(unsafe_code)]`, zero external Rust crate dependencies).

![Rendered live in Monorok v0.21.0](docs/preview.png)

## Highlights
- **Terrain-Following Hike & Free-Fly Exploration**: Hike naturally across the sculpted canyon slopes and weathered timber footbridge (`[V]` grounded Walk mode automatically tracks `sample_terrain_height(x, z)`) or fly through the natural basalt arch from any angle.
- **High-Resolution `512×512` 7-Mip PBR Texture Sets (`gHiResPbrArray`)**: Multi-map `Albedo + Tangent-Space Normal + Metallic/Roughness` textures for fractured canyon basalt, golden-lichen cliff columns, wet riverbed slate, and weathered bridge timber.
- **Meshlet LODs, Zero-Entity Foliage & 4-Cascade `VSM`**: `96×96` `RuntimeTerrainDesc` gorge, auto-decimated `MeshLodStep` palisades, wind-animated `RuntimeFoliageLayerDesc` alpine grass (`0` ECS entities), and crisp golden-hour Virtual Shadow Maps.
- **3D WASAPI Alpine Rapids Audio**: Procedural 48 kHz canyon breeze + 3D spatialized stream rapids emitters along the gorge + stone/snow footsteps.

## Interactive Controls

| Input | Action |
|---|---|
| `W A S D` / `Arrows` | Hike canyon terrain or fly (`Shift` to sprint) |
| `Q` / `E` / `Space` | Ascend / descend (or jump in grounded Walk mode) |
| `V` | Toggle **Terrain-Following Walk** vs **6-DOF Free-Fly** |
| `Right-Mouse Hold` or `Tab` | `360°` yaw / `±85°` pitch mouselook (`I J K L` keyboard look) |
| `Mouse Wheel` / `R` | Smooth zoom dolly / Reset to canyon overlook camera |
| `Y` / `M` / `T` | Cycle `ArtStyleMode` / Cycle all 6 `WeatherMode`s / Cycle `DisplayTonemap` |
| `[ ]` / `F` / `H` / `F12` | Sweep live Sun azimuth / Emit 3D water wavefront / Toggle HUD / Live Studio |

## Run Interactively or Capture a Reference Frame

```bash
cargo run --release
cargo run --release -- --frames 40 --screenshot docs/preview.png
```
