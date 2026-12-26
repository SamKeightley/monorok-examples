#![forbid(unsafe_code)]
//! Primitive #11 (`REN-H16`) — Metallurgical Biography & Iridescent Temper-Scar Tensor (`ChronoSurfaceHistory`).

use monorok::prelude::*;
use monorok::ChronoSurfaceHistory;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct ChronoSurfaceDemo;

impl PrimitiveDemo for ChronoSurfaceDemo {
    const NUMBER: u32 = 11;
    const SLUG: &'static str = "prim_11_chrono_surface_history";
    const TITLE: &'static str = "Metallurgical Biography & Iridescent Temper-Scar Tensor";
    const RUST_SYMBOL: &'static str = "monorok_core::ChronoSurfaceHistory";
    const SPEC_IDS: &'static str = "REN-H16";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.55, 24, 36));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.45);

        let steel = PhysicalSubstance::STRUCTURAL_STEEL;

        // 5 persistent 16-byte metallurgical biographies on identical STRUCTURAL_STEEL:
        let mut h_burnished = ChronoSurfaceHistory::new();
        h_burnished.record_sliding_contact(40_000.0, 0.02, 20.0, &steel);

        let mut h_straw = ChronoSurfaceHistory::new();
        h_straw.record_thermal_exposure(500.0, 12.0, 0.05);

        let mut h_violet = ChronoSurfaceHistory::new();
        h_violet.record_thermal_exposure(545.0, 12.0, 0.05);

        let mut h_blue = ChronoSurfaceHistory::new();
        h_blue.record_thermal_exposure(590.0, 12.0, 0.05);

        let mut h_scale = ChronoSurfaceHistory::new();
        h_scale.record_thermal_exposure(960.0, 12.0, 0.05);

        let straw_tint = h_straw.temper_interference_tint_rgb(&steel);
        let blue_tint = h_blue.temper_interference_tint_rgb(&steel);
        assert!(straw_tint[0] > straw_tint[2]); // Golden straw: R > B
        assert!(blue_tint[2] > blue_tint[0]); // Gunmetal temper blue: B > R
        assert!(h_burnished.evolve_substance(&steel).micro_roughness_um < steel.micro_roughness_um);

        for (i, hist) in [h_burnished, h_straw, h_violet, h_blue, h_scale]
            .iter()
            .enumerate()
        {
            let x = -3.6 + (i as f32) * 1.8;
            let mat = ctx
                .assets
                .register_material(RuntimeMaterialDesc::from_aged_substance(&steel, hist));
            let _ = ctx.spawn_mesh_with_material(Vec3::new(x, 0.72, 0.0), Vec3::ONE, sphere, mat);
        }

        let metrics = vec![
            TelemetryMetric::text(
                "500 K Golden Straw Oxide",
                format!(
                    "RGB = [{:.2}, {:.2}, {:.2}] (R > B)",
                    straw_tint[0], straw_tint[1], straw_tint[2]
                ),
            ),
            TelemetryMetric::text(
                "590 K Gunmetal Temper Blue",
                format!(
                    "RGB = [{:.2}, {:.2}, {:.2}] (B > R)",
                    blue_tint[0], blue_tint[1], blue_tint[2]
                ),
            ),
            TelemetryMetric::text(
                "Archard Sliding Burnish",
                format!(
                    "{:.2} um -> {:.2} um mirror polish",
                    steel.micro_roughness_um,
                    h_burnished.evolve_substance(&steel).micro_roughness_um
                ),
            ),
            TelemetryMetric::gauge(
                "Per-Surface Footprint",
                "16 bytes (#[repr(C, align(16))])",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<ChronoSurfaceDemo>();
}
