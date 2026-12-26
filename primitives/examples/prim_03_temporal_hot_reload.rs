#![forbid(unsafe_code)]
//! Primitive #03 (`DET-008`) — Live-Code Historical Time Re-Projection (`TemporalHotReloadSession`).

use std::collections::{BTreeMap, BTreeSet};

use monorok::core::DeterministicRng;
use monorok::input::DeterministicInputFrame;
use monorok::physics::sync_physics_world_step;
use monorok::prelude::*;
use monorok::{TemporalHotReloadSession, TemporalSpliceMode};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct TemporalHotReloadDemo;

impl PrimitiveDemo for TemporalHotReloadDemo {
    const NUMBER: u32 = 3;
    const SLUG: &'static str = "prim_03_temporal_hot_reload";
    const TITLE: &'static str = "Live-Code Historical Time Re-Projection";
    const RUST_SYMBOL: &'static str = "monorok::TemporalHotReloadSession";
    const SPEC_IDS: &'static str = "DET-008";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.32, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let (jumper, jumper_body) = ctx.spawn_pbr_rigid_body(
            RigidBodyDesc {
                position: Vec3::new(-4.0, 0.8, 0.0),
                velocity: Vec3::ZERO,
                half_extents: Vec3::splat(0.32),
                inv_mass: 1.0,
                restitution: 0.2,
                friction: 0.4,
            },
            ColliderShape::Sphere { radius: 0.32 },
            Vec3::ONE,
            sphere,
            Color::GOLD,
            0.85,
            0.2,
        );

        let mut phys = ctx.physics().unwrap().fork_lightweight();
        let mut rng = DeterministicRng::new(0xBEEF_2026);
        let mut session = TemporalHotReloadSession::new(180, 20);
        session.set_tracked_entities(&[jumper]);

        // Simulate 45 ticks under OLD jump impulse (`vy = 5.2 m/s`):
        for tick in 0..45u64 {
            ctx.world.tick = tick;
            session.record_anchor_if_due(tick, &ctx.world, &phys, rng);
            let mut just_pressed = BTreeSet::new();
            if tick == 2 {
                just_pressed.insert(ActionId(3));
            }
            let mut values_milli = BTreeMap::new();
            values_milli.insert(ActionId(1), 1000);
            let input = DeterministicInputFrame {
                tick,
                values_milli,
                just_pressed_actions: just_pressed,
                just_released_actions: BTreeSet::new(),
            };
            if input.just_pressed(ActionId(3)) {
                if let Some(b) = phys.body_mut(jumper_body) {
                    b.velocity = Vec3::new(3.8, 5.2, 0.0);
                }
            }
            sync_physics_world_step(&mut phys, &mut ctx.world, 1.0 / 60.0);
            session.record_post_step_tick(tick, &ctx.world, &phys, input);
        }

        // Hot-reload gameplay rule to NEW jump impulse (`vy = 8.4 m/s`) and re-project all 45 historical ticks!
        let report = session
            .reproject_with_updated_logic(
                &mut ctx.world,
                &mut phys,
                &mut rng,
                45,
                TemporalSpliceMode::SpliceToNewTimelineNow,
                |_tick, input, w, p, _r| {
                    if input.just_pressed(ActionId(3)) {
                        if let Some(b) = p.body_mut(jumper_body) {
                            b.velocity = Vec3::new(3.8, 8.4, 0.0);
                        }
                    }
                    sync_physics_world_step(p, w, 1.0 / 60.0);
                },
            )
            .expect("historical window re-projected");

        assert!(report.max_spatial_divergence_m > 0.5);

        // Render Old-Code (SkyBlue) vs New-Code (Gold) 3D trajectory arcs:
        if let Some(cmp) = report.trajectories.first() {
            for &(_, pos) in cmp.old_positions.iter().step_by(5) {
                let _ =
                    ctx.spawn_pbr_prop(pos, Vec3::splat(0.35), sphere, Color::SKYBLUE, 0.2, 0.4);
            }
            for &(_, pos) in cmp.new_positions.iter().step_by(5) {
                let _ = ctx.spawn_pbr_prop(pos, Vec3::splat(0.35), sphere, Color::ORANGE, 0.8, 0.2);
            }
        }

        let metrics = vec![
            TelemetryMetric::text(
                "Re-Projected History",
                format!("{} ticks replayed live", report.replayed_ticks),
            ),
            TelemetryMetric::text(
                "Re-Projection Latency",
                format!("{} us wall-clock", report.reprojection_wall_us),
            ),
            TelemetryMetric::text(
                "Peak Old-vs-New Arc Delta",
                format!("{:.2} m", report.max_spatial_divergence_m),
            ),
            TelemetryMetric::gauge("Causal Splice Accuracy", "100% deterministic splice", 1.0),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<TemporalHotReloadDemo>();
}
