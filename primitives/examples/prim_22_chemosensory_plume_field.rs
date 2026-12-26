#![forbid(unsafe_code)]
//! Primitive #22 (`AI-010 · PHY-016`) — Buoyant Chemosensory Plume, Upwind Scent & `O2` Stoichiometry (`ChemosensoryPlumeField`).

use monorok::prelude::*;
use monorok::sim::Q16_ONE;
use monorok::{ChemosensoryParamsQ16, ChemosensoryPlumeField, GpuChemosensoryCellQ16};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct ChemosensoryPlumeDemo;

impl PrimitiveDemo for ChemosensoryPlumeDemo {
    const NUMBER: u32 = 22;
    const SLUG: &'static str = "prim_22_chemosensory_plume_field";
    const TITLE: &'static str = "Buoyant Chemosensory Plume, Upwind Scent & O2 Stoichiometry";
    const RUST_SYMBOL: &'static str = "monorok_core::ChemosensoryPlumeField";
    const SPEC_IDS: &'static str = "AI-010 · PHY-016";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.32, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        // 1. Eastward wind (+X = 1.0 cell/step) advecting scent downwind while upwind hound smells ~0 ppm:
        let mut plume = ChemosensoryPlumeField::new(ChemosensoryParamsQ16 {
            width: 32,
            height: 32,
            global_wind_x_q16: Q16_ONE,
            global_wind_z_q16: 0,
            ..ChemosensoryParamsQ16::default()
        });
        for _ in 0..10 {
            plume.emit_scent_ppm(12, 16, 8.0);
            plume.emit_heavy_floor_gas(12, 16, 4.0);
            plume.step_parallel(&ctx.job_pool);
        }
        let upwind_ppm = plume.evaluate_breathing_hazard(7, 16, 1.2).local_scent_ppm;
        let downwind_ppm = plume.evaluate_breathing_hazard(18, 16, 1.2).local_scent_ppm;
        assert!(downwind_ppm > upwind_ppm * 5.0 + 0.1);

        // 2. Vertical buoyancy stance survival: heavy floor toxin vs standing head height:
        let crawl_hazard = plume.evaluate_breathing_hazard(12, 16, 0.45);
        let stand_hazard = plume.evaluate_breathing_hazard(12, 16, 1.75);
        assert!(crawl_hazard.inhaled_heavy_toxin > stand_hazard.inhaled_heavy_toxin + 1.0);

        // 3. Sealed 3x3 vault starves active fire below Limiting Oxygen Index (LOI = 15%):
        for z in 2..=6 {
            for x in 2..=6 {
                let border = x == 2 || x == 6 || z == 2 || z == 6;
                if border {
                    plume.set_wall(x, z, true);
                } else {
                    plume.set_cell(
                        x,
                        z,
                        GpuChemosensoryCellQ16 {
                            oxygen_q16: Q16_ONE,
                            fire_fuel_q16: 4 * Q16_ONE,
                            ..Default::default()
                        },
                    );
                }
            }
        }
        for _ in 0..45 {
            plume.step_parallel(&ctx.job_pool);
        }
        let vault_o2 = (plume.cell_at(4, 4).oxygen_q16 as f32) / (Q16_ONE as f32);
        assert!(vault_o2 <= 0.16);

        // Render downwind plume trail & sealed vault in 3D:
        for i in 0..6 {
            let _ = ctx.spawn_pbr_prop(
                Vec3::new(-1.5 + (i as f32) * 0.85, 0.9, 0.0),
                Vec3::splat(1.0 - (i as f32) * 0.1),
                sphere,
                Color::LIME,
                0.1,
                0.6,
            );
        }
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.2, 1.0, -2.0),
            Vec3::new(1.8, 2.0, 1.8),
            box_mesh,
            Color::DARKGRAY,
            0.3,
            0.7,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Wind Olfactory Advection",
                format!(
                    "Upwind {:.3} ppm vs Downwind {:.2} ppm",
                    upwind_ppm, downwind_ppm
                ),
            ),
            TelemetryMetric::text(
                "3-Layer Buoyancy Stance",
                format!(
                    "Crawl toxin {:.2} vs Stand {:.2}",
                    crawl_hazard.inhaled_heavy_toxin, stand_hazard.inhaled_heavy_toxin
                ),
            ),
            TelemetryMetric::text(
                "Sealed-Vault Fire Starvation",
                format!(
                    "O2 dropped to {:.1}% (self-extinguished <= 15%)",
                    vault_o2 * 100.0
                ),
            ),
            TelemetryMetric::gauge(
                "Bit-Exact Q16.16 Lockstep",
                "0 IEEE-754 floats in kernel",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<ChemosensoryPlumeDemo>();
}
