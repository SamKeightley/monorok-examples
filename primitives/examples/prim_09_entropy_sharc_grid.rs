#![forbid(unsafe_code)]
//! Primitive #09 (`PHY-011 · REN-H11`) — Thermodynamic-Structural-Optical Continuum (`EntropySharcGrid`).

use monorok::prelude::*;
use monorok::{EntropySharcGrid, SubstanceEntropyCoupling};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct EntropySharcDemo;

impl PrimitiveDemo for EntropySharcDemo {
    const NUMBER: u32 = 9;
    const SLUG: &'static str = "prim_09_entropy_sharc_grid";
    const TITLE: &'static str = "Thermodynamic-Structural-Optical Continuum (EntropySHARC)";
    const RUST_SYMBOL: &'static str = "monorok_core::EntropySharcGrid";
    const SPEC_IDS: &'static str = "PHY-011 · REN-H11";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let knot_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::trefoil_knot(0.75, 0.14, 72, 16));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let glass = PhysicalSubstance::TEMPERED_GLASS;
        let steel = PhysicalSubstance::STRUCTURAL_STEEL;
        let mut entropy = EntropySharcGrid::new(0.25);

        // 1. Heat tempered glass pane to ~920 K, then quench with 285 K cold water -> Biot thermal-shock fracture!
        let pane_pos = Vec3::new(-1.8, 1.1, 0.0);
        let heated_glass_cell = entropy.deposit_thermal_energy(pane_pos, 195_000.0, &glass);
        let quench = entropy.apply_fluid_quench(pane_pos, 285.0, 0.90, &glass, 0, 0x2026);
        let post_cell = entropy.sample_at(pane_pos);
        let glass_coupled =
            glass.evaluate_coupled_entropy_state(&post_cell, quench.thermal_shock_dt_k);

        assert!(quench.steam_burst.is_some());
        assert!(glass_coupled.spontaneous_thermal_fracture);

        // Render Voronoi-shattered glass shards on the left:
        let glass_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::from_physical_substance(&glass));
        let shards = fracture_box_voronoi(
            Vec3::new(0.9, 1.0, 0.08),
            35.0,
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, -12.0),
            8,
            0x51A7,
        );
        for (i, shard) in shards.iter().enumerate() {
            let spread = shard.centroid_offset * 1.45;
            let scale = shard.volume.cbrt().clamp(0.18, 0.65);
            let _ = ctx.spawn_mesh_with_material(
                pane_pos + spread + Vec3::new(0.0, (i as f32) * 0.02, 0.0),
                Vec3::new(scale, scale, 0.14),
                box_mesh,
                glass_mat,
            );
        }

        // 2. Heat steel coil above Draper point (798 K) -> Planck blackbody SHARC GI emission!
        let coil_pos = Vec3::new(1.8, 1.1, 0.0);
        let hot_steel_cell = entropy.deposit_thermal_energy(coil_pos, 620_000.0, &steel);
        let steel_coupled = steel.evaluate_coupled_entropy_state(&hot_steel_cell, 0.0);
        assert!(steel_coupled.blackbody_radiance_rgb[0] > 0.2);

        let mut glowing_mat = RuntimeMaterialDesc::from_physical_substance(&steel);
        glowing_mat.emissive = steel_coupled.blackbody_radiance_rgb;
        let glowing_slot = ctx.assets.register_material(glowing_mat);
        let _ = ctx.spawn_mesh_with_material(coil_pos, Vec3::ONE, knot_mesh, glowing_slot);

        let metrics = vec![
            TelemetryMetric::text(
                "Glass Quench Thermal Shock",
                format!(
                    "{:.0} K -> {:.0} K (sigma_shock = {:.0} MPa -> SHATTER!)",
                    heated_glass_cell.temperature_k,
                    quench.post_quench_kelvin,
                    glass_coupled.thermal_shock_stress_mpa
                ),
            ),
            TelemetryMetric::text(
                "Draper-Point Steel Coil",
                format!(
                    "{:.0} K · E(T) = {:.1} GPa · pitch = {:.2}x",
                    hot_steel_cell.temperature_k,
                    steel_coupled.effective_youngs_modulus_gpa,
                    steel_coupled.modal_pitch_scale
                ),
            ),
            TelemetryMetric::text("Latent Steam VFX Emitted", "Yes (2.26 MJ/kg boil plume)"),
            TelemetryMetric::gauge("Active SHARC Hash Cells", "2 / 65,536 active", 1.0),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<EntropySharcDemo>();
}
