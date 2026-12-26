#![forbid(unsafe_code)]
//! Volcanic Basalt Monoliths at Twilight — Official Monorok Hero Showcase Scene.
//!
//! Features full 360° Walk / Free-Fly camera exploration, live environmental & sun controls,
//! `512×512` 7-mip normal-mapped PBR materials (`gHiResPbrArray`), flooded wet-slate `ReBLUR`
//! reflections, `SurfaceInteractionStamp` water ripples, a dispersive crystal monolith core,
//! volumetric twilight sun shafts, GPU compute forge embers, and 3D WASAPI spatial sound.

use monorok_explorer as explorer;

use std::f32::consts::TAU;

use explorer::{
    build_coursed_slate_pbr, build_industrial_metal_pbr, build_volcanic_rock_pbr, init_soundscape,
    FreeWalkExplorer, SoundscapePreset,
};
use monorok::platform::WindowConfig;
use monorok::prelude::*;
use monorok::AudioClipId;

struct MonolithTwilightScene {
    core_crystal: Entity,
    explorer: FreeWalkExplorer,
    frame_idx: u64,
    capture_frame: Option<u64>,
    screenshot_path: Option<String>,
    time_s: f32,
}

/// Generates a tapered 6-sided columnar volcanic basalt prism with flat top bevel.
fn build_hex_basalt_column(radius: f32, height: f32, taper: f32) -> RuntimeMeshAsset {
    let sides = 6u32;
    let half_h = height * 0.5;
    let top_r = radius * taper;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for i in 0..sides {
        let a0 = (i as f32 / sides as f32) * TAU;
        let a1 = ((i + 1) as f32 / sides as f32) * TAU;
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();

        let p0 = Vec3::new(c0 * radius, -half_h, s0 * radius);
        let p1 = Vec3::new(c1 * radius, -half_h, s1 * radius);
        let p2 = Vec3::new(c1 * top_r, half_h, s1 * top_r);
        let p3 = Vec3::new(c0 * top_r, half_h, s0 * top_r);
        let n = (p1 - p0).cross(p3 - p0).normalize_or_zero();

        let base = positions.len() as u32;
        positions.extend_from_slice(&[
            [p0.x, p0.y, p0.z],
            [p1.x, p1.y, p1.z],
            [p2.x, p2.y, p2.z],
            [p3.x, p3.y, p3.z],
        ]);
        normals.extend_from_slice(&[[n.x, n.y, n.z]; 4]);
        uvs.extend_from_slice(&[[0.0, 2.5], [1.0, 2.5], [1.0, 0.0], [0.0, 0.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    let cap_center = positions.len() as u32;
    positions.push([0.0, half_h, 0.0]);
    normals.push([0.0, 1.0, 0.0]);
    uvs.push([0.5, 0.5]);
    for i in 0..=sides {
        let a = (i as f32 / sides as f32) * TAU;
        let (s, c) = a.sin_cos();
        positions.push([c * top_r, half_h, s * top_r]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([0.5 + 0.5 * c, 0.5 + 0.5 * s]);
    }
    for i in 0..sides {
        indices.extend_from_slice(&[cap_center, cap_center + 1 + i + 1, cap_center + 1 + i]);
    }

    RuntimeMeshAsset {
        positions,
        normals,
        uvs,
        indices,
        deformable: false,
    }
}

impl Game for MonolithTwilightScene {
    #[allow(clippy::too_many_lines)]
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

        // Low golden-twilight directional sun raking across basalt clefts onto wet slate:
        ctx.environment.camera_eye = Vec3::new(0.0, 2.55, 11.4);
        ctx.environment.camera_target = Vec3::new(0.0, 2.85, -2.5);
        ctx.environment.fov_y_degrees = 48.0;
        ctx.environment.sun_direction = Vec3::new(-0.56, -0.36, -0.74).normalize_or_zero();
        ctx.environment.sun_color = Vec3::new(1.0, 0.72, 0.44);
        ctx.environment.sun_illuminance_lux = 52_000.0;
        ctx.environment.sky_intensity = 0.78;
        ctx.environment.sky_tint = Vec3::new(0.56, 0.68, 0.96);
        ctx.environment.volumetric_fog_density = 0.0032;
        ctx.environment.fog_height_falloff = 0.14;
        ctx.environment.god_ray_intensity = 0.95;
        ctx.environment.weather_mode = WeatherMode::GoldenHour;
        ctx.environment.weather_intensity = 0.62;
        ctx.environment.bloom_intensity = 0.20;
        ctx.environment.exposure_ev100 = 0.12;

        let floor_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(56.0, 56.0, 4, 4));
        let hex_mesh = ctx
            .assets
            .register_mesh(build_hex_basalt_column(1.0, 1.0, 0.90));
        let knot_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::trefoil_knot(0.72, 0.15, 96, 18));
        let sphere_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.32, 20, 32));

        // 512×512 7-mip PBR Texture Sets (Albedo + Tangent-Space Normal + Metallic/Roughness):
        let wet_slate_pbr = build_coursed_slate_pbr(
            ctx,
            [225, 232, 245],
            [92, 98, 112],
            10,
            8,
            true,
            0xB45A_1701,
        );
        let basalt_pbr = build_volcanic_rock_pbr(ctx, [215, 220, 232], [118, 102, 88], 0xB45A_1702);
        let brushed_gold_pbr = build_industrial_metal_pbr(ctx, [242, 232, 210], false, 0xB45A_1703);

        let wet_slate_mat = ctx.assets.register_material(wet_slate_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.17, 0.19, 0.24, 1.0],
                metallic: 0.08,
                roughness: 0.065,
                clearcoat: 0.94,
                clearcoat_roughness: 0.03,
                ..RuntimeMaterialDesc::default()
            },
            14.0,
        ));
        let basalt_mat = ctx.assets.register_material(basalt_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.15, 0.16, 0.19, 1.0],
                metallic: 0.18,
                roughness: 0.34,
                clearcoat: 0.45,
                clearcoat_roughness: 0.12,
                ..RuntimeMaterialDesc::default()
            },
            2.2,
        ));
        let gold_trim_mat = ctx.assets.register_material(brushed_gold_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.92, 0.66, 0.28, 1.0],
                metallic: 0.95,
                roughness: 0.18,
                ..RuntimeMaterialDesc::default()
            },
            3.0,
        ));
        let crystal_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [0.98, 0.86, 0.74],
                1.78,
                0.025,
                0.08,
            ));
        let ember_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::particle_additive(
                None,
                [1.0, 0.46, 0.14, 1.0],
                1.8,
                false,
            ));

        let _ = ctx.spawn_mesh_with_material(Vec3::ZERO, Vec3::ONE, floor_mesh, wet_slate_mat);

        // Stepped hexagonal altar dais & twin towering split-monolith gate:
        for step in 0..3 {
            let r = 4.6 - (step as f32) * 1.05;
            let h = 0.28;
            let y = 0.14 + (step as f32) * 0.28;
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(0.0, y, -2.5),
                Vec3::new(r, h, r),
                hex_mesh,
                basalt_mat,
            );
        }

        // Twin central carved basalt monoliths framing the molten dispersive core:
        for side in [-1.0_f32, 1.0_f32] {
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(side * 1.55, 3.8, -2.5),
                Vec3::new(0.92, 7.2, 0.92),
                hex_mesh,
                basalt_mat,
            );
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(side * 1.55, 0.95, -2.5),
                Vec3::new(1.02, 0.12, 1.02),
                hex_mesh,
                gold_trim_mat,
            );
        }

        // Surrounding colonnade of volcanic basalt columns rising from the flooded slate:
        let ring_columns: [(f32, f32, f32, f32); 14] = [
            (-5.4, -0.8, 0.78, 4.6),
            (5.4, -0.8, 0.78, 4.9),
            (-7.2, -4.2, 1.05, 6.8),
            (7.2, -4.2, 1.05, 6.4),
            (-4.2, -6.6, 0.85, 5.5),
            (4.2, -6.6, 0.85, 5.8),
            (-9.5, -8.5, 1.35, 9.2),
            (9.5, -8.5, 1.35, 8.8),
            (-2.4, -9.8, 0.95, 7.6),
            (2.4, -9.8, 0.95, 7.4),
            (-6.4, 2.8, 0.62, 2.6),
            (6.4, 2.8, 0.62, 2.9),
            (-3.6, 4.2, 0.48, 1.4),
            (3.6, 4.2, 0.48, 1.5),
        ];
        for (x, z, r, h) in ring_columns {
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(x, h * 0.5, z),
                Vec3::new(r, h, r),
                hex_mesh,
                basalt_mat,
            );
        }

        // Dispersive crystal heart + glowing forge braziers casting warm indirect bounce & reflections:
        let core_crystal = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 3.15, -2.5),
            Vec3::splat(1.15),
            knot_mesh,
            crystal_mat,
        );
        let _ = ctx.spawn_point_light(
            Vec3::new(0.0, 3.15, -2.0),
            PointLight {
                color: Vec3::new(1.0, 0.48, 0.18),
                intensity_lumens: 20.0,
                range_m: 16.0,
                source_radius_m: 0.18,
                cast_shadows: true,
            },
        );
        for sx in [-3.1_f32, 3.1_f32] {
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(sx, 0.65, 1.6),
                Vec3::splat(0.75),
                sphere_mesh,
                gold_trim_mat,
            );
            let _ = ctx.spawn_point_light(
                Vec3::new(sx, 1.25, 1.6),
                PointLight {
                    color: Vec3::new(1.0, 0.60, 0.26),
                    intensity_lumens: 9.5,
                    range_m: 10.0,
                    source_radius_m: 0.10,
                    cast_shadows: false,
                },
            );
        }

        // Expanding water ripples on the flooded foreground slate + rising GPU compute embers:
        ctx.push_surface_stamp(SurfaceInteractionStamp {
            position: Vec3::new(0.0, 0.0, 3.5),
            radius_m: 4.2,
            age_sec: 0.38,
            strength: 0.85,
            is_snow_track: false,
            is_sonar_wavefront: false,
        });
        ctx.push_surface_stamp(SurfaceInteractionStamp {
            position: Vec3::new(-2.2, 0.0, 5.2),
            radius_m: 2.8,
            age_sec: 0.22,
            strength: 0.65,
            is_snow_track: false,
            is_sonar_wavefront: false,
        });
        let vfx = ctx.spawn_vfx_emitter(RuntimeVfxEmitterDesc::ember_plume(
            Vec3::new(0.0, 1.0, -2.5),
            ember_mat,
        ));
        let _ = ctx.emit_vfx_burst(vfx, 96);

        // Diegetic 3D WASAPI Soundscape (Twilight wind drone + 3D spatial crystal & brazier hum):
        init_soundscape(
            ctx,
            SoundscapePreset::TwilightMonolith,
            &[
                Vec3::new(0.0, 3.15, -2.5),
                Vec3::new(-3.1, 1.15, 1.6),
                Vec3::new(3.1, 1.15, 1.6),
            ],
        );
        let explorer = FreeWalkExplorer::new(ctx, 0.0, 1.75, AudioClipId::FOOTSTEP_STONE);

        Self {
            core_crystal,
            explorer,
            frame_idx: 0,
            capture_frame: screenshot_path
                .as_ref()
                .map(|_| max_frames.unwrap_or(40).saturating_sub(1)),
            screenshot_path,
            time_s: 0.0,
        }
    }

    fn update(&mut self, ctx: &mut EngineContext, dt: f32) {
        if ctx.is_key_down(KeyCode::Escape) {
            ctx.request_quit();
            return;
        }
        self.time_s += dt;
        self.explorer.update(ctx, dt);
        if let Some(tr) = ctx.world.transforms.get_mut(self.core_crystal) {
            tr.rotation = Quat::from_rotation_y(0.45 + self.time_s * 0.35);
        }
        if self.screenshot_path.is_none() {
            self.explorer.draw_hud(ctx, "BASALT MONOLITHS");
        }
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let max_frames = args
        .windows(2)
        .find(|w| w[0] == "--frames")
        .and_then(|w| w[1].parse::<u64>().ok())
        .or_else(|| {
            args.windows(2)
                .any(|w| w[0] == "--screenshot")
                .then_some(40)
        });
    let headless = args.iter().any(|a| a == "--headless") || max_frames.is_some();

    let engine = Engine {
        window: WindowConfig {
            title: "Monorok Showcase — Volcanic Basalt Monoliths at Twilight".to_string(),
            width: 1600,
            height: 1000,
            borderless_fullscreen: false,
            dpi_scale_percent: 100,
            hdr_scrgb: false,
        },
        fixed_dt_nanos: FixedClock::HZ_60_NANOS,
    };
    engine
        .run_windowed::<MonolithTwilightScene>(!headless, max_frames)
        .expect("Monolith showcase executed cleanly");
}
