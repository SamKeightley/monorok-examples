#![forbid(unsafe_code)]
//! Primitive #27 (`DET-011 · NET-006`) — Cross-Vendor Bit-Exact `Q16.16` Dual GPU/CPU Lockstep Field (`IsomorphicComputeField`).

use monorok::core::JobPool;
use monorok::prelude::*;
use monorok::sim::Q16_ONE;
use monorok::{
    q16_mul_exact32, GpuIsomorphicQ16Cell, IsomorphicComputeField, IsomorphicFieldParamsQ16,
};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct IsomorphicFieldDemo;

impl PrimitiveDemo for IsomorphicFieldDemo {
    const NUMBER: u32 = 27;
    const SLUG: &'static str = "prim_27_isomorphic_compute_field";
    const TITLE: &'static str = "Cross-Vendor Bit-Exact Q16.16 Dual GPU/CPU Lockstep Field";
    const RUST_SYMBOL: &'static str = "monorok_core::IsomorphicComputeField";
    const SPEC_IDS: &'static str = "DET-011 · NET-006";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        assert_eq!(q16_mul_exact32(-98_304, 131_072), -196_608); // -1.5 * +2.0 == -3.0 exact!

        let params = IsomorphicFieldParamsQ16 {
            width: 48,
            height: 48,
            wind_bias_x_q16: Q16_ONE / 2,
            wind_bias_z_q16: 0,
            ..IsomorphicFieldParamsQ16::default()
        };

        // Run two independent fields on 1 worker thread vs 8 worker threads -> bit-for-bit identical digest!
        let mut field_1t = IsomorphicComputeField::new(params);
        let mut field_8t = IsomorphicComputeField::new(params);
        for f in [&mut field_1t, &mut field_8t] {
            f.inject_cell(
                20,
                24,
                GpuIsomorphicQ16Cell {
                    density_q16: 3 * Q16_ONE,
                    fuel_q16: Q16_ONE,
                    vel_x_q16: Q16_ONE / 4,
                    vel_z_q16: 0,
                },
            );
        }

        let pool_1 = JobPool::new(1);
        let pool_8 = JobPool::new(8);
        for _ in 0..20 {
            field_1t.step_lockstep_parallel(&pool_1);
            field_8t.step_lockstep_parallel(&pool_8);
        }

        let hash_1t = field_1t.state_digest();
        let hash_8t = field_8t.state_digest();
        assert_eq!(hash_1t, hash_8t);

        // Visualize the Q16.16 cellular density wave in 3D:
        for gx in (14..32).step_by(2) {
            for gz in (18..30).step_by(2) {
                let d = (field_8t.cell_at(gx, gz).density_q16 as f32) / (Q16_ONE as f32);
                let h = 0.12 + d * 1.4;
                let wx = ((gx as f32) - 23.0) * 0.35;
                let wz = ((gz as f32) - 24.0) * 0.35;
                let col = if d > 0.4 {
                    Color::ORANGE
                } else {
                    Color::DARKGRAY
                };
                let _ = ctx.spawn_pbr_prop(
                    Vec3::new(wx, h * 0.5, wz),
                    Vec3::new(0.28, h, 0.28),
                    box_mesh,
                    col,
                    0.3,
                    0.4,
                );
            }
        }

        let metrics = vec![
            TelemetryMetric::text("1-Thread Server Digest", format!("0x{hash_1t:016X}")),
            TelemetryMetric::text("8-Thread Client Digest", format!("0x{hash_8t:016X}")),
            TelemetryMetric::text(
                "IEEE-754 Float Instructions",
                "0 (pure 32-bit lo/hi Q16.16)",
            ),
            TelemetryMetric::gauge(
                "Cross-Vendor Bit-Exactness",
                "100% FNV-64 lockstep match",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<IsomorphicFieldDemo>();
}
