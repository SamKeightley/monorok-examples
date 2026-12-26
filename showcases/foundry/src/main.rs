#![forbid(unsafe_code)]
//! Brutalist Foundry PBR, `EntropySHARC` Furnace & GPU Sparks — Official Monorok Showcase Scene.
//!
//! Features full 360° Walk / Free-Fly camera exploration across the oiled diamond-plate steel deck,
//! live environmental & sun controls, `512×512` 7-mip normal-mapped PBR materials (`gHiResPbrArray`),
//! SI `PhysicalSubstance::STRUCTURAL_STEEL` + `ChronoSurfaceHistory` temper-oxide Airy interference,
//! `EntropySHARC` `1,340 K` Planck blackbody crucible radiance, GPU sparks, and 3D WASAPI furnace audio.

use monorok_explorer as explorer;

use std::f32::consts::FRAC_PI_2;

use explorer::{
    build_coursed_slate_pbr, build_industrial_metal_pbr, init_soundscape, FreeWalkExplorer,
    SoundscapePreset,
};
use monorok::platform::WindowConfig;
use monorok::prelude::*;
use monorok::{AudioClipId, ChronoSurfaceHistory, GpuEntropySharcCell, SubstanceEntropyCoupling};

struct BrutalistFoundryScene {
    flywheel_a: Entity,
    flywheel_b: Entity,
    molten_core: Entity,
    sparks_emitter: u32,
    explorer: FreeWalkExplorer,
    frame_idx: u64,
    capture_frame: Option<u64>,
    screenshot_path: Option<String>,
    time_s: f32,
    forge_pulse_timer: f32,
}

impl Game for BrutalistFoundryScene {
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

        // Dramatic industrial foundry framing: oiled steel deck reflecting molten crucible & overhead skylight:
        ctx.environment.camera_eye = Vec3::new(0.0, 2.55, 9.2);
        ctx.environment.camera_target = Vec3::new(0.0, 2.05, -2.6);
        ctx.environment.fov_y_degrees = 50.0;
        ctx.environment.sun_direction = Vec3::new(-0.35, -0.86, -0.37).normalize_or_zero();
        ctx.environment.sun_color = Vec3::new(0.76, 0.86, 1.0);
        ctx.environment.sun_illuminance_lux = 34_000.0;
        ctx.environment.sky_intensity = 0.48;
        ctx.environment.sky_tint = Vec3::new(0.55, 0.68, 0.92);
        ctx.environment.volumetric_fog_density = 0.0028;
        ctx.environment.god_ray_intensity = 0.85;
        ctx.environment.bloom_intensity = 0.22;
        ctx.environment.exposure_ev100 = 0.18;

        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let cyl_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.42, 1.0, 32));
        let torus_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::torus(1.45, 0.22, 42, 20));
        let knot_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::trefoil_knot(0.88, 0.16, 96, 20));
        let sphere_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.46, 24, 36));

        // 512×512 7-mip PBR Texture Sets (Diamond-Plate Deck, Board-Formed Concrete, Brushed Forged Steel):
        let diamond_deck_pbr = build_industrial_metal_pbr(ctx, [216, 224, 236], true, 0xF09D_2701);
        let concrete_pbr = build_coursed_slate_pbr(
            ctx,
            [222, 225, 232],
            [138, 142, 150],
            7,
            4,
            false,
            0xF09D_2702,
        );
        let brushed_steel_pbr =
            build_industrial_metal_pbr(ctx, [238, 240, 244], false, 0xF09D_2703);

        let oiled_deck_mat = ctx.assets.register_material(diamond_deck_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.46, 0.50, 0.56, 1.0],
                metallic: 0.80,
                roughness: 0.14,
                clearcoat: 0.72,
                clearcoat_roughness: 0.045,
                ..RuntimeMaterialDesc::default()
            },
            9.0,
        ));
        let brutalist_concrete_mat = ctx.assets.register_material(concrete_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.36, 0.37, 0.40, 1.0],
                metallic: 0.04,
                roughness: 0.78,
                ..RuntimeMaterialDesc::default()
            },
            3.5,
        ));
        let cast_iron_mat = ctx.assets.register_material(brushed_steel_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.22, 0.24, 0.27, 1.0],
                metallic: 0.88,
                roughness: 0.34,
                ..RuntimeMaterialDesc::default()
            },
            3.0,
        ));
        let copper_busbar_mat = ctx.assets.register_material(brushed_steel_pbr.apply_to(
            RuntimeMaterialDesc {
                base_color: [0.95, 0.56, 0.34, 1.0],
                metallic: 0.96,
                roughness: 0.16,
                ..RuntimeMaterialDesc::default()
            },
            4.0,
        ));

        // Derive 4 authentic aged steel materials via SI PhysicalSubstance + ChronoSurfaceHistory
        // enriched with 512×512 machined lathe-grain normal & micro-roughness maps:
        let steel = PhysicalSubstance::STRUCTURAL_STEEL;
        let mut hist_polished = ChronoSurfaceHistory::new();
        hist_polished.record_sliding_contact(45_000.0, 0.02, 18.0, &steel);
        let mat_polished_steel = ctx.assets.register_material(brushed_steel_pbr.apply_to(
            RuntimeMaterialDesc::from_aged_substance(&steel, &hist_polished),
            2.5,
        ));

        let mut hist_straw = ChronoSurfaceHistory::new();
        hist_straw.record_sliding_contact(30_000.0, 0.02, 10.0, &steel);
        hist_straw.record_thermal_exposure(502.0, 20.0, 0.08);
        let mat_straw_steel = ctx.assets.register_material(brushed_steel_pbr.apply_to(
            RuntimeMaterialDesc::from_aged_substance(&steel, &hist_straw),
            2.5,
        ));

        let mut hist_violet = ChronoSurfaceHistory::new();
        hist_violet.record_sliding_contact(30_000.0, 0.02, 10.0, &steel);
        hist_violet.record_thermal_exposure(546.0, 20.0, 0.08);
        let mat_violet_steel = ctx.assets.register_material(brushed_steel_pbr.apply_to(
            RuntimeMaterialDesc::from_aged_substance(&steel, &hist_violet),
            2.5,
        ));

        let mut hist_blue = ChronoSurfaceHistory::new();
        hist_blue.record_sliding_contact(30_000.0, 0.02, 10.0, &steel);
        hist_blue.record_thermal_exposure(590.0, 20.0, 0.08);
        let mat_blue_steel = ctx.assets.register_material(brushed_steel_pbr.apply_to(
            RuntimeMaterialDesc::from_aged_substance(&steel, &hist_blue),
            2.5,
        ));

        // Evaluate EntropySHARC Draper-point Planck blackbody state at 1,340 K for the molten crucible core:
        let furnace_state = steel.evaluate_coupled_entropy_state(
            &GpuEntropySharcCell {
                temperature_k: 1_340.0,
                accumulated_stress_mpa: 40.0,
                moisture_fraction: 0.0,
                coord_tag: 1.0,
            },
            0.0,
        );
        let molten_steel_mat = ctx.assets.register_material(RuntimeMaterialDesc {
            base_color: [0.95, 0.36, 0.08, 1.0],
            emissive: [
                furnace_state.blackbody_radiance_rgb[0].clamp(1.2, 4.2),
                furnace_state.blackbody_radiance_rgb[1].clamp(0.45, 2.0),
                furnace_state.blackbody_radiance_rgb[2].clamp(0.08, 0.55),
            ],
            metallic: 0.85,
            roughness: 0.18,
            ..RuntimeMaterialDesc::default()
        });
        let spark_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::particle_additive(
                None,
                [1.0, 0.58, 0.18, 1.0],
                2.2,
                false,
            ));

        // Oiled diamond-plate steel foundry deck + rear brutalist concrete bulkhead & side gantry columns:
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, -0.25, -2.0),
            Vec3::new(26.0, 0.5, 28.0),
            box_mesh,
            oiled_deck_mat,
        );
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 5.2, -11.5),
            Vec3::new(26.0, 11.0, 1.2),
            box_mesh,
            brutalist_concrete_mat,
        );
        for z in [-8.0_f32, -3.0, 2.0] {
            for sx in [-6.8_f32, 6.8] {
                let _ = ctx.spawn_mesh_with_material(
                    Vec3::new(sx, 4.6, z),
                    Vec3::new(1.1, 9.2, 1.1),
                    box_mesh,
                    brutalist_concrete_mat,
                );
            }
            // Overhead gantry I-beam with open skylight gaps between beams:
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(0.0, 8.6, z),
                Vec3::new(14.8, 0.55, 0.75),
                box_mesh,
                cast_iron_mat,
            );
        }

        // Central EntropySHARC induction crucible & glowing 1,340 K molten work-piece:
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 0.55, -3.2),
            Vec3::new(3.8, 1.1, 3.8),
            box_mesh,
            cast_iron_mat,
        );
        for ring_y in [1.35_f32, 2.15, 2.95] {
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(0.0, ring_y, -3.2),
                Vec3::new(1.15, 0.65, 1.15),
                torus_mesh,
                copper_busbar_mat,
            );
        }
        let molten_core = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 2.25, -3.2),
            Vec3::splat(1.08),
            knot_mesh,
            molten_steel_mat,
        );

        // Twin interlocking forged-steel flywheels flanking the crucible:
        let flywheel_a = ctx.spawn_mesh_with_material(
            Vec3::new(-3.8, 2.5, -4.6),
            Vec3::splat(1.25),
            torus_mesh,
            mat_blue_steel,
        );
        let flywheel_b = ctx.spawn_mesh_with_material(
            Vec3::new(3.8, 2.5, -4.6),
            Vec3::splat(1.25),
            torus_mesh,
            mat_straw_steel,
        );
        for (e, tilt) in [(flywheel_a, 0.25_f32), (flywheel_b, -0.25_f32)] {
            if let Some(tr) = ctx.world.transforms.get_mut(e) {
                tr.rotation =
                    Quat::from_rotation_y(tilt) * Quat::from_axis_angle(Vec3::X, FRAC_PI_2);
            }
        }

        // Foreground metallurgical calibration rack: 4 ChronoSurfaceHistory steel billets + spheres:
        let billets = [
            (-2.55_f32, mat_polished_steel),
            (-0.85, mat_straw_steel),
            (0.85, mat_violet_steel),
            (2.55, mat_blue_steel),
        ];
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 0.28, 2.2),
            Vec3::new(6.8, 0.56, 1.5),
            box_mesh,
            cast_iron_mat,
        );
        for (bx, bmat) in billets {
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(bx, 1.02, 2.2),
                Vec3::new(0.85, 0.92, 0.85),
                cyl_mesh,
                bmat,
            );
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(bx, 1.78, 2.2),
                Vec3::splat(0.76),
                sphere_mesh,
                bmat,
            );
        }

        // Warm crucible furnace light + cool overhead industrial spot key:
        let _ = ctx.spawn_point_light(
            Vec3::new(0.0, 2.55, -2.4),
            PointLight {
                color: Vec3::new(1.0, 0.50, 0.16),
                intensity_lumens: 24.0,
                range_m: 18.0,
                source_radius_m: 0.22,
                cast_shadows: true,
            },
        );
        let _ = ctx.spawn_spot_light(
            Vec3::new(2.8, 7.6, 5.2),
            Vec3::new(-0.32, -0.82, -0.48),
            SpotLight {
                color: Vec3::new(0.82, 0.90, 1.0),
                intensity_lumens: 32.0,
                range_m: 22.0,
                inner_cone_rad: 0.35,
                outer_cone_rad: 0.68,
                source_radius_m: 0.12,
                cast_shadows: true,
            },
        );

        // Floor-bouncing pyrophoric GPU sparks erupting from the crucible:
        let sparks_emitter = ctx.spawn_vfx_emitter(RuntimeVfxEmitterDesc::sparks(
            Vec3::new(0.0, 2.8, -3.0),
            spark_mat,
        ));
        let _ = ctx.emit_vfx_burst(sparks_emitter, 140);

        // Diegetic 3D WASAPI Foundry Soundscape (60 Hz transformer hum + 3D furnace roar + metallic footsteps):
        init_soundscape(
            ctx,
            SoundscapePreset::IndustrialFoundry,
            &[
                Vec3::new(0.0, 2.25, -3.2),
                Vec3::new(-3.8, 2.5, -4.6),
                Vec3::new(3.8, 2.5, -4.6),
            ],
        );
        let explorer = FreeWalkExplorer::new(ctx, 0.0, 1.75, AudioClipId::FOOTSTEP_METAL);

        Self {
            flywheel_a,
            flywheel_b,
            molten_core,
            sparks_emitter,
            explorer,
            frame_idx: 0,
            capture_frame: screenshot_path
                .as_ref()
                .map(|_| max_frames.unwrap_or(40).saturating_sub(1)),
            screenshot_path,
            time_s: 0.0,
            forge_pulse_timer: 0.0,
        }
    }

    fn update(&mut self, ctx: &mut EngineContext, dt: f32) {
        if ctx.is_key_down(KeyCode::Escape) {
            ctx.request_quit();
            return;
        }
        self.time_s += dt;
        self.forge_pulse_timer += dt;
        self.explorer.update(ctx, dt);

        // Periodic induction-forge spark shower + 3D metallic modal ring from the crucible:
        if self.forge_pulse_timer >= 2.8 {
            self.forge_pulse_timer = 0.0;
            let _ = ctx.emit_vfx_burst(self.sparks_emitter, 64);
            ctx.play_sfx_3d_pitched(
                AudioClipId::MODAL_METAL,
                Vec3::new(0.0, 2.25, -3.2),
                Vec3::ZERO,
                -8.5,
                0.82,
            );
        }

        if let Some(tr) = ctx.world.transforms.get_mut(self.molten_core) {
            tr.rotation = Quat::from_rotation_y(0.5 + self.time_s * 0.45);
        }
        for (e, dir) in [(self.flywheel_a, 1.0_f32), (self.flywheel_b, -1.0_f32)] {
            if let Some(tr) = ctx.world.transforms.get_mut(e) {
                tr.rotation = Quat::from_rotation_y(dir * 0.25)
                    * Quat::from_axis_angle(Vec3::X, FRAC_PI_2)
                    * Quat::from_rotation_y(self.time_s * dir * 0.6);
            }
        }
        if self.screenshot_path.is_none() {
            self.explorer.draw_hud(ctx, "BRUTALIST FOUNDRY");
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
            title: "Monorok Showcase — Brutalist Foundry PBR & EntropySHARC".to_string(),
            width: 1600,
            height: 1000,
            borderless_fullscreen: false,
            dpi_scale_percent: 100,
            hdr_scrgb: false,
        },
        fixed_dt_nanos: FixedClock::HZ_60_NANOS,
    };
    engine
        .run_windowed::<BrutalistFoundryScene>(!headless, max_frames)
        .expect("Foundry showcase executed cleanly");
}
