#![forbid(unsafe_code)]
//! Primitive #19 (`AUD-015 · AI-008`) — Solid-Borne Seismic & Impedance-Matched Vibration Network (`LithicWaveNetwork`).

use monorok::prelude::*;
use monorok::LithicWaveNetwork;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct LithicWaveDemo;

impl PrimitiveDemo for LithicWaveDemo {
    const NUMBER: u32 = 19;
    const SLUG: &'static str = "prim_19_lithic_wave_network";
    const TITLE: &'static str = "Solid-Borne Seismic & Impedance-Matched Vibration Network";
    const RUST_SYMBOL: &'static str = "monorok_audio::LithicWaveNetwork";
    const SPEC_IDS: &'static str = "AUD-015 · AI-008";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.32, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.25, 0.45);

        let steel = PhysicalSubstance::STRUCTURAL_STEEL;
        let snow = PhysicalSubstance::FRESH_SNOW;

        // 1. Welded steel hull deck (Z1 == Z2 -> T = 100%) vs Fresh Snow acoustic decoupler (T < 1.2%):
        let mut hull_net = LithicWaveNetwork::new();
        let n_src = hull_net.add_node(Vec3::new(-12.0, 0.0, 0.0), steel);
        let n_mid = hull_net.add_node(Vec3::new(0.0, 0.0, 0.0), steel);
        let n_rx = hull_net.add_node(Vec3::new(12.0, 0.0, 0.0), steel);
        hull_net.connect(n_src, n_mid);
        hull_net.connect(n_mid, n_rx);
        let steel_arrival = hull_net
            .solve_propagation(n_src, n_rx)
            .expect("P-wave propagated across welded steel deck");

        let mut snow_net = LithicWaveNetwork::new();
        let s0 = snow_net.add_node(Vec3::new(-12.0, 0.0, 0.0), snow);
        let s1 = snow_net.add_node(Vec3::new(0.0, 0.0, 0.0), steel);
        let s2 = snow_net.add_node(Vec3::new(12.0, 0.0, 0.0), steel);
        snow_net.connect(s0, s1);
        snow_net.connect(s1, s2);
        let snow_arrival = snow_net.solve_propagation(s0, s2).unwrap();

        assert!(steel_arrival.arrival_delay_s < steel_arrival.air_reference_delay_s * 0.12);
        assert!(snow_arrival.attenuation_db > steel_arrival.attenuation_db + 18.0);

        // 2. 3-Sensor Seismic TDOA Footstep Triangulation on a 3,650 m/s concrete slab:
        let true_step_xz = [3.4_f32, -2.2_f32];
        let sensors = [[-6.0, -5.0], [6.0, -5.0], [0.0, 6.0]];
        let c_slab = 3_650.0_f32;
        let times = sensors.map(|s| {
            ((true_step_xz[0] - s[0]).powi(2) + (true_step_xz[1] - s[1]).powi(2)).sqrt() / c_slab
        });
        let est_xz = LithicWaveNetwork::triangulate_planar_tdoa(
            sensors,
            times,
            c_slab,
            [-8.0, -8.0],
            [8.0, 8.0],
        );
        let tdoa_err_m =
            ((est_xz[0] - true_step_xz[0]).powi(2) + (est_xz[1] - true_step_xz[1]).powi(2)).sqrt();
        assert!(tdoa_err_m < 0.25);

        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.0, 0.25, 0.0),
            Vec3::new(2.5, 0.2, 1.5),
            box_mesh,
            Color::GRAY,
            0.9,
            0.22,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(2.0, 0.25, 0.0),
            Vec3::new(2.5, 0.2, 1.5),
            box_mesh,
            Color::RAYWHITE,
            0.0,
            0.85,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(1.5, 0.65, -0.8),
            Vec3::ONE,
            sphere,
            Color::GOLD,
            0.85,
            0.2,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "24 m Steel Deck P-Wave vs Air",
                format!(
                    "{:.2} ms solid vs {:.1} ms air (15x faster!)",
                    steel_arrival.arrival_delay_s * 1_000.0,
                    steel_arrival.air_reference_delay_s * 1_000.0
                ),
            ),
            TelemetryMetric::text(
                "Snow Acoustic Decoupling",
                format!(
                    "Steel {:.1} dB loss vs Snow Pad {:.1} dB loss",
                    steel_arrival.attenuation_db, snow_arrival.attenuation_db
                ),
            ),
            TelemetryMetric::text(
                "3-Sensor TDOA Footstep Error",
                format!("{tdoa_err_m:.3} m localization error"),
            ),
            TelemetryMetric::gauge(
                "Impedance Physics (4*Z1*Z2/(Z1+Z2)^2)",
                "100% SI derived",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<LithicWaveDemo>();
}
