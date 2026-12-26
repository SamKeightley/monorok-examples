#![forbid(unsafe_code)]
//! Primitive #05 (`DET-007`) — Counterfactual `.mrkflight` Delta-Debugger (`CounterfactualMinimizer`).

use std::collections::{BTreeMap, BTreeSet};

use monorok::input::DeterministicInputFrame;
use monorok::prelude::*;
use monorok::replay::{
    CounterfactualMinimizer, FlightScrubber, HolographicFlightRecorder, KinematicFlightInvariant,
};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct CounterfactualMinimizerDemo;

impl PrimitiveDemo for CounterfactualMinimizerDemo {
    const NUMBER: u32 = 5;
    const SLUG: &'static str = "prim_05_counterfactual_minimizer";
    const TITLE: &'static str = "Counterfactual .mrkflight Delta-Debugger";
    const RUST_SYMBOL: &'static str = "monorok_replay::CounterfactualMinimizer";
    const SPEC_IDS: &'static str = "DET-007";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 14.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.35, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        // Spawn 7 innocent bystander entities + 1 culprit entity whose trajectory breaches OutOfBounds:
        let mut all_ents = Vec::new();
        for i in 0..8 {
            let x = -3.5 + (i as f32) * 1.0;
            let is_culprit = i == 5;
            let color = if is_culprit {
                Color::GOLD
            } else {
                Color::DARKGRAY
            };
            let e =
                ctx.spawn_pbr_prop(Vec3::new(x, 0.55, 0.0), Vec3::ONE, sphere, color, 0.5, 0.35);
            ctx.world.velocities.insert_tracked(
                e,
                Velocity::from_linear(if is_culprit {
                    Vec3::new(28.0, 0.0, 0.0)
                } else {
                    Vec3::new(0.4, 0.0, 0.0)
                }),
                0,
            );
            all_ents.push(e);
        }

        let mut rec = HolographicFlightRecorder::new(0xDD11_2026, 120, 30);
        for tick in 0..24u64 {
            ctx.world.tick = tick;
            let mut values_milli = BTreeMap::new();
            values_milli.insert(ActionId(1), if tick >= 6 { 500 } else { 100 });
            values_milli.insert(ActionId(2), ((tick % 5) as i16) * 100);
            let input = DeterministicInputFrame {
                tick,
                values_milli,
                just_pressed_actions: BTreeSet::new(),
                just_released_actions: BTreeSet::new(),
            };
            rec.record_tick(&ctx.world, &input, 0, 80);
        }

        let scrubber = FlightScrubber::open(&rec.export_mrkflight_bytes()).expect("valid flight");
        let inv = KinematicFlightInvariant::OutOfBounds {
            half_extents: Vec3::splat(6.5),
        };
        let report =
            CounterfactualMinimizer::minimize_flight(&scrubber, &ctx.job_pool, |anchor, inputs| {
                CounterfactualMinimizer::evaluate_kinematic_invariant(
                    anchor,
                    inputs,
                    1.0 / 60.0,
                    2.0,
                    inv,
                )
            })
            .expect("ddmin isolated 1-minimal witness");

        assert_eq!(report.minimal_entities.len(), 1);
        assert_eq!(report.minimal_entities[0], all_ents[5]);

        let reduction =
            1.0 - (report.minimal_entities.len() as f32 / report.original_entities as f32);
        let metrics = vec![
            TelemetryMetric::text(
                "Entity Pruning (ddmin)",
                format!(
                    "{} entities -> {} culprit",
                    report.original_entities,
                    report.minimal_entities.len()
                ),
            ),
            TelemetryMetric::text(
                "Input Atom Pruning",
                format!(
                    "{} -> {} minimal atoms",
                    report.original_input_atoms, report.minimal_input_atoms
                ),
            ),
            TelemetryMetric::text(
                "Minimized Witness Capsule",
                format!("{} B (.mrkflight)", report.minimized_mrkflight.len()),
            ),
            TelemetryMetric::gauge(
                "Bystander Noise Eliminated",
                format!("{:.1}%", reduction * 100.0),
                reduction,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<CounterfactualMinimizerDemo>();
}
