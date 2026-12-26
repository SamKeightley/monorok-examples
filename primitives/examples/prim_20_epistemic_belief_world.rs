#![forbid(unsafe_code)]
//! Primitive #20 (`ENT-013 · AI-006`) — Subjective Epistemic Belief Worlds (`EpistemicBeliefWorld`).

use monorok::prelude::*;
use monorok::{EpistemicBeliefWorld, EpistemicSurpriseKind};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct EpistemicBeliefDemo;

impl PrimitiveDemo for EpistemicBeliefDemo {
    const NUMBER: u32 = 20;
    const SLUG: &'static str = "prim_20_epistemic_belief_world";
    const TITLE: &'static str = "Subjective Epistemic Belief Worlds";
    const RUST_SYMBOL: &'static str = "monorok_ecs::EpistemicBeliefWorld";
    const SPEC_IDS: &'static str = "ENT-013 · AI-006";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let relic_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::trefoil_knot(0.55, 0.12, 64, 14));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.4, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let guard_pos = Vec3::new(0.0, 1.5, 3.5);
        let _ = ctx.spawn_pbr_prop(guard_pos, Vec3::ONE, sphere, Color::SKYBLUE, 0.6, 0.3);
        let relic = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.0, -1.5),
            Vec3::ONE,
            relic_mesh,
            Color::GOLD,
            0.92,
            0.16,
        );

        let mut belief = EpistemicBeliefWorld::new("VaultSentry");
        belief.seed_known_baseline(0, &ctx.world);

        // Player steals/relocates the relic 3.4 m East while the sentry looks away (+Z):
        if let Some(tr) = ctx.world.transforms.get_mut_tracked(relic, 10) {
            tr.position = Vec3::new(3.4, 1.0, -1.5);
        }
        let no_surprise = belief.observe_visual_cone(
            10,
            &ctx.world,
            guard_pos,
            Vec3::Z, // Looking away!
            0.70,
            15.0,
            |_a, _b| false,
        );
        assert!(no_surprise.is_empty());
        assert_eq!(
            belief
                .belief_for(relic)
                .unwrap()
                .believed_transform
                .position,
            Vec3::new(0.0, 1.0, -1.5)
        );

        // Render translucent stale memory ghost where the sentry still believes the relic sits:
        let ghost_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [1.0, 0.85, 0.35],
                1.45,
                0.08,
                0.35,
            ));
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 1.0, -1.5),
            Vec3::ONE,
            relic_mesh,
            ghost_mat,
        );

        // Sentry turns back toward -Z -> discovers missing pedestal + displaced relic -> KL surprise spike!
        let surprises = belief.observe_visual_cone(
            30,
            &ctx.world,
            guard_pos,
            Vec3::NEG_Z,
            0.45,
            15.0,
            |_a, _b| false,
        );
        assert!(!surprises.is_empty());
        let displaced = surprises
            .iter()
            .find(|s| matches!(s.kind, EpistemicSurpriseKind::DisplacedObject { .. }))
            .unwrap_or(&surprises[0]);
        assert!(displaced.kl_surprise_bits > 1.0);

        let metrics = vec![
            TelemetryMetric::text(
                "While Guard Looked Away",
                "0 omniscient cheats (remembered old pose)",
            ),
            TelemetryMetric::text("On Turning Back (-Z)", format!("{:?}", displaced.kind)),
            TelemetryMetric::text(
                "Gaussian KL-Divergence",
                format!(
                    "{:.1} bits of epistemic surprise",
                    displaced.kl_surprise_bits
                ),
            ),
            TelemetryMetric::gauge(
                "Belief Snapshot Footprint",
                format!("{} B (< 4 KiB budget)", belief.approx_memory_bytes()),
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<EpistemicBeliefDemo>();
}
