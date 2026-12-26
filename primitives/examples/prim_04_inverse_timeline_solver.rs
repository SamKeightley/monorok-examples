#![forbid(unsafe_code)]
//! Primitive #04 (`DET-009`) — Inverse Causal Physics & Fracture Choreography Solver (`InverseTimelineSolver`).

use monorok::physics::sync_physics_world_step;
use monorok::prelude::*;
use monorok::{InverseSolverConfig, InverseTimelineSolver};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct InverseSolverDemo;

impl PrimitiveDemo for InverseSolverDemo {
    const NUMBER: u32 = 4;
    const SLUG: &'static str = "prim_04_inverse_timeline_solver";
    const TITLE: &'static str = "Inverse Causal Physics & Fracture Choreography Solver";
    const RUST_SYMBOL: &'static str = "monorok::InverseTimelineSolver";
    const SPEC_IDS: &'static str = "DET-009";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.28, 18, 28));
        let torus = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::torus(0.65, 0.10, 28, 14));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor_mesh, Color::SLATE, 0.1, 0.5);

        // Static bounce floor + desired bullseye target at (3.2, 1.4, -0.5):
        let _ = ctx.physics_mut().add_shaped_body(
            RigidBodyDesc {
                position: Vec3::new(0.0, -0.5, 0.0),
                velocity: Vec3::ZERO,
                half_extents: Vec3::new(12.0, 0.5, 12.0),
                inv_mass: 0.0,
                restitution: 0.78,
                friction: 0.25,
            },
            ColliderShape::Box {
                half_extents: Vec3::new(12.0, 0.5, 12.0),
            },
        );
        let target_pos = Vec3::new(3.2, 1.35, -0.4);
        let _ = ctx.spawn_pbr_prop(target_pos, Vec3::ONE, torus, Color::GOLD, 0.9, 0.18);

        let (ball_ent, ball_body) = ctx.spawn_pbr_rigid_body(
            RigidBodyDesc {
                position: Vec3::new(-3.6, 1.6, 0.4),
                velocity: Vec3::ZERO,
                half_extents: Vec3::splat(0.28),
                inv_mass: 1.0,
                restitution: 0.78,
                friction: 0.25,
            },
            ColliderShape::Sphere { radius: 0.28 },
            Vec3::ONE,
            sphere,
            Color::ORANGE,
            0.7,
            0.22,
        );

        let mut cfg = InverseSolverConfig::new(vec![2.0, -4.0, -3.0], vec![11.0, 8.0, 3.0], 54);
        cfg.coarse_candidates = 28;
        cfg.max_refinement_waves = 12;
        cfg.loss_tolerance = 0.02;

        let root_phys = ctx.physics().unwrap().fork_lightweight();
        let solution = InverseTimelineSolver::solve_parameters(
            &ctx.world,
            &root_phys,
            &cfg,
            &[ball_ent],
            |params, tick_idx, w, p, _rng| {
                if tick_idx == 0 {
                    if let Some(b) = p.body_mut(ball_body) {
                        b.velocity = Vec3::new(params[0], params[1], params[2]);
                    }
                }
                sync_physics_world_step(p, w, 1.0 / 60.0);
            },
            |_params, _w, p| {
                let end_p = p.body(ball_body).unwrap().position;
                (end_p - target_pos).length_sq()
            },
        )
        .expect("inverse trajectory solved");

        let miss_dist_m = solution.terminal_loss.sqrt();
        assert!(miss_dist_m < 0.35);

        // Render solved bounce arc breadcrumbs:
        if let Some((_, pts)) = solution.trajectories.first() {
            for pt in pts {
                let _ = ctx.spawn_pbr_prop(
                    pt.position,
                    Vec3::splat(0.45),
                    sphere,
                    Color::SKYBLUE,
                    0.3,
                    0.35,
                );
            }
        }

        let v = &solution.optimal_params;
        let metrics = vec![
            TelemetryMetric::text(
                "Solved Launch Velocity",
                format!("({:.2}, {:.2}, {:.2}) m/s", v[0], v[1], v[2]),
            ),
            TelemetryMetric::text(
                "Timelines Evaluated",
                format!("{} parallel rollouts", solution.timelines_simulated),
            ),
            TelemetryMetric::text("Terminal Target Error", format!("{:.3} m", miss_dist_m)),
            TelemetryMetric::gauge(
                "Choreography Precision",
                format!("{:.1}%", ((1.0 - miss_dist_m).clamp(0.0, 1.0)) * 100.0),
                (1.0 - miss_dist_m).clamp(0.0, 1.0),
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<InverseSolverDemo>();
}
