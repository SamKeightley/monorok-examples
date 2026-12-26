#![forbid(unsafe_code)]
//! Primitive #25 (`AI-007 · TOOL-007`) — Adversarial Co-Evolutionary Stealth & Encounter Architect (`AdversarialSceneCompiler`).

use monorok::prelude::*;
use monorok::{AdversarialSceneCompiler, EncounterDesignContract};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct AdversarialArchitectDemo;

impl PrimitiveDemo for AdversarialArchitectDemo {
    const NUMBER: u32 = 25;
    const SLUG: &'static str = "prim_25_adversarial_scene_compiler";
    const TITLE: &'static str = "Adversarial Co-Evolutionary Stealth & Encounter Architect";
    const RUST_SYMBOL: &'static str = "monorok::AdversarialSceneCompiler";
    const SPEC_IDS: &'static str = "AI-007 · TOOL-007";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(24.0, 24.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.55);

        let contract = EncounterDesignContract::default();
        let compiled = AdversarialSceneCompiler::compile_encounter(&contract, 18, 12, 0xAD7E_2026);

        assert!(compiled.contract_satisfied);
        assert!(compiled.stealth_route_exposure <= contract.max_stealth_exposure + 1.0e-4);
        assert!(compiled.direct_rush_sightlines >= contract.min_direct_rush_sightlines);
        assert!(!compiled.mrks_source.is_empty());

        // Instantiate the synthesized cover & sentry nodes from `compiled.scene` into our 3D viewport:
        for node in compiled.scene.nodes().iter().skip(1) {
            let color = if node.name.starts_with("Sentry") {
                Color::ORANGE
            } else {
                Color::GOLD
            };
            let _ = ctx.spawn_pbr_prop(
                node.world_transform.position * 0.45 + Vec3::new(0.0, 0.6, 0.0),
                node.world_transform.scale.max(Vec3::splat(0.6)) * 0.45,
                box_mesh,
                color,
                0.5,
                0.35,
            );
        }

        let metrics = vec![
            TelemetryMetric::text(
                "Co-Evolutionary Search",
                format!(
                    "{} layouts across {} gens -> SATISFIED",
                    compiled.layouts_evaluated, compiled.generations_run
                ),
            ),
            TelemetryMetric::text(
                "Flanking Stealth Exposure",
                format!(
                    "{:.3} sentry exposure (unspotted route!)",
                    compiled.stealth_route_exposure
                ),
            ),
            TelemetryMetric::text(
                "Center-Rush Punishment",
                format!(
                    "{} overlapping sentry cones",
                    compiled.direct_rush_sightlines
                ),
            ),
            TelemetryMetric::gauge(
                "Generated .mrks Scene",
                format!("{} bytes serialized", compiled.mrks_source.len()),
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<AdversarialArchitectDemo>();
}
