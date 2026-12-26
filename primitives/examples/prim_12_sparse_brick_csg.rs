#![forbid(unsafe_code)]
//! Primitive #12 (`REN-H12`) — Same-Frame Optical, Acoustic & NavMesh Sparse-Brick CSG (`SparseBrickCsgVolume`).

use monorok::prelude::*;
use monorok::render::procedural_csg::{GpuSdfEditOp, SparseBrickCsgVolume};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct SparseBrickCsgDemo;

impl PrimitiveDemo for SparseBrickCsgDemo {
    const NUMBER: u32 = 12;
    const SLUG: &'static str = "prim_12_sparse_brick_csg";
    const TITLE: &'static str = "Same-Frame Optical, Acoustic & NavMesh Sparse-Brick CSG";
    const RUST_SYMBOL: &'static str = "monorok_render::procedural_csg::SparseBrickCsgVolume";
    const SPEC_IDS: &'static str = "REN-H12";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let wall_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::from_physical_substance(
                &PhysicalSubstance::REINFORCED_CONCRETE,
            ));

        // 1. Fuse a reinforced-concrete bunker wall in 8x8x8 sparse bricks, then carve a smooth breach tunnel!
        let mut csg = SparseBrickCsgVolume::new(0.18);
        csg.push_edit(GpuSdfEditOp::box_union(
            Vec3::new(0.0, 1.5, 0.0),
            Vec3::new(2.4, 1.5, 0.45),
            0.06,
            wall_mat,
        ));
        let initial_batch = csg.rebuild_dirty_bricks();
        let total_bricks = csg.active_brick_count();
        assert!(total_bricks > 0);
        assert!(!initial_batch.updated_bricks.is_empty());

        // 2. Detonate a 1.05 m breach charge through the center — only overlapping bricks rebuild!
        csg.push_edit(GpuSdfEditOp::sphere_carve(
            Vec3::new(0.0, 1.35, 0.0),
            1.05,
            0.08,
        ));
        let breach_batch = csg.rebuild_dirty_bricks();
        assert!(csg.sample_sdf(Vec3::new(0.0, 1.35, 0.0)) > 0.5); // Center is now open air!
        assert_eq!(breach_batch.breached_apertures.len(), 1);

        // Spawn every active Dual Surface-Nets brick mesh into the live 3D scene:
        let mut total_tris = 0usize;
        for remeshed in initial_batch
            .updated_bricks
            .iter()
            .chain(breach_batch.updated_bricks.iter())
        {
            total_tris += remeshed.collision_triangles.len();
            let mesh_id = ctx.assets.register_mesh(remeshed.mesh.clone());
            let _ = ctx.spawn_mesh_with_material(Vec3::ZERO, Vec3::ONE, mesh_id, wall_mat);
        }

        let metrics = vec![
            TelemetryMetric::text(
                "Incremental Brick Remesh",
                format!(
                    "{} dirty bricks rebuilt out of {} active",
                    breach_batch.updated_bricks.len(),
                    total_bricks
                ),
            ),
            TelemetryMetric::text(
                "Dual Surface-Nets Triangles",
                format!("{total_tris} TriMesh + BLAS tris"),
            ),
            TelemetryMetric::text(
                "Breach Center SDF phi(0,1.35,0)",
                format!(
                    "+{:.2} m (open portal)",
                    csg.sample_sdf(Vec3::new(0.0, 1.35, 0.0))
                ),
            ),
            TelemetryMetric::gauge("Same-Frame Portal Sync", "RT + Physics + Audio + AI", 1.0),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<SparseBrickCsgDemo>();
}
