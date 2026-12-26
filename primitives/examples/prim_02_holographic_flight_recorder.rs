#![forbid(unsafe_code)]
//! Primitive #02 (`DET-006`) — Always-On `< 512 KiB` Holographic Flight Recorder (`HolographicFlightRecorder`).

use std::collections::{BTreeMap, BTreeSet};

use monorok::input::DeterministicInputFrame;
use monorok::prelude::*;
use monorok::replay::{FlightScrubber, HolographicFlightRecorder, MAX_MRKFLIGHT_BYTES};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct FlightRecorderDemo;

impl PrimitiveDemo for FlightRecorderDemo {
    const NUMBER: u32 = 2;
    const SLUG: &'static str = "prim_02_holographic_flight_recorder";
    const TITLE: &'static str = "Always-On < 512 KiB Holographic Flight Recorder";
    const RUST_SYMBOL: &'static str = "monorok_replay::HolographicFlightRecorder";
    const SPEC_IDS: &'static str = "DET-006";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let craft = ctx.spawn_pbr_prop(
            Vec3::new(-3.5, 0.7, 0.0),
            Vec3::new(0.9, 0.5, 1.3),
            cube,
            Color::GOLD,
            0.88,
            0.22,
        );

        let mut recorder = HolographicFlightRecorder::new(0x4D52_4B46, 600, 30);
        for tick in 0..180u64 {
            ctx.world.tick = tick;
            let t = (tick as f32) / 60.0;
            if let Some(tr) = ctx.world.transforms.get_mut_tracked(craft, tick) {
                tr.position = Vec3::new(-3.5 + t * 2.4, 0.7 + (t * 3.0).sin() * 0.45, 0.0);
            }
            let mut values_milli = BTreeMap::new();
            values_milli.insert(ActionId(1), 850);
            let input = DeterministicInputFrame {
                tick,
                values_milli,
                just_pressed_actions: BTreeSet::new(),
                just_released_actions: BTreeSet::new(),
            };
            if tick % 45 == 0 {
                recorder.record_breadcrumb(tick, format!("RenderPass::RtgiTick{tick}"));
            }
            recorder.record_tick(&ctx.world, &input, 0xCAFE_0000 + tick, 142);
        }

        let capsule_bytes = recorder.export_mrkflight_bytes();
        assert!(capsule_bytes.len() <= MAX_MRKFLIGHT_BYTES);

        let scrubber = FlightScrubber::open(&capsule_bytes).expect("valid .mrkflight capsule");
        let tick_count = scrubber.ticks().len();
        let anchor_count = scrubber.anchors().len();
        let breadcrumb_count = scrubber.breadcrumbs().len();
        assert_eq!(tick_count, 180);

        // Visualize anchor keyframe breadcrumbs in 3D:
        for anchor in scrubber.anchors() {
            if let Some(pose) = anchor.entities.iter().find(|e| e.entity == craft) {
                let (tr, _) = pose.to_transform_and_vel();
                let _ = ctx.spawn_pbr_prop(
                    tr.position,
                    Vec3::splat(0.28),
                    cube,
                    Color::SKYBLUE,
                    0.4,
                    0.3,
                );
            }
        }

        let ceiling_ratio = (capsule_bytes.len() as f32) / (MAX_MRKFLIGHT_BYTES as f32);
        let metrics = vec![
            TelemetryMetric::text(
                "Recorded Window",
                format!("{tick_count} ticks (3.0 s @ 60 Hz)"),
            ),
            TelemetryMetric::text(
                "Capsule Size (.mrkflight)",
                format!(
                    "{} B / {} B ceiling",
                    capsule_bytes.len(),
                    MAX_MRKFLIGHT_BYTES
                ),
            ),
            TelemetryMetric::text(
                "Anchor Keyframes & Breadcrumbs",
                format!("{anchor_count} anchors · {breadcrumb_count} breadcrumbs"),
            ),
            TelemetryMetric::gauge(
                "512 KiB Budget Utilization",
                format!("{:.2}%", ceiling_ratio * 100.0),
                ceiling_ratio.max(0.03),
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<FlightRecorderDemo>();
}
