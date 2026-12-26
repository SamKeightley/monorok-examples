# Monorok Showcase — Volcanic Basalt Monoliths at Twilight

Standalone hardware ray-traced showcase built on **[Monorok Engine `v0.21.0`](https://github.com/SamKeightley/Monorok)** (`#![forbid(unsafe_code)]`, zero external Rust crate dependencies).

![Rendered live in Monorok v0.21.0](docs/preview.png)

## Highlights
- **Full 360° Walk-Around & Free-Fly Exploration**: Walk grounded across the flooded slate sanctuary (`[V]` Walk mode with physical 3D footsteps and rain/snow surface ripples) or fly freely to inspect any monolith, crystal facet, or reflection from any angle.
- **High-Resolution `512×512` 7-Mip PBR Texture Sets (`gHiResPbrArray`)**: Multi-map `Albedo + Tangent-Space Normal + Metallic/Roughness` textures for coursed wet slate pavers, fractured volcanic columnar basalt, and brushed gold trim.
- **`RenderTier::HighEnd` (`VulkanAaaaPipeline` / `Dx12AaaaPipeline`)**: `ReSTIR DI` + Spatiotemporal `ReSTIR GI`, 5-cascade `SHARC` radiance cache, `ReBLUR` wet-slate reflections, Cauchy dispersive `dielectric_glass` core crystal, volumetric crepuscular rays, and `65K` GPU compute forge embers.
- **3D WASAPI Spatial Audio**: Procedural 48 kHz twilight wind & harmonic drone bed, 3D spatialized crystal/brazier emitters, `ReverbZone3D`, and physical stone/snow footsteps.

## Interactive Controls

| Input | Action |
|---|---|
| `W A S D` / `Arrows` | Walk or fly horizontally (`Shift` to sprint) |
| `Q` / `E` / `Space` | Ascend / descend (or jump in grounded Walk mode) |
| `V` | Toggle **Grounded Walk** vs **6-DOF Free-Fly** |
| `Right-Mouse Hold` or `Tab` | `360°` yaw / `±85°` pitch mouselook (`I J K L` keyboard look) |
| `Mouse Wheel` / `R` | Smooth zoom dolly / Reset to composed hero camera |
| `Y` | Cycle `ArtStyleMode` (`Physical`, `PainterlyKuwahara`, `PhysicalCelInk`, `RetroBlueNoiseDither`) |
| `M` | Cycle all 6 `WeatherMode`s (`Clear`, `GoldenHour`, `OvercastFog`, `HeavyRain`, `Thunderstorm`, `SnowBlizzard`) |
| `T` / `[ ]` | Cycle `DisplayTonemap` (`AgX Punchy`, `ACES`, `AgX Neutral`) / Sweep live Sun azimuth |
| `F` / `H` / `F12` | Emit 3D sonar water wavefront + chime / Toggle HUD / Open Live Studio Inspector |

## Run Interactively or Capture a Reference Frame

```bash
# Launch interactive 1600x1000 desktop window with 3D spatial audio & walk-around camera
cargo run --release

# Render 40 converged RTGI frames offscreen and save PNG
cargo run --release -- --frames 40 --screenshot docs/preview.png
```
