#![forbid(unsafe_code)]
//! Primitive #16 (`REN-H14`) — Time-Gated Photon Transport & Around-the-Corner NLOS Lidar (`ConfocalNlosScanner`).

use monorok::prelude::*;
use monorok::sim::NlosReflectorTarget;
use monorok::{evaluate_tof_gated_radiance, ConfocalNlosScanner, TofPulseGateConfig};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct ConfocalNlosDemo;

impl PrimitiveDemo for ConfocalNlosDemo {
    const NUMBER: u32 = 16;
    const SLUG: &'static str = "prim_16_confocal_nlos_scanner";
    const TITLE: &'static str = "Time-Gated Photon Transport & Around-the-Corner NLOS Lidar";
    const RUST_SYMBOL: &'static str = "monorok_core::ConfocalNlosScanner";
    const SPEC_IDS: &'static str = "REN-H14";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.38, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        // Sensor at (-2.5, 1.2, 2.5), visible diffuse relay wall at z = -2.2, hidden target behind corner at (2.2, 1.2, 0.4):
        let sensor_pos = Vec3::new(-2.5, 1.2, 2.5);
        let hidden_pos = Vec3::new(2.2, 1.2, 0.4);
        let _ = ctx.spawn_pbr_prop(sensor_pos, Vec3::ONE, sphere, Color::SKYBLUE, 0.8, 0.2);
        let _ = ctx.spawn_pbr_prop(hidden_pos, Vec3::ONE, sphere, Color::GOLD, 0.9, 0.15);
        // Relay wall + L-corner occluder wall blocking direct sensor->target LOS:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.5, -2.4),
            Vec3::new(7.0, 3.0, 0.3),
            box_mesh,
            Color::LIGHTGRAY,
            0.05,
            0.8,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.5, 1.4),
            Vec3::new(0.35, 3.0, 3.4),
            box_mesh,
            Color::DARKGRAY,
            0.1,
            0.7,
        );

        let mut relay_points = Vec::new();
        for ix in 0..7 {
            for iy in 0..3 {
                let rx = -1.8 + (ix as f32) * 0.65;
                let ry = 0.6 + (iy as f32) * 0.65;
                relay_points.push((Vec3::new(rx, ry, -2.2), Vec3::Z));
            }
        }

        let scanner = ConfocalNlosScanner::default();
        let histograms = scanner.capture_transient_histograms(
            sensor_pos,
            &relay_points,
            &[NlosReflectorTarget {
                position: hidden_pos,
                radar_albedo: 0.95,
            }],
            |_a, _b| false, // All relay wall patches have clear paths to both sensor and hidden corridor!
        );
        let (_vol, peak) = scanner.backproject_hidden_volume(
            sensor_pos,
            &histograms,
            Vec3::new(0.5, 0.2, -1.5),
            Vec3::new(3.5, 2.4, 2.0),
            [12, 8, 12],
            &ctx.job_pool,
        );
        let peak = peak.expect("confocal ellipsoidal backprojection localized hidden target");
        let loc_err_m = peak.voxel_center.distance(hidden_pos);
        assert!(loc_err_m < 0.65);

        let gated = evaluate_tof_gated_radiance(
            [1.0, 0.8, 0.5],
            9.0,
            Vec3::Z,
            &TofPulseGateConfig::default(),
        );
        assert!(gated[0] > 0.1);

        let metrics = vec![
            TelemetryMetric::text(
                "Relay-Wall Histogram Patches",
                format!("{} confocal bounce patches", relay_points.len()),
            ),
            TelemetryMetric::text(
                "Reconstructed Hidden Peak",
                format!(
                    "({:.2}, {:.2}, {:.2}) m",
                    peak.voxel_center.x, peak.voxel_center.y, peak.voxel_center.z
                ),
            ),
            TelemetryMetric::text(
                "3-Bounce Localization Error",
                format!("{loc_err_m:.2} m around 90 deg corner"),
            ),
            TelemetryMetric::gauge(
                "NLOS Peak Confidence",
                format!("{:.0}%", peak.confidence * 100.0),
                peak.confidence.max(0.25),
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<ConfocalNlosDemo>();
}
