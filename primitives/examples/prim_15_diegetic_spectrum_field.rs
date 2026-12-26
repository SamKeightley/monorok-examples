#![forbid(unsafe_code)]
//! Primitive #15 (`REN-H13 · AUD-013`) — Maxwell Electromagnetic & Diegetic Spectrum Transport (`DiegeticSpectrumField`).

use monorok::prelude::*;
use monorok::{DiegeticSpectrumField, EmSpectrumBand, SpectrumPartitionSlab};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct DiegeticSpectrumDemo;

impl PrimitiveDemo for DiegeticSpectrumDemo {
    const NUMBER: u32 = 15;
    const SLUG: &'static str = "prim_15_diegetic_spectrum_field";
    const TITLE: &'static str = "Maxwell Electromagnetic & Diegetic Spectrum Transport";
    const RUST_SYMBOL: &'static str = "monorok_core::DiegeticSpectrumField";
    const SPEC_IDS: &'static str = "REN-H13 · AUD-013";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.35, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let tx_pos = Vec3::new(-3.2, 1.2, 0.0);
        let rx_pos = Vec3::new(3.2, 1.2, 0.0);
        let _ = ctx.spawn_pbr_prop(tx_pos, Vec3::ONE, sphere, Color::GOLD, 0.85, 0.2);
        let _ = ctx.spawn_pbr_prop(rx_pos, Vec3::ONE, sphere, Color::SKYBLUE, 0.85, 0.2);

        // Sealed 8 mm Structural Steel Faraday bulkhead between TX and RX:
        let steel_wall = SpectrumPartitionSlab {
            center: Vec3::new(0.0, 1.5, 0.0),
            half_extents: Vec3::new(0.12, 1.5, 2.8),
            thickness_m: 0.008,
            substance: PhysicalSubstance::STRUCTURAL_STEEL,
            moisture_fraction: 0.0,
        };
        let _ = ctx.spawn_pbr_prop(
            steel_wall.center,
            steel_wall.half_extents * 2.0,
            box_mesh,
            Color::GRAY,
            0.9,
            0.25,
        );

        let sealed = DiegeticSpectrumField::evaluate_link(
            tx_pos,
            rx_pos,
            24.0,
            -95.0,
            EmSpectrumBand::UhfSquadComms450Mhz,
            &[steel_wall],
            &[],
        );
        assert!(sealed.faraday_blocked);
        assert!(sealed.radio_static_mix > 0.90);

        // Carve a 0.45 m breach aperture at the top edge of the bulkhead -> Kirchhoff diffraction restores comms!
        let breached = DiegeticSpectrumField::evaluate_link(
            tx_pos,
            rx_pos,
            24.0,
            -95.0,
            EmSpectrumBand::UhfSquadComms450Mhz,
            &[steel_wall],
            &[(Vec3::new(0.0, 1.35, 0.0), 0.45)],
        );
        assert!(breached.routed_via_breach_aperture);
        assert!(breached.snr_db > sealed.snr_db + 30.0);

        let metrics = vec![
            TelemetryMetric::text(
                "Sealed 8 mm Steel Bulkhead",
                format!(
                    "Shielding {:.1} dB · Static {:.0}% (Faraday blocked)",
                    sealed.material_shielding_db,
                    sealed.radio_static_mix * 100.0
                ),
            ),
            TelemetryMetric::text(
                "After 0.45 m Breach Aperture",
                format!(
                    "SNR +{:.1} dB · Static {:.0}% (Diffracted!)",
                    breached.snr_db,
                    breached.radio_static_mix * 100.0
                ),
            ),
            TelemetryMetric::text("Carrier Band", "450 MHz UHF Tactical Squad Comms"),
            TelemetryMetric::gauge(
                "Post-Breach Shannon Link",
                format!("{:.0}%", breached.normalized_bandwidth * 100.0),
                breached.normalized_bandwidth,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<DiegeticSpectrumDemo>();
}
