#![forbid(unsafe_code)]
//! Shared runner, `512×512` PBR laboratory material upgrader, 360° Walk / Free-Fly Explorer,
//! Environmental Controls, 3D WASAPI Spatial Audio, and HUD dashboard for all 65 official
//! Monorok Industry-First Primitive examples (`v0.21.0`).
//!
//! Every example implements [`PrimitiveDemo`] and runs in two zero-friction modes:
//! - **Interactive 3D Walk-Around + Spatial Audio Window (default):**
//!   `cargo run --release --example prim_01_multiverse_engine`
//! - **Deterministic Headless CI / CLI Verification:**
//!   `cargo run --release --example prim_01_multiverse_engine -- --headless`

pub use monorok_explorer as explorer;

use explorer::{
    build_coursed_slate_pbr, build_industrial_metal_pbr, build_timber_grain_pbr,
    build_volcanic_rock_pbr, init_soundscape, FreeWalkExplorer, SoundscapePreset,
};
use monorok::platform::WindowConfig;
use monorok::prelude::*;
use monorok::AudioClipId;

/// Single telemetry row displayed both in the `Canvas2D` HUD card and on `stdout` in `--headless` mode.
#[derive(Clone, Debug)]
pub struct TelemetryMetric {
    pub label: String,
    pub value: String,
    pub bar_01: Option<f32>,
}

impl TelemetryMetric {
    #[must_use]
    pub fn text(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            bar_01: None,
        }
    }

    #[must_use]
    pub fn gauge(label: impl Into<String>, value: impl Into<String>, bar_01: f32) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            bar_01: Some(bar_01.clamp(0.0, 1.0)),
        }
    }
}

/// Trait implemented by each of the 41 standalone Industry-First Primitive demonstrations.
pub trait PrimitiveDemo: Sized + 'static {
    const NUMBER: u32;
    const SLUG: &'static str;
    const TITLE: &'static str;
    const RUST_SYMBOL: &'static str;
    const SPEC_IDS: &'static str;
    const INTERACTION_HINT: Option<&'static str> = None;

    /// Initializes the 3D scene, runs or seeds the primitive under test, asserts core invariants,
    /// and returns `(Self, initial_metrics)`.
    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>);

    /// Optional per-tick live update when running interactively or across multiple headless ticks.
    fn step_demo(
        &mut self,
        _ctx: &mut EngineContext,
        _dt: f32,
        _metrics: &mut Vec<TelemetryMetric>,
    ) {
    }

    /// Optional interactive Kishōtenketsu *Ketsu* toybox trigger fired on `[G]` or `[Enter]`.
    fn trigger_experiment(
        &mut self,
        _ctx: &mut EngineContext,
        _metrics: &mut Vec<TelemetryMetric>,
    ) {
    }
}

/// Automatically upgrades untextured opaque materials registered by `D::setup_demo` with high-res
/// `512×512` 7-mip `gHiResPbrArray` `Albedo + Tangent-Space Normal + Metallic/Roughness` maps,
/// frames the perimeter of the testbench with architectural basalt/bronze stanchions, and starts
/// the 3D WASAPI acoustic lab soundscape.
fn enrich_laboratory_pbr_and_audio(ctx: &mut EngineContext, seed_offset: u32) {
    let slate_floor_pbr = build_coursed_slate_pbr(
        ctx,
        [228, 234, 244],
        [108, 114, 128],
        10,
        8,
        true,
        0x921A_0001_u32.wrapping_add(seed_offset),
    );
    let stone_masonry_pbr = build_volcanic_rock_pbr(
        ctx,
        [232, 230, 224],
        [136, 130, 120],
        0x921A_0002_u32.wrapping_add(seed_offset),
    );
    let brushed_metal_pbr = build_industrial_metal_pbr(
        ctx,
        [238, 240, 244],
        false,
        0x921A_0003_u32.wrapping_add(seed_offset),
    );
    let timber_oak_pbr = build_timber_grain_pbr(
        ctx,
        [232, 214, 188],
        [162, 136, 104],
        0x921A_0004_u32.wrapping_add(seed_offset),
    );

    let existing_mats: Vec<RuntimeMaterialDesc> = ctx.assets.materials().to_vec();
    for (slot_idx, mat) in existing_mats.into_iter().enumerate() {
        if mat.albedo_texture.is_some()
            || mat.normal_texture.is_some()
            || mat.alpha_cutoff > 0.0
            || mat.base_color[3] < 0.98
        {
            continue;
        }
        let upgraded = if slot_idx == 0 {
            let mut floor_mat = slate_floor_pbr.apply_to(mat, 8.0);
            floor_mat.roughness = floor_mat.roughness.min(0.16);
            floor_mat.clearcoat = floor_mat.clearcoat.max(0.76);
            floor_mat.clearcoat_roughness = 0.045;
            floor_mat
        } else if mat.metallic >= 0.45 {
            brushed_metal_pbr.apply_to(mat, 3.0)
        } else if mat.base_color[0] > mat.base_color[2] * 1.35 && mat.roughness >= 0.55 {
            timber_oak_pbr.apply_to(mat, 3.0)
        } else {
            stone_masonry_pbr.apply_to(mat, 2.5)
        };
        let _ = ctx.assets.update_material(slot_idx as u32, upgraded);
    }

    // Perimeter basalt & brushed-bronze reference stanchions so 360° walk-around has rich depth cues:
    let pillar_mesh = ctx
        .assets
        .register_mesh(RuntimeMeshAsset::cylinder(0.28, 2.6, 20));
    let cap_mesh = ctx
        .assets
        .register_mesh(RuntimeMeshAsset::uv_sphere(0.32, 16, 24));
    let stanchion_stone = ctx.assets.register_material(stone_masonry_pbr.apply_to(
        RuntimeMaterialDesc {
            base_color: [0.22, 0.24, 0.28, 1.0],
            metallic: 0.12,
            roughness: 0.48,
            ..RuntimeMaterialDesc::default()
        },
        2.5,
    ));
    let stanchion_bronze = ctx.assets.register_material(brushed_metal_pbr.apply_to(
        RuntimeMaterialDesc {
            base_color: [0.88, 0.64, 0.30, 1.0],
            metallic: 0.94,
            roughness: 0.18,
            ..RuntimeMaterialDesc::default()
        },
        3.0,
    ));
    for (sx, sz) in [(-6.8_f32, -4.8_f32), (6.8, -4.8), (-6.8, 4.8), (6.8, 4.8)] {
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(sx, 1.3, sz),
            Vec3::ONE,
            pillar_mesh,
            stanchion_stone,
        );
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(sx, 2.72, sz),
            Vec3::ONE,
            cap_mesh,
            stanchion_bronze,
        );
    }
    let _ = ctx.spawn_point_light(
        Vec3::new(2.8, 3.6, 2.4),
        PointLight {
            color: Vec3::new(1.0, 0.78, 0.52),
            intensity_lumens: 12.0,
            range_m: 14.0,
            source_radius_m: 0.12,
            cast_shadows: true,
        },
    );

    init_soundscape(
        ctx,
        SoundscapePreset::AcousticLab,
        &[Vec3::new(0.0, 1.1, 0.0)],
    );
}

struct DemoHost<D: PrimitiveDemo> {
    demo: D,
    metrics: Vec<TelemetryMetric>,
    explorer: FreeWalkExplorer,
    frame_idx: u64,
    capture_frame: Option<u64>,
    screenshot_path: Option<String>,
}

impl<D: PrimitiveDemo> Game for DemoHost<D> {
    fn setup(ctx: &mut EngineContext) -> Self {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let max_frames = args
            .windows(2)
            .find(|w| w[0] == "--frames")
            .and_then(|w| w[1].parse::<u64>().ok());
        let screenshot_path = args
            .windows(2)
            .find(|w| w[0] == "--screenshot")
            .map(|w| w[1].clone());
        let headless_only = args.iter().any(|a| a == "--headless") && screenshot_path.is_none();

        ctx.environment.camera_eye = Vec3::new(0.0, 2.85, 7.8);
        ctx.environment.camera_target = Vec3::new(0.0, 1.0, 0.0);
        ctx.environment.fov_y_degrees = 52.0;
        ctx.environment.sun_direction = Vec3::new(-0.48, -0.68, -0.55).normalize_or_zero();
        ctx.environment.volumetric_fog_density = 0.0030;
        ctx.environment.god_ray_intensity = 0.85;
        ctx.environment.bloom_intensity = 0.20;

        let (demo, metrics) = D::setup_demo(ctx);

        if !headless_only {
            enrich_laboratory_pbr_and_audio(ctx, D::NUMBER.wrapping_mul(97));
        }

        let explorer = FreeWalkExplorer::new(ctx, 0.0, 1.70, AudioClipId::FOOTSTEP_STONE);

        println!(
            "[PASS] Primitive #{:02} ({}) — {} [{}]",
            D::NUMBER,
            D::SPEC_IDS,
            D::TITLE,
            D::RUST_SYMBOL
        );
        for m in &metrics {
            println!("       • {}: {}", m.label, m.value);
        }

        Self {
            demo,
            metrics,
            explorer,
            frame_idx: 0,
            capture_frame: screenshot_path
                .as_ref()
                .map(|_| max_frames.unwrap_or(28).saturating_sub(1)),
            screenshot_path,
        }
    }

    fn fixed_update(&mut self, ctx: &mut EngineContext, dt: f32) {
        self.demo.step_demo(ctx, dt, &mut self.metrics);
    }

    fn update(&mut self, ctx: &mut EngineContext, dt: f32) {
        if ctx.is_key_down(KeyCode::Escape) {
            ctx.request_quit();
            return;
        }

        if ctx.key_just_pressed(KeyCode::KeyG) || ctx.key_just_pressed(KeyCode::Enter) {
            self.demo.trigger_experiment(ctx, &mut self.metrics);
        }
        self.explorer.update(ctx, dt);
        if !self.explorer.show_hud {
            return;
        }

        // 1. Top-Left Archival Telemetry Panel:
        let extra_hint_h = if D::INTERACTION_HINT.is_some() {
            26.0
        } else {
            0.0
        };
        let panel_w = 556.0;
        let panel_h = 88.0 + (self.metrics.len() as f32) * 26.0 + extra_hint_h;
        ctx.canvas_2d.rect(
            Rect::new(20.0, 18.0, panel_w, panel_h),
            Color::rgba8(12, 14, 20, 214),
        );
        ctx.canvas_2d.rect(
            Rect::new(20.0, 18.0, panel_w, 2.5),
            Color::rgba8(224, 159, 62, 225),
        );
        ctx.canvas_2d.text(
            format!("PRIMITIVE #{:02} · {}", D::NUMBER, D::SPEC_IDS),
            Vec2::new(36.0, 30.0),
            13.0,
            Color::GOLD,
        );
        ctx.canvas_2d
            .text(D::TITLE, Vec2::new(36.0, 48.0), 15.5, Color::RAYWHITE);
        ctx.canvas_2d.text(
            D::RUST_SYMBOL,
            Vec2::new(36.0, 68.0),
            12.0,
            Color::rgba8(168, 178, 198, 255),
        );

        for (i, m) in self.metrics.iter().enumerate() {
            let y = 94.0 + (i as f32) * 26.0;
            ctx.canvas_2d.text(
                format!("{}: {}", m.label, m.value),
                Vec2::new(36.0, y),
                13.0,
                Color::rgba8(232, 236, 244, 255),
            );
            if let Some(fill) = m.bar_01 {
                let bx = 420.0;
                let bw = 122.0;
                ctx.canvas_2d.rect(
                    Rect::new(bx, y + 2.0, bw, 10.0),
                    Color::rgba8(38, 44, 56, 235),
                );
                ctx.canvas_2d.rect(
                    Rect::new(bx, y + 2.0, bw * fill, 10.0),
                    Color::rgba8(224, 159, 62, 245),
                );
            }
        }
        if let Some(hint) = D::INTERACTION_HINT {
            let hy = 94.0 + (self.metrics.len() as f32) * 26.0 + 2.0;
            ctx.canvas_2d.text(
                hint,
                Vec2::new(36.0, hy),
                12.5,
                Color::rgba8(116, 226, 186, 255),
            );
        }

        // 2. Top-Right Interactive Walk / Fly & Environmental Controls Bar (zero overlap!):
        let loco = if self.explorer.walk_locked_to_ground {
            "WALK"
        } else {
            "FREE-FLY"
        };
        ctx.canvas_2d.rect(
            Rect::new(588.0, 18.0, 992.0, 48.0),
            Color::rgba8(10, 12, 18, 200),
        );
        ctx.canvas_2d.rect(
            Rect::new(588.0, 18.0, 992.0, 2.0),
            Color::rgba8(224, 159, 62, 220),
        );
        ctx.canvas_2d.text(
            format!(
                "[WASD/QE] {} ([V] toggle, [Shift] sprint, [R] reset) | [RMB/Tab] 360° LOOK | [Scroll] Zoom",
                loco
            ),
            Vec2::new(602.0, 25.0),
            13.0,
            Color::RAYWHITE,
        );
        ctx.canvas_2d.text(
            format!(
                "[Y] Art: {} | [M] Weather: {} | [T] {} | [[ / ]] Sun | [F] Wave Ping | [H] Hide HUD | [F12] Studio",
                ctx.environment.art_style.label(),
                ctx.environment.weather_mode.label(),
                ctx.environment.tonemap_mode.label(),
            ),
            Vec2::new(602.0, 44.0),
            12.0,
            Color::rgba8(216, 182, 112, 255),
        );
    }

    fn late_update(&mut self, ctx: &mut EngineContext, _dt: f32) {
        if Some(self.frame_idx) == self.capture_frame {
            if let Some(path) = self.screenshot_path.take() {
                ctx.request_screenshot(path);
            }
        }
        self.frame_idx += 1;
    }
}

/// Runs a [`PrimitiveDemo`] either headlessly (`--headless`) or in a live `1600×1000` Vulkan 1.3 window.
#[allow(clippy::missing_panics_doc)]
pub fn run_primitive_demo<D: PrimitiveDemo>() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let max_frames = args
        .windows(2)
        .find(|w| w[0] == "--frames")
        .and_then(|w| w[1].parse::<u64>().ok());
    let screenshot = args.windows(2).any(|w| w[0] == "--screenshot");
    let headless_only = args.iter().any(|a| a == "--headless") && !screenshot;

    let engine = Engine {
        window: WindowConfig {
            title: format!(
                "Monorok Primitive #{:02} — {} ({})",
                D::NUMBER,
                D::TITLE,
                D::SLUG
            ),
            width: 1600,
            height: 1000,
            borderless_fullscreen: false,
            dpi_scale_percent: 100,
            hdr_scrgb: false,
        },
        fixed_dt_nanos: FixedClock::HZ_60_NANOS,
    };

    if headless_only {
        let ticks = max_frames.unwrap_or(12);
        let summary = engine.run_headless::<DemoHost<D>>(ticks);
        assert_eq!(summary.fixed_ticks_run, ticks);
    } else {
        let frames = max_frames.or_else(|| screenshot.then_some(28));
        engine
            .run_windowed::<DemoHost<D>>(frames.is_none(), frames)
            .expect("Monorok primitive example completed cleanly");
    }
}
