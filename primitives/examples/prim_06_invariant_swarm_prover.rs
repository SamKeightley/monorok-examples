#![forbid(unsafe_code)]
//! Primitive #06 (`DET-010`) — Coverage-Guided Symbiotic Scene Prover (`InvariantSwarmProver`).

use monorok::physics::sync_physics_world_step;
use monorok::prelude::*;
use monorok::{InvariantSwarmProver, SceneInvariant, SceneProverConfig};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct InvariantProverDemo;

impl PrimitiveDemo for InvariantProverDemo {
    const NUMBER: u32 = 6;
    const SLUG: &'static str = "prim_06_invariant_swarm_prover";
    const TITLE: &'static str = "Coverage-Guided Symbiotic Scene Prover";
    const RUST_SYMBOL: &'static str = "monorok::InvariantSwarmProver";
    const SPEC_IDS: &'static str = "DET-010";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 16.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.4, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        // Sealed 4-wall arena + floor collider:
        let _ = ctx.physics_mut().add_shaped_body(
            RigidBodyDesc {
                position: Vec3::new(0.0, -0.5, 0.0),
                velocity: Vec3::ZERO,
                half_extents: Vec3::new(8.0, 0.5, 8.0),
                inv_mass: 0.0,
                restitution: 0.2,
                friction: 0.6,
            },
            ColliderShape::Box {
                half_extents: Vec3::new(8.0, 0.5, 8.0),
            },
        );
        for (pos, ext) in [
            (Vec3::new(-5.5, 1.5, 0.0), Vec3::new(0.4, 1.5, 5.5)),
            (Vec3::new(5.5, 1.5, 0.0), Vec3::new(0.4, 1.5, 5.5)),
            (Vec3::new(0.0, 1.5, -5.5), Vec3::new(5.5, 1.5, 0.4)),
            (Vec3::new(0.0, 1.5, 5.5), Vec3::new(5.5, 1.5, 0.4)),
        ] {
            let _ = ctx.spawn_pbr_prop(pos, ext * 2.0, box_mesh, Color::DARKGRAY, 0.2, 0.65);
            let _ = ctx.physics_mut().add_shaped_body(
                RigidBodyDesc {
                    position: pos,
                    velocity: Vec3::ZERO,
                    half_extents: ext,
                    inv_mass: 0.0,
                    restitution: 0.2,
                    friction: 0.5,
                },
                ColliderShape::Box { half_extents: ext },
            );
        }

        let (agent_ent, agent_body) = ctx.spawn_pbr_rigid_body(
            RigidBodyDesc {
                position: Vec3::new(0.0, 0.6, 0.0),
                velocity: Vec3::ZERO,
                half_extents: Vec3::splat(0.4),
                inv_mass: 1.0,
                restitution: 0.2,
                friction: 0.4,
            },
            ColliderShape::Sphere { radius: 0.4 },
            Vec3::ONE,
            sphere,
            Color::GOLD,
            0.85,
            0.2,
        );

        let cfg = SceneProverConfig {
            waves: 8,
            branches_per_wave: 16,
            ticks_per_macro: 18,
            max_corpus_snapshots: 32,
            coverage_cell_size_m: 1.2,
            seed: 0x5CE4_2026,
        };
        let invariants = [
            SceneInvariant::NoNaNOrInfiniteState,
            SceneInvariant::KeepWithinBounds {
                min: Vec3::new(-8.0, -2.0, -8.0),
                max: Vec3::new(8.0, 12.0, 8.0),
            },
        ];

        let init_phys = ctx.physics().unwrap().fork_lightweight();
        let proof = InvariantSwarmProver::prove_scene(
            &ctx.world,
            &init_phys,
            Some(agent_ent),
            Some(agent_body),
            &invariants,
            &cfg,
            |_tick, input, w, p| {
                let ax = input.axis_f32(ActionId(1));
                let az = input.axis_f32(ActionId(2));
                if let Some(b) = p.body_mut(agent_body) {
                    b.velocity.x = (b.velocity.x + ax * 0.45).clamp(-6.0, 6.0);
                    b.velocity.z = (b.velocity.z + az * 0.45).clamp(-6.0, 6.0);
                }
                sync_physics_world_step(p, w, 1.0 / 60.0);
            },
        );

        assert!(proof.passed_all_invariants);
        assert!(proof.unique_coverage_cells >= 2);

        let metrics = vec![
            TelemetryMetric::text(
                "Swarm Invariant Verdict",
                "PASSED (0 out-of-bounds / 0 NaNs)",
            ),
            TelemetryMetric::text(
                "Total Simulated Horizon",
                format!(
                    "{} ticks ({:.0} ticks/s)",
                    proof.total_ticks_simulated, proof.throughput_ticks_per_sec
                ),
            ),
            TelemetryMetric::text(
                "Novelty Bitmap Cells Hit",
                format!(
                    "{} state cells · {} frontier seeds",
                    proof.unique_coverage_cells, proof.frontier_corpus_size
                ),
            ),
            TelemetryMetric::gauge("Proof Integrity", "100% verified", 1.0),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<InvariantProverDemo>();
}
