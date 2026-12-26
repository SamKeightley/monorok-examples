# Monorok Showcase — Cathedral Hardware RTGI & Wet Speculars

Standalone hardware ray-traced architectural showcase built on **[Monorok Engine `v0.21.0`](https://github.com/SamKeightley/monorok)** (`#![forbid(unsafe_code)]`, zero external Rust crate dependencies).

![Rendered live in Monorok v0.21.0](docs/preview.png)

## Highlights
- **Full 360° Walk-Around & Free-Fly Exploration**: Walk down the 6-bay vaulted nave up to the sanctuary altar and stained-glass lancet windows (`[V]` grounded Walk mode with cathedral stone footsteps) or fly freely up into the stone vault ribs.
- **High-Resolution `512×512` 7-Mip PBR Texture Sets (`gHiResPbrArray`)**: Multi-map `Albedo + Tangent-Space Normal + Metallic/Roughness` textures for wet polished slate pavers, coursed ashlar limestone masonry, and brushed sanctuary bronze.
- **Hardware `ReSTIR GI` + Stained-Glass Volumetrics**: Diagonal afternoon sunlight streaming through alternating amber and cobalt `dielectric_glass` clerestory lancets, subsurface beeswax candles (`subsurface_wax`), and `ReBLUR` wet-floor reflections.
- **3D WASAPI Cathedral Acoustics**: Procedural 48 kHz pipe-organ harmonic bed, 3D spatialized sanctuary choir emitters, long-tail cathedral `ReverbZone3D`, and physical stone footsteps.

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
| `T` / `[ ]` | Cycle `DisplayTonemap` / Sweep live Sun azimuth through clerestory windows |
| `F` / `H` / `F12` | Emit 3D sonar wavefront + chime / Toggle HUD / Open Live Studio Inspector |

## Run Interactively or Capture a Reference Frame

```bash
cargo run --release
cargo run --release -- --frames 40 --screenshot docs/preview.png
```
