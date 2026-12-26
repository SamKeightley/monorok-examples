#![forbid(unsafe_code)]
//! Primitive #13 (`PHY-015`) — Diegetic Kirchhoff Power-Grid & Electro-Thermal Solver (`KirchhoffGridSolver`).

use monorok::prelude::*;
use monorok::{EntropySharcGrid, KirchhoffGridSolver};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct KirchhoffGridDemo;

impl PrimitiveDemo for KirchhoffGridDemo {
    const NUMBER: u32 = 13;
    const SLUG: &'static str = "prim_13_kirchhoff_grid_solver";
    const TITLE: &'static str = "Diegetic Kirchhoff Power-Grid & Electro-Thermal Solver";
    const RUST_SYMBOL: &'static str = "monorok_core::KirchhoffGridSolver";
    const SPEC_IDS: &'static str = "PHY-015";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        // Node 0 = Ground, Node 1 = 240 V Generator Bus, Node 2 = Breaker-Protected Corridor Rail:
        let mut grid = KirchhoffGridSolver::new(3);
        let mut entropy = EntropySharcGrid::new(0.08);
        grid.add_dc_source(1, 0, 240.0, 0.40);
        let breaker_id = grid.add_breaker(1, 2, 25.0, 8_500.0, 4_500.0);
        grid.add_resistive_load(
            2,
            0,
            48.0,
            Vec3::new(0.0, 2.2, 0.0),
            PhysicalSubstance::STRUCTURAL_STEEL,
        );

        // 1. Nominal operation + dropping a dry Seasoned Oak plank across the live 240 V busbars:
        let _ = grid.step_grid(1.0 / 60.0, Some(&mut entropy), 0, 1);
        let nominal_v = grid.node_voltage(2);
        grid.bridge_nodes_with_substance(
            2,
            0,
            0.8,
            0.004,
            0.05,
            Vec3::new(-1.5, 0.5, 0.0),
            PhysicalSubstance::SEASONED_OAK,
        );
        let _ = grid.step_grid(1.0 / 60.0, Some(&mut entropy), 0, 2);
        let oak_v = grid.node_voltage(2);
        assert!((nominal_v - oak_v).abs() < 0.05); // Oak is a dielectric insulator!

        // 2. Drop a Structural Steel crowbar across the busbars -> brownout sag, Joule heat, arc VFX, I^2*t trip!
        let short_pos = Vec3::new(1.5, 0.5, 0.0);
        grid.bridge_nodes_with_substance(
            2,
            0,
            0.65,
            4.0e-4,
            0.14,
            short_pos,
            PhysicalSubstance::STRUCTURAL_STEEL,
        );
        let first_short = grid.step_grid(1.0 / 60.0, Some(&mut entropy), 0, 3);
        let sag_v = grid.node_voltage(2);
        assert!(sag_v < 110.0);
        assert!(!first_short.arc_bursts.is_empty());

        for step in 0..12u32 {
            let _ = grid.step_grid(1.0 / 60.0, Some(&mut entropy), 0, 10 + step);
        }
        assert!(grid.breakers()[breaker_id].tripped);
        let crowbar_temp_k = entropy.sample_at(short_pos).temperature_k;
        assert!(crowbar_temp_k > 310.0);

        // Render busbars, oak plank (left), and heated steel crowbar (right):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.35, -0.5),
            Vec3::new(5.5, 0.12, 0.14),
            box_mesh,
            Color::ORANGE,
            0.95,
            0.18,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.35, 0.5),
            Vec3::new(5.5, 0.12, 0.14),
            box_mesh,
            Color::ORANGE,
            0.95,
            0.18,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-1.5, 0.48, 0.0),
            Vec3::new(0.25, 0.08, 1.3),
            box_mesh,
            Color::BROWN,
            0.0,
            0.75,
        );
        let _ = ctx.spawn_pbr_prop(
            short_pos,
            Vec3::new(0.14, 0.10, 1.3),
            box_mesh,
            Color::GOLD,
            0.9,
            0.22,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Oak Plank Across 240 V Rail",
                format!("{oak_v:.1} V (insulator — zero fault)"),
            ),
            TelemetryMetric::text(
                "Steel Crowbar Short Brownout",
                format!("{nominal_v:.1} V -> {sag_v:.1} V rail sag"),
            ),
            TelemetryMetric::text(
                "Electro-Thermal Heating & Breaker",
                format!("Crowbar {:.1} K · I^2*t Breaker TRIPPED", crowbar_temp_k),
            ),
            TelemetryMetric::gauge(
                "Nodal G*v = i Protection",
                "Cleared fault + spawned arc VFX",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<KirchhoffGridDemo>();
}
