#![forbid(unsafe_code)]
//! Primitive #21 (`AI-009 · REN-H15`) — Retinal Contrast, Motion-Energy & Specular Scope-Glint Cortex (`PerceptualSalienceCortex`).

use monorok::prelude::*;
use monorok::{ObserverRetinaState, PerceptualSalienceCortex, VisualTargetSample};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct SalienceCortexDemo;

impl PrimitiveDemo for SalienceCortexDemo {
    const NUMBER: u32 = 21;
    const SLUG: &'static str = "prim_21_perceptual_salience_cortex";
    const TITLE: &'static str = "Retinal Contrast, Motion-Energy & Specular Scope-Glint Cortex";
    const RUST_SYMBOL: &'static str = "monorok_ai::PerceptualSalienceCortex";
    const SPEC_IDS: &'static str = "AI-009 · REN-H15";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.45, 20, 32));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::RAYWHITE, 0.0, 0.85);

        let cortex = PerceptualSalienceCortex::new();
        let observer = ObserverRetinaState {
            eye_pos: Vec3::new(0.0, 1.7, 0.0),
            gaze_forward: Vec3::NEG_Z,
            adaptation_luminance_nits: 1_200.0,
            sun_direction_to_sky: Vec3::new(0.0, 1.0, -1.0).normalize_or_zero(),
            sun_illuminance_lux: 95_000.0,
        };

        // 1. White snow-camo target stationary against FreshSnow vs dark steel suit against FreshSnow:
        let snow_camo = cortex.evaluate_target(
            &observer,
            &VisualTargetSample {
                world_pos: Vec3::new(0.0, 1.5, -28.0),
                velocity_mps: Vec3::ZERO,
                apparent_radius_m: 0.42,
                surface_normal: Vec3::Z,
                target_substance: PhysicalSubstance::FRESH_SNOW,
                background_substance: PhysicalSubstance::FRESH_SNOW,
                local_ambient_lux: 15_000.0,
                direct_sun_visibility: 0.0,
            },
        );
        let dark_suit = cortex.evaluate_target(
            &observer,
            &VisualTargetSample {
                world_pos: Vec3::new(0.0, 1.5, -28.0),
                velocity_mps: Vec3::ZERO,
                apparent_radius_m: 0.42,
                surface_normal: Vec3::Z,
                target_substance: PhysicalSubstance::SEASONED_OAK,
                background_substance: PhysicalSubstance::FRESH_SNOW,
                local_ambient_lux: 15_000.0,
                direct_sun_visibility: 0.0,
            },
        );
        assert!(dark_suit.weber_contrast > snow_camo.weber_contrast + 0.35);

        // 2. 70 mm TemperedGlass sniper lens 250 m away bisecting sun-to-eye half-vector -> > 15,000 nit solar glint!
        let sniper_pos = Vec3::new(0.0, 1.7, -250.0);
        let view_dir = (observer.eye_pos - sniper_pos).normalize_or_zero();
        let half_vec = (view_dir + observer.sun_direction_to_sky).normalize_or_zero();
        let scope_glint = cortex.evaluate_target(
            &observer,
            &VisualTargetSample {
                world_pos: sniper_pos,
                velocity_mps: Vec3::ZERO,
                apparent_radius_m: 0.035,
                surface_normal: half_vec,
                target_substance: PhysicalSubstance::TEMPERED_GLASS,
                background_substance: PhysicalSubstance::REINFORCED_CONCRETE,
                local_ambient_lux: 400.0,
                direct_sun_visibility: 1.0,
            },
        );
        assert!(scope_glint.specular_glint_nits > 15_000.0);
        assert!(scope_glint.instant_saccade_trigger);

        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.0, 0.65, 0.0),
            Vec3::ONE,
            sphere,
            Color::RAYWHITE,
            0.0,
            0.85,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.65, 0.0),
            Vec3::ONE,
            sphere,
            Color::BROWN,
            0.0,
            0.7,
        );
        let glass_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::from_physical_substance(
                &PhysicalSubstance::TEMPERED_GLASS,
            ));
        let _ =
            ctx.spawn_mesh_with_material(Vec3::new(2.0, 0.65, 0.0), Vec3::ONE, sphere, glass_mat);

        let metrics = vec![
            TelemetryMetric::text(
                "Snow Camo vs Dark Suit Contrast",
                format!(
                    "Weber {:.3} (invisible) vs {:.2} (spotted)",
                    snow_camo.weber_contrast, dark_suit.weber_contrast
                ),
            ),
            TelemetryMetric::text(
                "250 m GGX Sniper Scope Glint",
                format!(
                    "{:.0} nits -> Instant Saccade!",
                    scope_glint.specular_glint_nits
                ),
            ),
            TelemetryMetric::text(
                "Retinal Foveal Half-Acuity",
                "2.5 deg parvo + 102 deg magno motion",
            ),
            TelemetryMetric::gauge("Zero Scripted Stealth Tags", "100% BSDF psychophysics", 1.0),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<SalienceCortexDemo>();
}
