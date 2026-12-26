#![forbid(unsafe_code)]
//! Primitive #18 (`AUD-014`) — Aeroacoustic Vortex-Shedding & Cavity-Resonance Synthesizer (`AeroAcousticSynth`).

use monorok::audio::{AeroAcousticSynth, AeroApertureProfile, AeroEdgeProfile};
use monorok::prelude::*;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct AeroAcousticDemo;

impl PrimitiveDemo for AeroAcousticDemo {
    const NUMBER: u32 = 18;
    const SLUG: &'static str = "prim_18_aeroacoustic_synth";
    const TITLE: &'static str = "Aeroacoustic Vortex-Shedding & Cavity-Resonance Synthesizer";
    const RUST_SYMBOL: &'static str = "monorok_audio::AeroAcousticSynth";
    const SPEC_IDS: &'static str = "AUD-014";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.5, 1.0, 24));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        // Visual katana blade (left), heavy warhammer maul (center), and cracked vault door (right):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.4, 1.2, 0.0),
            Vec3::new(0.06, 1.5, 0.12),
            cyl,
            Color::RAYWHITE,
            0.95,
            0.12,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.2, 0.0),
            Vec3::new(0.55, 0.85, 0.55),
            box_mesh,
            Color::DARKGRAY,
            0.85,
            0.35,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(2.4, 1.3, 0.0),
            Vec3::new(1.2, 2.4, 0.2),
            box_mesh,
            Color::GOLD,
            0.7,
            0.3,
        );

        let katana_tone = AeroAcousticSynth::analyze_moving_edge(
            &AeroEdgeProfile::KATANA_BLADE,
            Vec3::new(30.0, 0.0, 0.0),
            Vec3::ZERO,
        );
        let maul_tone = AeroAcousticSynth::analyze_moving_edge(
            &AeroEdgeProfile::HEAVY_MAUL,
            Vec3::new(18.0, 0.0, 0.0),
            Vec3::ZERO,
        );
        let cracked_door_howl = AeroAcousticSynth::analyze_aperture_howl(
            &AeroApertureProfile {
                gap_width_m: 0.032,
                gap_height_m: 2.1,
                wall_thickness_m: 0.25,
                backing_room_volume_m3: 42.0,
            },
            14.0,
        );

        assert!(katana_tone.strouhal_freq_hz > 800.0);
        assert!(maul_tone.strouhal_freq_hz < 90.0);
        assert!(cracked_door_howl.resonance_q > 10.0);

        let mut synth = AeroAcousticSynth::new(48_000.0, 0xAE20);
        let mut pcm = [0.0f32; 512];
        synth.render_into(&katana_tone, &mut pcm);
        let peak = pcm.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
        assert!(peak > 0.001);

        let metrics = vec![
            TelemetryMetric::text(
                "6 mm Katana @ 30 m/s",
                format!(
                    "{:.0} Hz Strouhal whistle (Re = {:.0})",
                    katana_tone.strouhal_freq_hz, katana_tone.reynolds_number
                ),
            ),
            TelemetryMetric::text(
                "85 mm Heavy Maul @ 18 m/s",
                format!("{:.1} Hz deep vortex whoosh", maul_tone.strouhal_freq_hz),
            ),
            TelemetryMetric::text(
                "3.2 cm Cracked Vault Door",
                format!(
                    "Slit {:.0} Hz · Helmholtz {:.1} Hz (Q = {:.1})",
                    cracked_door_howl.strouhal_freq_hz,
                    cracked_door_howl.helmholtz_freq_hz,
                    cracked_door_howl.resonance_q
                ),
            ),
            TelemetryMetric::gauge(
                "Audio Assets Required",
                "0 .wav files (pure fluid DSP)",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<AeroAcousticDemo>();
}
