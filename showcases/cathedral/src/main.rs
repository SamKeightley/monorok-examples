#![forbid(unsafe_code)]
//! Cathedral Hardware RTGI & Wet Speculars — Official Monorok Showcase Scene.
//!
//! Features full 360° Walk / Free-Fly camera exploration down the nave & sanctuary, live
//! environmental & sun controls, `512×512` 7-mip normal-mapped PBR materials (`gHiResPbrArray`),
//! stained-glass volumetric sunbeams, wet slate reflections, and 3D WASAPI cathedral acoustics.

use monorok_explorer as explorer;

use explorer::{
    build_coursed_slate_pbr, build_industrial_metal_pbr, init_soundscape, FreeWalkExplorer,
    SoundscapePreset,
};
use monorok::platform::WindowConfig;
use monorok::prelude::*;
use monorok::AudioClipId;

struct CathedralRtgiScene {
    censer_orb: Entity,
    explorer: FreeWalkExplorer,
    frame_idx: u64,
    capture_frame: Option<u64>,
    screenshot_path: Option<String>,
    time_s: f32,
}

/// Builds an upper-semicircle stone vault rib arch (`u` in `0..=PI`, `y >= 0`) with no lower ring.
fn build_vault_rib_arch(span_radius: f32, tube_radius: f32) -> RuntimeMeshAsset {
    let segs = 28u32;
    let sides = 14u32;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for i in 0..=segs {
        let u = (i as f32) / (segs as f32);
        let theta = u * std::f32::consts::PI;
        let (sin_t, cos_t) = theta.sin_cos();
        let center = Vec3::new(span_radius * cos_t, span_radius * sin_t * 0.92, 0.0);
        let radial = Vec3::new(cos_t, sin_t, 0.0).normalize_or_zero();
        for j in 0..=sides {
            let v = (j as f32) / (sides as f32);
            let (sin_v, cos_v) = (v * std::f32::consts::TAU).sin_cos();
            let n = (radial * cos_v + Vec3::Z * sin_v).normalize_or_zero();
            let p = center + n * tube_radius;
            positions.push([p.x, p.y, p.z]);
            normals.push([n.x, n.y, n.z]);
            uvs.push([u * 3.0, v]);
        }
    }
    let stride = sides + 1;
    for i in 0..segs {
        for j in 0..sides {
            let i0 = i * stride + j;
            let i1 = i0 + 1;
            let i2 = (i + 1) * stride + j;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
        }
    }
    RuntimeMeshAsset {
        positions,
        normals,
        uvs,
        indices,
        deformable: false,
    }
}

impl Game for CathedralRtgiScene {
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

        ctx.environment.camera_eye = Vec3::new(0.0, 2.4, 11.5);
        ctx.environment.camera_target = Vec3::new(0.0, 3.5, -12.0);
        ctx.environment.fov_y_degrees = 52.0;
        // Diagonal afternoon sun streaming through East clerestory windows into the nave:
        ctx.environment.sun_direction = Vec3::new(-0.66, -0.46, -0.59).normalize_or_zero();
        ctx.environment.sun_color = Vec3::new(1.0, 0.90, 0.74);
        ctx.environment.sun_illuminance_lux = 98_000.0;
        ctx.environment.sky_intensity = 0.75;
        ctx.environment.volumetric_fog_density = 0.0034;
        ctx.environment.god_ray_intensity = 1.05;
        ctx.environment.bloom_intensity = 0.20;
        ctx.environment.exposure_ev100 = 0.22;

        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let col_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.52, 1.0, 28));
        let arch_rib_mesh = ctx.assets.register_mesh(build_vault_rib_arch(3.9, 0.24));
        let sphere_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.45, 24, 36));

        // 512×512 7-mip PBR Texture Sets (Albedo + Tangent-Space Normal + Metallic/Roughness):
        let wet_pavers_pbr =
            build_coursed_slate_pbr(ctx, [92, 98, 112], [42, 46, 54], 12, 10, true, 0xCA7E_D2A1);
        let ashlar_stone_pbr = build_coursed_slate_pbr(
            ctx,
            [242, 236, 224],
            [154, 146, 134],
            8,
            5,
            false,
            0xCA7E_D2A2,
        );
        let bronze_pbr = build_industrial_metal_pbr(ctx, [238, 224, 198], false, 0xCA7E_D2A3);

        let wet_floor_mat = ctx.assets.register_material(wet_pavers_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.68, 0.70, 0.76, 1.0],
                metallic: 0.04,
                roughness: 0.075,
                clearcoat: 0.92,
                clearcoat_roughness: 0.032,
                ..RuntimeMaterialDesc::default()
            },
            9.0,
        ));
        let stone_mat = ctx.assets.register_material(ashlar_stone_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.88, 0.82, 0.74, 1.0],
                metallic: 0.02,
                roughness: 0.66,
                ..RuntimeMaterialDesc::default()
            },
            3.5,
        ));
        let bronze_mat = ctx.assets.register_material(bronze_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.84, 0.60, 0.30, 1.0],
                metallic: 0.92,
                roughness: 0.20,
                ..RuntimeMaterialDesc::default()
            },
            3.0,
        ));
        let stained_amber = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [1.0, 0.68, 0.22],
                1.54,
                0.03,
                0.22,
            ));
        let stained_cobalt = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [0.28, 0.58, 1.0],
                1.54,
                0.03,
                0.22,
            ));
        let wax_candle_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::subsurface_wax(
                [0.96, 0.86, 0.68],
                [1.8, 0.95, 0.32],
                0.85,
            ));

        // Wet polished slate nave floor (top surface at y = 0.0):
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, -0.25, -4.0),
            Vec3::new(22.0, 0.5, 36.0),
            box_mesh,
            wet_floor_mat,
        );

        // Vaulted ceiling slab & West solid wall (East wall has open clerestory windows for sunbeams!):
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 10.6, -4.0),
            Vec3::new(16.0, 0.7, 34.0),
            box_mesh,
            stone_mat,
        );
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(-7.6, 5.2, -4.0),
            Vec3::new(0.8, 10.8, 34.0),
            box_mesh,
            stone_mat,
        );
        // Apse back wall behind sanctuary altar:
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 5.2, -19.5),
            Vec3::new(16.0, 10.8, 1.0),
            box_mesh,
            stone_mat,
        );

        // 6 bays of twin colonnade pillars, East window piers, stained glass panes, and overhead stone ribs:
        for bay in 0..6 {
            let z = 7.0 - (bay as f32) * 4.4;
            for sx in [-3.9_f32, 3.9_f32] {
                let _ = ctx.spawn_mesh_with_material(
                    Vec3::new(sx, 4.4, z),
                    Vec3::new(1.0, 8.8, 1.0),
                    col_mesh,
                    stone_mat,
                );
                let _ = ctx.spawn_mesh_with_material(
                    Vec3::new(sx, 0.25, z),
                    Vec3::new(1.35, 0.5, 1.35),
                    box_mesh,
                    stone_mat,
                );
                let _ = ctx.spawn_mesh_with_material(
                    Vec3::new(sx, 8.85, z),
                    Vec3::new(1.35, 0.45, 1.35),
                    box_mesh,
                    stone_mat,
                );
            }

            // Overhead transverse stone vault rib arch curving upward from pillar capitals (y = 6.8..10.4):
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(0.0, 6.8, z),
                Vec3::new(1.0, 1.0, 1.0),
                arch_rib_mesh,
                stone_mat,
            );

            // East wall masonry pier + tall stained-glass lancet window between piers:
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(7.6, 5.2, z),
                Vec3::new(0.9, 10.8, 1.35),
                box_mesh,
                stone_mat,
            );
            if bay < 5 {
                let glass_mat = if bay % 2 == 0 {
                    stained_amber
                } else {
                    stained_cobalt
                };
                let _ = ctx.spawn_mesh_with_material(
                    Vec3::new(7.5, 5.5, z - 2.2),
                    Vec3::new(0.08, 6.8, 2.5),
                    box_mesh,
                    glass_mat,
                );
            }
        }

        // Sanctuary altar, bronze reliquary, and warm candle braziers:
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 0.65, -14.5),
            Vec3::new(3.8, 1.1, 1.8),
            box_mesh,
            stone_mat,
        );
        let censer_orb = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 2.35, -14.5),
            Vec3::splat(1.2),
            sphere_mesh,
            bronze_mat,
        );
        for sx in [-2.4_f32, 2.4_f32] {
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(sx, 1.25, -13.2),
                Vec3::new(0.35, 0.9, 0.35),
                box_mesh,
                wax_candle_mat,
            );
            let _ = ctx.spawn_point_light(
                Vec3::new(sx, 2.0, -13.2),
                PointLight {
                    color: Vec3::new(1.0, 0.68, 0.30),
                    intensity_lumens: 14.0,
                    range_m: 15.0,
                    source_radius_m: 0.10,
                    cast_shadows: true,
                },
            );
        }

        // Diegetic 3D WASAPI Cathedral Soundscape (Pipe-organ harmonic bed + sanctuary choir + long reverb):
        init_soundscape(
            ctx,
            SoundscapePreset::SacredCathedral,
            &[
                Vec3::new(0.0, 2.35, -14.5),
                Vec3::new(-2.4, 2.0, -13.2),
                Vec3::new(2.4, 2.0, -13.2),
            ],
        );
        let explorer = FreeWalkExplorer::new(ctx, 0.0, 1.75, AudioClipId::FOOTSTEP_STONE);

        Self {
            censer_orb,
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
        if let Some(tr) = ctx.world.transforms.get_mut(self.censer_orb) {
            tr.position.y = 2.35 + (self.time_s * 1.4).sin() * 0.08;
        }
        if self.screenshot_path.is_none() {
            self.explorer.draw_hud(ctx, "CATHEDRAL RTGI");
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
            title: "Monorok Showcase — Cathedral RTGI & Wet Speculars".to_string(),
            width: 1600,
            height: 1000,
            borderless_fullscreen: false,
            dpi_scale_percent: 100,
            hdr_scrgb: false,
        },
        fixed_dt_nanos: FixedClock::HZ_60_NANOS,
    };
    engine
        .run_windowed::<CathedralRtgiScene>(!headless, max_frames)
        .expect("Cathedral showcase executed cleanly");
}
