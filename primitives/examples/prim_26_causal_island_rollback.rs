#![forbid(unsafe_code)]
//! Primitive #26 (`NET-005`) — "Butterfly-Clipped" Causal Subgraph Rollback Netcode (`CausalIslandRollbackSession`).

use std::collections::{BTreeMap, BTreeSet};

use monorok::input::DeterministicInputFrame;
use monorok::net::{CausalIslandRollbackSession, CausalRollbackConfig};
use monorok::prelude::*;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct CausalRollbackDemo;

fn make_input(tick: u64, ax_milli: i16) -> DeterministicInputFrame {
    let mut values_milli = BTreeMap::new();
    values_milli.insert(ActionId(1), ax_milli);
    DeterministicInputFrame {
        tick,
        values_milli,
        just_pressed_actions: BTreeSet::new(),
        just_released_actions: BTreeSet::new(),
    }
}

impl PrimitiveDemo for CausalRollbackDemo {
    const NUMBER: u32 = 26;
    const SLUG: &'static str = "prim_26_causal_island_rollback";
    const TITLE: &'static str = "\"Butterfly-Clipped\" Causal Subgraph Rollback Netcode";
    const RUST_SYMBOL: &'static str = "monorok_net::CausalIslandRollbackSession";
    const SPEC_IDS: &'static str = "NET-005";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.32, 16, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let mut session = CausalIslandRollbackSession::new(CausalRollbackConfig {
            player_count: 2,
            max_rollback_ticks: 12,
            input_delay_ticks: 0,
            dt: 1.0 / 60.0,
            max_signal_speed_mps: 12.0,
            base_interaction_radius_m: 4.5,
            boundary_shell_m: 2.0,
        });

        let (p0_e, p0_b) = ctx.spawn_pbr_rigid_body(
            RigidBodyDesc {
                position: Vec3::new(-3.0, 0.6, 0.0),
                velocity: Vec3::ZERO,
                half_extents: Vec3::splat(0.32),
                inv_mass: 1.0,
                restitution: 0.2,
                friction: 0.4,
            },
            ColliderShape::Sphere { radius: 0.32 },
            Vec3::ONE,
            sphere,
            Color::SKYBLUE,
            0.7,
            0.25,
        );
        let (p1_e, p1_b) = ctx.spawn_pbr_rigid_body(
            RigidBodyDesc {
                position: Vec3::new(2.5, 0.6, 0.0),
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
        session.bind_player_avatar(0, p0_e, p0_b);
        session.bind_player_avatar(1, p1_e, p1_b);

        // Spawn 98 distant open-world dynamic rigid bodies 120..300 m outside the Butterfly Cone:
        for i in 0..98usize {
            let b = ctx.physics_mut().add_body(RigidBodyDesc {
                position: Vec3::new(120.0 + (i as f32) * 2.0, 1.0, -80.0),
                velocity: Vec3::ZERO,
                half_extents: Vec3::splat(0.4),
                inv_mass: 1.0,
                restitution: 0.2,
                friction: 0.5,
            });
            let e = ctx.world.spawn();
            ctx.world.transforms.insert_tracked(
                e,
                Transform::from_xyz(120.0 + (i as f32) * 2.0, 1.0, -80.0),
                0,
            );
            session.register_dynamic_prop(e, b);
        }

        let mut phys = ctx.physics().unwrap().fork_lightweight();
        let apply_inputs = |_t: u64,
                            inputs: &[DeterministicInputFrame],
                            mask: u32,
                            _w: &mut World,
                            p: &mut PhysicsWorld| {
            for (pid, bh) in [(0u8, p0_b), (1u8, p1_b)] {
                if (mask & (1 << pid)) != 0 {
                    if let Some(inp) = inputs.get(pid as usize) {
                        if let Some(b) = p.body_mut(bh) {
                            b.velocity.x = inp.axis_f32(ActionId(1)) * 5.0;
                        }
                    }
                }
            }
        };

        for t in 0..5u64 {
            let _ = session.submit_local_input(0, make_input(t, 0), 4);
            let _ = session.advance_frame(&mut ctx.world, &mut phys, apply_inputs);
        }
        // Late packet arrives for remote Player 1 at tick 2 -> triggers 3-frame Butterfly-Clipped rollback!
        session.receive_remote_inputs(
            1,
            &[
                make_input(2, -1000),
                make_input(3, -1000),
                make_input(4, -1000),
            ],
        );
        let _ = session.submit_local_input(0, make_input(5, 0), 4);
        let outcome = session.advance_frame(&mut ctx.world, &mut phys, apply_inputs);

        assert_eq!(outcome.rolled_back_from, Some(2));
        assert!(outcome.resimulated_body_fraction <= 0.05);

        let untouched_pct = (1.0 - outcome.resimulated_body_fraction) * 100.0;
        let metrics = vec![
            TelemetryMetric::text(
                "Open-World Dynamic Bodies",
                format!("{} total 6-DOF bodies", outcome.total_dynamic_bodies),
            ),
            TelemetryMetric::text(
                "Butterfly Subgraph Re-Simulated",
                format!(
                    "{} / {} bodies ({:.1}%)",
                    outcome.active_subgraph_bodies,
                    outcome.total_dynamic_bodies,
                    outcome.resimulated_body_fraction * 100.0
                ),
            ),
            TelemetryMetric::text("Rollback Window", "Tick 5 -> Tick 2 (3 ticks reconciled)"),
            TelemetryMetric::gauge(
                "Untouched World Skipped",
                format!("{untouched_pct:.1}% skipped cleanly"),
                1.0 - outcome.resimulated_body_fraction,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<CausalRollbackDemo>();
}
