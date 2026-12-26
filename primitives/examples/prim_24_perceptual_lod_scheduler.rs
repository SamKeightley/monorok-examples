#![forbid(unsafe_code)]
//! Primitive #24 (`ENT-012`) — Perceptually Coupled Simulation LOD Scheduler (`PerceptualLodScheduler`).

use monorok::prelude::*;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct PerceptualLodDemo;

impl PrimitiveDemo for PerceptualLodDemo {
    const NUMBER: u32 = 24;
    const SLUG: &'static str = "prim_24_perceptual_lod_scheduler";
    const TITLE: &'static str = "Perceptually Coupled Simulation LOD Scheduler";
    const RUST_SYMBOL: &'static str = "monorok_ecs::PerceptualLodScheduler";
    const SPEC_IDS: &'static str = "ENT-012";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.38, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let scheduler = PerceptualLodScheduler::new(PerceptualLodConfig::default());

        // 1. Unseen enemy occluded behind a closed door at 22 m, BUT audible through doorway portal (-24 dB = 0.063):
        let unseen_audible = scheduler.classify_entity(
            22.0,
            &PerceptualAttentionSignal {
                optically_visible: false,
                casts_visible_shadow: false,
                projected_screen_px: 0.0,
                acoustic_gain_linear: 0.063, // > loud_audible_threshold_linear -> Full 60 Hz!
                causal_critical_pin: false,
            },
        );
        // 2. Visible mid-ground crowd NPC (8 px screen diameter at 55 m):
        let mid_crowd = scheduler.classify_entity(
            55.0,
            &PerceptualAttentionSignal {
                optically_visible: true,
                casts_visible_shadow: true,
                projected_screen_px: 8.0,
                acoustic_gain_linear: 0.0,
                causal_critical_pin: false,
            },
        );
        // 3. Occluded, silent NPC 180 m away:
        let distant_dormant = scheduler.classify_entity(
            180.0,
            &PerceptualAttentionSignal {
                optically_visible: false,
                casts_visible_shadow: false,
                projected_screen_px: 0.0,
                acoustic_gain_linear: 0.0,
                causal_critical_pin: false,
            },
        );

        assert_eq!(unseen_audible, PerceptualSimTier::FullRate60Hz);
        assert_eq!(distant_dormant, PerceptualSimTier::Dormant1Hz);
        assert!(mid_crowd.tick_stride() >= 2);

        for (i, col) in [
            Color::GOLD,
            Color::SKYBLUE,
            Color::LIME,
            Color::ORANGE,
            Color::DARKGRAY,
        ]
        .into_iter()
        .enumerate()
        {
            let x = -3.2 + (i as f32) * 1.6;
            let _ = ctx.spawn_pbr_prop(Vec3::new(x, 0.65, 0.0), Vec3::ONE, sphere, col, 0.6, 0.3);
        }

        let metrics = vec![
            TelemetryMetric::text(
                "Occluded + Audible Behind Door",
                format!(
                    "{unseen_audible:?} (stride = {} tick)",
                    unseen_audible.tick_stride()
                ),
            ),
            TelemetryMetric::text(
                "55 m Visible Crowd (8 px)",
                format!("{mid_crowd:?} (stride = {} ticks)", mid_crowd.tick_stride()),
            ),
            TelemetryMetric::text(
                "180 m Occluded + Silent",
                format!(
                    "{distant_dormant:?} (stride = {} ticks = 98.3% saved)",
                    distant_dormant.tick_stride()
                ),
            ),
            TelemetryMetric::gauge(
                "Phase-Staggered Determinism",
                "Canonical Entity.index order",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<PerceptualLodDemo>();
}
