#![forbid(unsafe_code)]
//! Primitive #17 (`AUD-012 · PHY-012`) — Finite-Velocity Metric Wavefronts & Supersonic Mach Cones (`CausalWaveBus`).

use monorok::prelude::*;
use monorok::{CausalWaveBus, CausalWaveKind, WaveMedium, WaveReceiverSample};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct CausalWaveDemo;

impl PrimitiveDemo for CausalWaveDemo {
    const NUMBER: u32 = 17;
    const SLUG: &'static str = "prim_17_causal_wave_bus";
    const TITLE: &'static str = "Finite-Velocity Metric Wavefronts & Supersonic Mach Cones";
    const RUST_SYMBOL: &'static str = "monorok_core::CausalWaveBus";
    const SPEC_IDS: &'static str = "AUD-012 · PHY-012";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 12.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.32, 18, 28));
        let torus = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::torus(2.2, 0.08, 36, 12));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.12, 0.0),
            Vec3::ONE,
            torus,
            Color::GOLD,
            0.9,
            0.2,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.0, 2.5),
            Vec3::ONE,
            sphere,
            Color::SKYBLUE,
            0.6,
            0.3,
        );

        let mut bus = CausalWaveBus::new();
        // 1. Subsonic blast wave at origin in 343 m/s air observed 68.6 m away (arrives at t = 0.200 s!):
        let _ = bus.emit_transient(
            CausalWaveKind::BlastShockwave,
            101,
            Vec3::ZERO,
            Vec3::ZERO,
            WaveMedium::AIR_20C,
            450.0,
            155.0,
            90.0,
            250.0,
        );
        // 2. Mach 2.57 (882 m/s) supersonic round flying past off-axis observer at (0, 0, 6.86 m):
        let _ = bus
            .emit_supersonic_segment(
                202,
                Vec3::new(-40.0, 1.2, 0.0),
                Vec3::new(48.2, 1.2, 0.0),
                0.0,
                0.10,
                WaveMedium::AIR_20C,
                12.0,
                142.0,
                1_200.0,
                60.0,
            )
            .expect("Mach > 1 supersonic wake registered");

        let receivers = [
            WaveReceiverSample {
                receiver_id: 1,
                position: Vec3::new(68.6, 0.0, 0.0),
                velocity: Vec3::ZERO,
                portal_override_distance_m: None,
            },
            WaveReceiverSample {
                receiver_id: 2,
                position: Vec3::new(0.0, 1.2, 6.86),
                velocity: Vec3::ZERO,
                portal_override_distance_m: None,
            },
        ];

        let mut early = Vec::new();
        bus.step_and_collect_arrivals(0.01, &receivers, &mut early);
        assert!(early.is_empty()); // Causal silence before wavefront arrival!

        let mut all_arrivals = Vec::new();
        for _ in 0..25 {
            bus.step_and_collect_arrivals(0.01, &receivers, &mut all_arrivals);
        }

        let blast = all_arrivals
            .iter()
            .find(|e| e.kind == CausalWaveKind::BlastShockwave && e.receiver_id == 1)
            .expect("blast arrived at 68.6 m");
        let mach_crack = all_arrivals
            .iter()
            .find(|e| e.kind == CausalWaveKind::SupersonicMachCone && e.receiver_id == 2)
            .expect("Mach cone shock swept off-axis receiver");

        assert!((blast.exact_arrival_time_s - 0.200).abs() < 0.015);
        assert!(mach_crack.source_mach > 2.4);

        let metrics = vec![
            TelemetryMetric::text(
                "Blast Wave at 68.6 m (343 m/s)",
                format!(
                    "t = {:.3} s · {:.1} dB SPL",
                    blast.exact_arrival_time_s, blast.arrived_spl_db
                ),
            ),
            TelemetryMetric::text(
                "Supersonic Ballistic N-Wave",
                format!(
                    "Mach {:.2} · cone half-angle {:.1} deg",
                    mach_crack.source_mach,
                    mach_crack.mach_cone_half_angle_rad.to_degrees()
                ),
            ),
            TelemetryMetric::text("Pre-Arrival Causality", "0 premature events at t = 10 ms"),
            TelemetryMetric::gauge("Huygens Cone Accuracy", "Closed-form sin(mu) = 1/M", 1.0),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<CausalWaveDemo>();
}
