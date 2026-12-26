#![forbid(unsafe_code)]
//! Primitive #08 (`PHY-010 · REN-H02 · AUD-009`) — "One-Truth" SI `PhysicalSubstance` Tensor.

use monorok::prelude::*;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct PhysicalSubstanceDemo;

impl PrimitiveDemo for PhysicalSubstanceDemo {
    const NUMBER: u32 = 8;
    const SLUG: &'static str = "prim_08_physical_substance";
    const TITLE: &'static str = "\"One-Truth\" SI PhysicalSubstance Tensor";
    const RUST_SYMBOL: &'static str = "monorok_core::PhysicalSubstance";
    const SPEC_IDS: &'static str = "PHY-010 · REN-H02 · AUD-009";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.62, 24, 36));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.08, 0.52);

        let substances = [
            (-3.3_f32, PhysicalSubstance::STRUCTURAL_STEEL),
            (-1.1, PhysicalSubstance::TEMPERED_GLASS),
            (1.1, PhysicalSubstance::SEASONED_OAK),
            (3.3, PhysicalSubstance::REINFORCED_CONCRETE),
        ];

        for (x, sub) in substances {
            let mat = ctx
                .assets
                .register_material(RuntimeMaterialDesc::from_physical_substance(&sub));
            let _ = ctx.spawn_mesh_with_material(Vec3::new(x, 0.72, 0.0), Vec3::ONE, sphere, mat);
        }

        let steel = PhysicalSubstance::STRUCTURAL_STEEL;
        let oak = PhysicalSubstance::SEASONED_OAK;
        let steel_opt = steel.derive_optical_props();
        let steel_mech = steel.derive_mechanical_props();
        let oak_mech = oak.derive_mechanical_props();
        let steel_pcm = synthesize_substance_impact_pcm(&steel, 65.0, 0.35, 48_000.0);

        assert!(steel_opt.metallic > 0.85);
        assert!(steel_mech.longitudinal_wave_speed_mps > oak_mech.longitudinal_wave_speed_mps);
        assert!(!steel_pcm.is_empty());

        let metrics = vec![
            TelemetryMetric::text(
                "Steel Fresnel F0 & Metallic",
                format!(
                    "F0 = [{:.2}, {:.2}, {:.2}] · metallic = {:.2}",
                    steel_opt.f0_rgb[0],
                    steel_opt.f0_rgb[1],
                    steel_opt.f0_rgb[2],
                    steel_opt.metallic
                ),
            ),
            TelemetryMetric::text(
                "Longitudinal Sound Speed c_L",
                format!(
                    "Steel {:.0} m/s vs Oak {:.0} m/s",
                    steel_mech.longitudinal_wave_speed_mps, oak_mech.longitudinal_wave_speed_mps
                ),
            ),
            TelemetryMetric::text(
                "Modal Impact PCM (48 kHz)",
                format!(
                    "{} samples synthesized from SI E/tan(delta)",
                    steel_pcm.len()
                ),
            ),
            TelemetryMetric::gauge(
                "Unified SI Subsystems",
                "Optics + Physics + Audio + VFX",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<PhysicalSubstanceDemo>();
}
