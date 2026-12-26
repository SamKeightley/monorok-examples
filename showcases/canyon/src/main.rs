#![forbid(unsafe_code)]
//! Meshlet Basalt Column Canyon & Virtual Shadow Maps — Official Monorok Showcase Scene.
//!
//! Features full 360° Walk / Free-Fly camera exploration (terrain-following hikes + free flight),
//! live environmental & sun controls, `512×512` 7-mip normal-mapped PBR materials (`gHiResPbrArray`),
//! tiered hexagonal basalt cliffs with auto-decimated `MeshLodStep` chains, wind-animated zero-entity
//! `RuntimeFoliageLayerDesc` alpine meadow tufts, 4-cascade `VSM` shadows, and 3D WASAPI rapids audio.

use monorok_explorer as explorer;

use std::f32::consts::TAU;

use explorer::{
    build_coursed_slate_pbr, build_timber_grain_pbr, build_volcanic_rock_pbr, init_soundscape,
    FreeWalkExplorer, SoundscapePreset,
};
use monorok::platform::WindowConfig;
use monorok::prelude::*;
use monorok::{AudioClipId, RuntimeFoliageLayerDesc, RuntimeTerrainDesc};

struct BasaltCanyonScene {
    explorer: FreeWalkExplorer,
    frame_idx: u64,
    capture_frame: Option<u64>,
    screenshot_path: Option<String>,
}

/// Generates a 6-sided columnar volcanic basalt prism with beveled hexagonal cap.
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

impl Game for BasaltCanyonScene {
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

        // Golden-hour alpine sun raking diagonally across the basalt gorge for crisp 4-cascade VSM shadows:
        ctx.environment.camera_eye = Vec3::new(0.0, 5.8, 22.0);
        ctx.environment.camera_target = Vec3::new(0.0, 6.2, -28.0);
        ctx.environment.fov_y_degrees = 50.0;
        ctx.environment.sun_direction = Vec3::new(-0.58, -0.44, -0.68).normalize_or_zero();
        ctx.environment.sun_color = Vec3::new(1.0, 0.84, 0.62);
        ctx.environment.sun_illuminance_lux = 105_000.0;
        ctx.environment.sky_intensity = 0.92;
        ctx.environment.sky_tint = Vec3::new(0.66, 0.80, 1.0);
        ctx.environment.volumetric_fog_density = 0.0028;
        ctx.environment.fog_height_falloff = 0.12;
        ctx.environment.god_ray_intensity = 0.90;
        ctx.environment.weather_mode = WeatherMode::GoldenHour;
        ctx.environment.weather_intensity = 0.45;
        ctx.environment.bloom_intensity = 0.18;
        ctx.environment.exposure_ev100 = 0.20;

        // 512×512 7-mip PBR Texture Sets (Albedo + Tangent-Space Normal + Metallic/Roughness):
        let canyon_rock_pbr =
            build_volcanic_rock_pbr(ctx, [222, 220, 214], [116, 108, 96], 0xCA41_0901);
        let lichen_rock_pbr =
            build_volcanic_rock_pbr(ctx, [230, 224, 198], [168, 152, 92], 0xCA41_0902);
        let wet_river_pbr = build_coursed_slate_pbr(
            ctx,
            [210, 226, 238],
            [92, 108, 120],
            14,
            10,
            true,
            0xCA41_0903,
        );
        let timber_pbr = build_timber_grain_pbr(ctx, [214, 178, 134], [138, 104, 68], 0xCA41_0904);

        let terrain_mat = ctx.assets.register_material(canyon_rock_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.36, 0.35, 0.31, 1.0],
                metallic: 0.04,
                roughness: 0.80,
                ..RuntimeMaterialDesc::default()
            },
            26.0,
        ));
        let basalt_cliff_mat = ctx.assets.register_material(canyon_rock_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.24, 0.25, 0.28, 1.0],
                metallic: 0.14,
                roughness: 0.54,
                ..RuntimeMaterialDesc::default()
            },
            2.4,
        ));
        let warm_lichen_basalt_mat = ctx.assets.register_material(lichen_rock_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.40, 0.37, 0.28, 1.0],
                metallic: 0.06,
                roughness: 0.66,
                ..RuntimeMaterialDesc::default()
            },
            2.6,
        ));
        let river_slate_mat = ctx.assets.register_material(wet_river_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.16, 0.20, 0.24, 1.0],
                metallic: 0.06,
                roughness: 0.055,
                clearcoat: 0.96,
                clearcoat_roughness: 0.025,
                ..RuntimeMaterialDesc::default()
            },
            16.0,
        ));
        let timber_mat = ctx.assets.register_material(timber_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.58, 0.44, 0.30, 1.0],
                metallic: 0.02,
                roughness: 0.72,
                ..RuntimeMaterialDesc::default()
            },
            3.0,
        ));
        let grass_mat = ctx.assets.register_material(RuntimeMaterialDesc {
            base_color: [0.28, 0.44, 0.20, 1.0],
            metallic: 0.0,
            roughness: 0.76,
            sheen_intensity: 0.22,
            sheen_roughness: 0.6,
            ..RuntimeMaterialDesc::default()
        });

        // Sculpt a deep U-shaped canyon valley through a 96x96 ridge-valley heightfield:
        let cols = 96usize;
        let rows = 96usize;
        let world_size = Vec3::new(110.0, 22.0, 120.0);
        let mut terrain =
            RuntimeTerrainDesc::procedural_ridge_valley(cols, rows, world_size, terrain_mat);
        terrain.center = Vec3::new(0.0, 0.0, -14.0);
        terrain.snow_line_m = 18.5;
        for iz in 0..rows {
            let vz = (iz as f32 / (rows - 1) as f32) - 0.5;
            let wz = vz * world_size.z + terrain.center.z;
            let meander_x = (wz * 0.055).sin() * 3.8;
            for ix in 0..cols {
                let ux = (ix as f32 / (cols - 1) as f32) - 0.5;
                let wx = ux * world_size.x;
                let dist_from_gorge = (wx - meander_x).abs();
                let river_trough = (dist_from_gorge / 4.2).clamp(0.0, 1.0) * 0.095;
                let wall_t = ((dist_from_gorge - 4.2) / 14.0).clamp(0.0, 1.0);
                let gorge_profile = wall_t * wall_t * (3.0 - 2.0 * wall_t);
                let base_h = terrain.heights[iz * cols + ix];
                terrain.heights[iz * cols + ix] =
                    (0.005 + river_trough + gorge_profile * (0.48 + 0.44 * base_h))
                        .clamp(0.005, 1.0);
            }
        }
        let _ = ctx.set_terrain(terrain);

        // Reflective meltwater stream winding down the canyon floor:
        let stream_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(14.0, 110.0, 2, 16));
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 1.95, -14.0),
            Vec3::ONE,
            stream_mesh,
            river_slate_mat,
        );

        // Weathered timber hiker footbridge spanning the canyon rapids at z = 6.5:
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let bridge_x = (6.5_f32 * 0.055).sin() * 3.8;
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(bridge_x, 2.38, 6.5),
            Vec3::new(9.6, 0.22, 1.85),
            box_mesh,
            timber_mat,
        );
        for rail_z in [5.65_f32, 7.35] {
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(bridge_x, 3.18, rail_z),
                Vec3::new(9.6, 0.12, 0.12),
                box_mesh,
                timber_mat,
            );
            for post_x in [-4.2_f32, -1.4, 1.4, 4.2] {
                let _ = ctx.spawn_mesh_with_material(
                    Vec3::new(bridge_x + post_x, 2.72, rail_z),
                    Vec3::new(0.14, 0.96, 0.14),
                    box_mesh,
                    timber_mat,
                );
            }
        }

        // Register columnar basalt mesh + automatic distance LOD chain:
        let hex_col_mesh = ctx
            .assets
            .register_mesh(build_hex_basalt_column(1.0, 1.0, 0.94));
        let _ = ctx.build_auto_lod_chain(hex_col_mesh, &[(32.0, 0.55), (65.0, 0.30)]);
        let boulder_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(1.0, 14, 20));

        // Tiered organ-pipe basalt column palisades lining both canyon walls:
        for step_z in 0..22 {
            let wz = 18.0 - (step_z as f32) * 3.6;
            let meander_x = (wz * 0.055).sin() * 3.8;
            for side in [-1.0_f32, 1.0_f32] {
                for tier in 0..3 {
                    let hash = ((step_z * 31 + (tier + 1) * 17 + usize::from(side > 0.0) * 13)
                        as f32
                        * 1.618)
                        .fract();
                    let offset_x = 5.4 + (tier as f32) * 2.5 + hash * 1.1;
                    let wx = meander_x + side * offset_x;
                    let ground_y = ctx.sample_terrain_height(wx, wz).unwrap_or(2.0);
                    let col_h = 5.5 + (tier as f32) * 4.2 + hash * 3.6;
                    let col_r = 0.85 + (tier as f32) * 0.24 + hash * 0.22;
                    let mat = if (step_z + tier) % 3 == 0 {
                        warm_lichen_basalt_mat
                    } else {
                        basalt_cliff_mat
                    };
                    let _ = ctx.spawn_mesh_with_material(
                        Vec3::new(wx, ground_y + col_h * 0.38, wz),
                        Vec3::new(col_r, col_h, col_r),
                        hex_col_mesh,
                        mat,
                    );
                }
            }

            // Streambed boulders catching grazing shadows & water reflections:
            if step_z % 3 == 1 && (wz - 6.5).abs() > 2.5 {
                let bx = meander_x + ((step_z as f32 * 2.3).sin()) * 2.4;
                let _ = ctx.spawn_mesh_with_material(
                    Vec3::new(bx, 1.95, wz),
                    Vec3::new(1.25, 0.72, 1.05),
                    boulder_mesh,
                    basalt_cliff_mat,
                );
            }
        }

        // Dramatic natural basalt arch spanning the mid-canyon vista:
        let arch_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::torus(10.5, 1.55, 32, 14));
        let arch = ctx.spawn_mesh_with_material(
            Vec3::new(-1.2, 4.2, -24.0),
            Vec3::new(1.15, 1.0, 0.85),
            arch_mesh,
            basalt_cliff_mat,
        );
        if let Some(tr) = ctx.world.transforms.get_mut(arch) {
            tr.rotation = Quat::from_rotation_y(0.16)
                * Quat::from_axis_angle(Vec3::X, std::f32::consts::FRAC_PI_2);
        }

        // Wind-animated alpine grass scattered on canyon terraces (0 ECS entities):
        let mut foliage = RuntimeFoliageLayerDesc::meadow_grass(grass_mat, 1.35, 75.0);
        foliage.area_half_extents_xz = [36.0, 48.0];
        foliage.min_slope_ny = 0.68;
        foliage.max_altitude_m = 17.5;
        foliage.wind_strength = 0.30;
        let _ = ctx.add_foliage_layer(foliage);

        // Diegetic 3D WASAPI Alpine Canyon Soundscape (wind + 3D spatialized stream rapids):
        init_soundscape(
            ctx,
            SoundscapePreset::AlpineCanyon,
            &[
                Vec3::new(bridge_x, 2.1, 6.5),
                Vec3::new(0.0, 2.1, -10.0),
                Vec3::new(-1.2, 2.1, -24.0),
            ],
        );
        let mut explorer = FreeWalkExplorer::new(ctx, 2.0, 1.80, AudioClipId::FOOTSTEP_STONE);
        explorer.move_speed = 7.2;

        Self {
            explorer,
            frame_idx: 0,
            capture_frame: screenshot_path
                .as_ref()
                .map(|_| max_frames.unwrap_or(40).saturating_sub(1)),
            screenshot_path,
        }
    }

    fn update(&mut self, ctx: &mut EngineContext, dt: f32) {
        if ctx.is_key_down(KeyCode::Escape) {
            ctx.request_quit();
            return;
        }
        self.explorer.update(ctx, dt);
        if self.screenshot_path.is_none() {
            self.explorer.draw_hud(ctx, "BASALT CANYON & VSM");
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
            title: "Monorok Showcase — Meshlet Basalt Column Canyon & VSM".to_string(),
            width: 1600,
            height: 1000,
            borderless_fullscreen: false,
            dpi_scale_percent: 100,
            hdr_scrgb: false,
        },
        fixed_dt_nanos: FixedClock::HZ_60_NANOS,
    };
    engine
        .run_windowed::<BasaltCanyonScene>(!headless, max_frames)
        .expect("Basalt Canyon showcase executed cleanly");
}
