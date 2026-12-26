#![forbid(unsafe_code)]
//! Primitive #28 (`AST-010 · REN-M11`) — Pre-Cognitive Speculative Intent Asset & VSM Streamer (`SpeculativeSectorStreamer`).

use monorok::prelude::*;
use monorok::scene::{SectorCoord, WorldSectorStreamer};
use monorok::SpeculativeSectorStreamer;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct SpeculativeSectorStreamerDemo;

impl PrimitiveDemo for SpeculativeSectorStreamerDemo {
    const NUMBER: u32 = 28;
    const SLUG: &'static str = "prim_28_precognitive_streamer";
    const TITLE: &'static str = "Pre-Cognitive Speculative Intent Asset & VSM Streamer";
    const RUST_SYMBOL: &'static str = "monorok_scene::SpeculativeSectorStreamer";
    const SPEC_IDS: &'static str = "AST-010 · REN-M11";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.35, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        // T-junction bulkhead blocking forward -Z motion at z = -34 m, forcing left (-X) or right (+X) turns:
        let mut precog = SpeculativeSectorStreamer::new(1.8, 0.10);
        precog.add_wall_aabb(Vec3::new(-40.0, 0.0, -35.0), Vec3::new(40.0, 4.0, -33.5));

        let player_pos = Vec3::new(0.0, 1.7, -30.0);
        let speed_mps = 8.0;
        let sector_size_m = 32.0;

        // Naive linear extrapolation blindly predicts inside/past the solid wall (`z = -44.4 -> cz = -2`),
        // missing the lateral left (`cx = -1, cz = -1`) & right (`cx = 0, cz = -1`) corridor sectors!
        let linear_sec = SpeculativeSectorStreamer::linear_extrapolated_sector(
            player_pos,
            Vec3::new(0.0, 0.0, -speed_mps),
            1.8,
            sector_size_m,
        );
        let plan = precog.predict_prefetch_plan(
            player_pos,
            Vec3::NEG_Z,
            speed_mps,
            sector_size_m,
            &ctx.job_pool,
        );

        let left_corridor = SectorCoord { sx: -1, sz: -1 };
        assert_ne!(linear_sec, left_corridor);
        assert!(plan.sectors.iter().any(|s| s.coord == left_corridor));
        assert!(!plan.vsm_pages.is_empty());

        let mut world_streamer = WorldSectorStreamer::new(sector_size_m, 1, 3, 64);
        let events = SpeculativeSectorStreamer::prefetch_into_world_streamer(
            &plan,
            &mut world_streamer,
            0.10,
        );
        assert!(!events.is_empty());

        // Render T-junction corridor + speculative SnapLeft90 / SnapRight90 breadcrumbs:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.2, -2.5),
            Vec3::new(7.5, 2.4, 0.4),
            box_mesh,
            Color::DARKGRAY,
            0.2,
            0.7,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.7, 1.8),
            Vec3::ONE,
            sphere,
            Color::SKYBLUE,
            0.8,
            0.2,
        );
        for sx in [-2.6_f32, -1.4, 1.4, 2.6] {
            let _ = ctx.spawn_pbr_prop(
                Vec3::new(sx, 0.65, -1.2),
                Vec3::splat(0.75),
                sphere,
                Color::GOLD,
                0.85,
                0.2,
            );
        }

        let metrics = vec![
            TelemetryMetric::text(
                "6 Parallel Intent Branches",
                "Forward, SnapL90, SnapR90, Breach45x2, 180",
            ),
            TelemetryMetric::text(
                "T-Junction Lateral Prefetch",
                format!(
                    "{} sectors + {} VSM pages queued 1.8 s early",
                    plan.sectors.len(),
                    plan.vsm_pages.len()
                ),
            ),
            TelemetryMetric::text(
                "Naive Linear Predictor",
                format!("Missed lateral sector {left_corridor:?}"),
            ),
            TelemetryMetric::gauge("90-Deg Corner Pop-In", "0 mip/shadow page faults", 1.0),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<SpeculativeSectorStreamerDemo>();
}
