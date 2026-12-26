#![forbid(unsafe_code)]
//! Primitive #01 (`DET-005`) — Causal Time-Branching Multiverse Engine (`monorok::MultiverseEngine`).

use monorok::physics::sync_physics_world_step;
use monorok::prelude::*;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct MultiverseDemo {
    committed_entity: Entity,
}

impl PrimitiveDemo for MultiverseDemo {
    const NUMBER: u32 = 1;
    const SLUG: &'static str = "prim_01_multiverse_engine";
    const TITLE: &'static str = "Causal Time-Branching Multiverse Engine";
    const RUST_SYMBOL: &'static str = "monorok::MultiverseEngine";
    const SPEC_IDS: &'static str = "DET-005";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.45, 20, 32));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.45);

        let (proj_ent, proj_body) = ctx.spawn_pbr_rigid_body(
            RigidBodyDesc {
                position: Vec3::new(-3.0, 1.4, 0.0),
                velocity: Vec3::new(3.5, 4.2, 0.0),
                half_extents: Vec3::splat(0.45),
                inv_mass: 1.0,
                restitution: 0.65,
                friction: 0.35,
            },
            ColliderShape::Sphere { radius: 0.45 },
            Vec3::ONE,
            sphere,
            Color::GOLD,
            0.85,
            0.18,
        );

        // Fork 3 coexisting causal timelines ("hold-fire", "boost-up", "bank-right") and step in parallel:
        let mut mv = MultiverseEngine::new();
        let phys_clone = ctx
            .physics()
            .expect("physics initialized")
            .fork_lightweight();
        let b_hold = mv.fork_timeline("hold-trajectory", &ctx.world, &phys_clone, 0x1001);
        let b_boost = mv
            .fork_sub_branch(b_hold, "boost-impulse")
            .expect("sub-branch forked");
        let b_bank = mv
            .fork_sub_branch(b_hold, "bank-lateral")
            .expect("sub-branch forked");

        if let Some(br) = mv.branch_mut(b_boost) {
            if let Some(body) = br.physics.body_mut(proj_body) {
                body.velocity += Vec3::new(2.2, 3.0, 0.0);
            }
        }
        if let Some(br) = mv.branch_mut(b_bank) {
            if let Some(body) = br.physics.body_mut(proj_body) {
                body.velocity += Vec3::new(1.0, 1.5, -3.2);
            }
        }

        mv.step_all_branches_parallel(36, |_id, w, p, _rng| {
            sync_physics_world_step(p, w, 1.0 / 60.0);
        });

        let digest_hold = mv.branch(b_hold).unwrap().last_state_digest;
        let digest_boost = mv.branch(b_boost).unwrap().last_state_digest;
        let digest_bank = mv.branch(b_bank).unwrap().last_state_digest;
        assert_ne!(digest_hold, digest_boost);
        assert_ne!(digest_boost, digest_bank);

        // Render translucent holographic ghost markers at the alternate branches' terminal positions:
        let ghost_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [0.35, 0.82, 1.0],
                1.48,
                0.05,
                0.35,
            ));
        for bid in [b_hold, b_bank] {
            let gpos = mv
                .branch(bid)
                .unwrap()
                .physics
                .body(proj_body)
                .unwrap()
                .position;
            let _ = ctx.spawn_mesh_with_material(gpos, Vec3::ONE, sphere, ghost_mat);
        }

        // Collapse reality onto `b_boost` with zero asset reloads:
        let mut dst_phys = ctx.physics().unwrap().fork_lightweight();
        assert!(mv.commit_timeline(b_boost, &mut ctx.world, &mut dst_phys, true));
        assert_eq!(mv.branch_count(), 0);
        let committed_pos = ctx.position(proj_ent);

        let metrics = vec![
            TelemetryMetric::text("Parallel Branches Stepped", "3 timelines × 36 ticks"),
            TelemetryMetric::text(
                "Hold vs Boost Digest",
                format!(
                    "0x{:08X} != 0x{:08X}",
                    digest_hold as u32, digest_boost as u32
                ),
            ),
            TelemetryMetric::text(
                "Committed Reality Pose",
                format!(
                    "({:.2}, {:.2}, {:.2}) m",
                    committed_pos.x, committed_pos.y, committed_pos.z
                ),
            ),
            TelemetryMetric::gauge("Asset Reloads on Collapse", "0 reloads (instant)", 1.0),
        ];

        (
            Self {
                committed_entity: proj_ent,
            },
            metrics,
        )
    }

    fn step_demo(&mut self, ctx: &mut EngineContext, dt: f32, _metrics: &mut Vec<TelemetryMetric>) {
        if let Some(tr) = ctx.world.transforms.get_mut(self.committed_entity) {
            tr.rotation = tr.rotation * Quat::from_rotation_y(dt * 1.2);
        }
    }
}

fn main() {
    run_primitive_demo::<MultiverseDemo>();
}
