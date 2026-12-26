#![forbid(unsafe_code)]
//! Primitive #47 (`AUD-019`) — Geometry-Only Phononic Bandgap Metamaterial (`PhononicBandgapMetamaterial`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Open unshielded corridor (`0 dB` stop-band attenuation).
//! - *Shō* (Center): `a = 0.50 m` periodic stone colonnade silencing the `343 Hz` Bragg alarm band by `> 26 dB`!
//! - *Ten* (Right): `140 Hz` human voice passband glides cleanly (`< 1.5 dB` loss) through the exact same pillars!
//! - *Ketsu* (`[G]`): Slides pillar spacing `a` (`0.50 m -> 0.20 m -> 0.85 m`) to retune the acoustic cloak live!

use monorok::prelude::*;
use monorok::{AudioClipId, PhononicBandgapMetamaterial};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct PhononicDemo {
    lattice: PhononicBandgapMetamaterial,
    pillars: Vec<Entity>,
    tuning_idx: u8,
}

impl PrimitiveDemo for PhononicDemo {
    const NUMBER: u32 = 47;
    const SLUG: &'static str = "prim_47_phononic_bandgap_metamaterial";
    const TITLE: &'static str = "Geometry-Only Phononic Bandgap Acoustic Cloak";
    const RUST_SYMBOL: &'static str = "monorok_audio::PhononicBandgapMetamaterial";
    const SPEC_IDS: &'static str = "AUD-019";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Slide Colonnade Pitch (a = 0.50m / 0.20m / 0.85m) to Retune Bragg Silence Band!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.18, 2.2, 20));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.34);

        let lattice = PhononicBandgapMetamaterial {
            lattice_spacing_m: 0.50,
            column_radius_m: 0.20,
            lattice_rows: 6,
            wave_speed_mps: 343.0,
        };
        let stop = lattice.evaluate_frequency(343.0);
        let pass = lattice.evaluate_frequency(140.0);

        assert!(stop.inside_stopband && stop.attenuation_db > 24.0);
        assert!(!pass.inside_stopband && pass.attenuation_db < 1.5);

        // Spawn periodic 4x3 sonic-crystal colonnade in center:
        let mut pillars = Vec::new();
        for row in 0..3 {
            for col in 0..4 {
                let x = -1.125 + (col as f32) * 0.75;
                let z = -0.8 + (row as f32) * 0.8;
                let e = ctx.spawn_pbr_prop(
                    Vec3::new(x, 1.1, z),
                    Vec3::ONE,
                    cyl,
                    Color::GOLD,
                    0.88,
                    0.22,
                );
                pillars.push(e);
            }
        }

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Unshielded Corridor",
                "0.0 dB Insertion Loss (All Frequencies Audible)",
            ),
            TelemetryMetric::gauge(
                "Sho · 343 Hz Bragg Stop-Band",
                format!(
                    "-{:.1} dB Cloaked! ([{:.0}..{:.0} Hz] Bandgap)",
                    stop.attenuation_db, stop.bandgap_min_hz, stop.bandgap_max_hz
                ),
                (stop.attenuation_db / 35.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · 140 Hz Speech Passband",
                format!(
                    "-{:.2} dB Loss ({:.0}% Voice Amplitude Passed!)",
                    pass.attenuation_db,
                    pass.transmitted_amplitude_01 * 100.0
                ),
                pass.transmitted_amplitude_01,
            ),
        ];

        (
            Self {
                lattice,
                pillars,
                tuning_idx: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.tuning_idx = (self.tuning_idx + 1) % 3;
        let (spacing_m, r_m, spread) = match self.tuning_idx {
            1 => (0.20, 0.08, 0.42),
            2 => (0.85, 0.32, 1.15),
            _ => (0.50, 0.20, 0.75),
        };
        self.lattice.lattice_spacing_m = spacing_m;
        self.lattice.column_radius_m = r_m;
        let fc = self.lattice.bragg_center_freq_hz();
        let stop = self.lattice.evaluate_frequency(fc);

        for (idx, &e) in self.pillars.iter().enumerate() {
            let row = idx / 4;
            let col = idx % 4;
            if let Some(tr) = ctx.world.transforms.get_mut(e) {
                tr.position.x = -1.5 * spread + (col as f32) * spread;
                tr.position.z = -spread + (row as f32) * spread;
            }
        }
        ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
            Vec3::ZERO,
            8.0,
            0.85,
        ));
        ctx.play_sfx_3d(AudioClipId::CHIME_PING, Vec3::ZERO, Vec3::ZERO, -3.0);
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Retuned Sonic Crystal",
            format!(
                "a = {:.2} m -> Cloaks {:.0} Hz (-{:.1} dB!)",
                spacing_m, fc, stop.attenuation_db
            ),
            (stop.attenuation_db / 35.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<PhononicDemo>();
}
