#![forbid(unsafe_code)]
//! Primitive #40 (`AUD-017 · AI-014`) — Time-of-Flight Acoustic-Impedance Biosonar (`ChronoAcousticEchoTomography`).

use monorok::prelude::*;
use monorok::{
    AcousticReflectorSample, AudioClipId, BiosonarMaterialClass, ChronoAcousticEchoTomography,
};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct BiosonarDemo {
    scanner: ChronoAcousticEchoTomography,
    reflectors: Vec<AcousticReflectorSample>,
    pulse_count: u32,
}

impl PrimitiveDemo for BiosonarDemo {
    const NUMBER: u32 = 40;
    const SLUG: &'static str = "prim_40_chrono_acoustic_echo_tomography";
    const TITLE: &'static str = "Time-of-Flight Acoustic-Impedance Biosonar Tomography";
    const RUST_SYMBOL: &'static str = "monorok_audio::ChronoAcousticEchoTomography";
    const SPEC_IDS: &'static str = "AUD-017 · AI-014";
    const INTERACTION_HINT: Option<&'static str> = Some(
        "[G / Enter] Emit Biosonar Clap From Your Current Walk Position -> Classify Nearby Matter!",
    );

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        // Low-lux cavern mood so wavefront pings & material impedance colors pop vividly:
        ctx.environment.sun_illuminance_lux = 18_000.0;
        ctx.environment.sky_intensity = 0.35;

        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.12);

        let reflectors = vec![
            AcousticReflectorSample {
                position: Vec3::new(-3.6, 1.0, -3.5),
                normal: Vec3::Z,
                substance: PhysicalSubstance::FRESH_SNOW,
            },
            AcousticReflectorSample {
                position: Vec3::new(0.0, 1.0, -4.5),
                normal: Vec3::Z,
                substance: PhysicalSubstance::SEASONED_OAK,
            },
            AcousticReflectorSample {
                position: Vec3::new(3.6, 1.0, -3.5),
                normal: Vec3::Z,
                substance: PhysicalSubstance::STRUCTURAL_STEEL,
            },
        ];

        let scanner = ChronoAcousticEchoTomography::default();
        let echoes = scanner.pulse_scan(Vec3::new(0.0, 1.0, 2.5), 1.0, &reflectors);
        assert_eq!(echoes.len(), 3);
        let snow = echoes
            .iter()
            .find(|e| e.material_class == BiosonarMaterialClass::PorousAbsorber)
            .unwrap();
        let steel = echoes
            .iter()
            .find(|e| e.material_class == BiosonarMaterialClass::HighImpedanceMetal)
            .unwrap();
        assert!(steel.echo_amplitude_01 > snow.echo_amplitude_01 * 4.0);

        // Spawn the 3 physical acoustic reflector monoliths (Snow Absorber, Oak Timber, Steel Bulkhead):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.6, 1.0, -3.5),
            Vec3::new(1.8, 2.0, 0.5),
            box_mesh,
            Color::RAYWHITE,
            0.0,
            0.92,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.0, -4.5),
            Vec3::new(1.8, 2.0, 0.5),
            box_mesh,
            Color::BROWN,
            0.0,
            0.72,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(3.6, 1.0, -3.5),
            Vec3::new(1.8, 2.0, 0.5),
            box_mesh,
            Color::GOLD,
            0.94,
            0.18,
        );
        ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
            Vec3::ZERO,
            14.0,
            1.0,
        ));

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · Fresh Snow Bank (Porous)",
                format!("Amp {:.2} · Stealth Absorber", snow.echo_amplitude_01),
                snow.echo_amplitude_01,
            ),
            TelemetryMetric::text(
                "Sho · Seasoned Oak Panel",
                "Z = 3.00 MRayl · Warm Timber Return",
            ),
            TelemetryMetric::gauge(
                "Ten · Structural Steel Bulkhead",
                format!(
                    "Z = {:.1} MRayl · Amp {:.2} ({:.1} ms)",
                    steel.specific_impedance_rayls * 1.0e-6,
                    steel.echo_amplitude_01,
                    steel.round_trip_delay_s * 1_000.0
                ),
                steel.echo_amplitude_01,
            ),
        ];

        (
            Self {
                scanner,
                reflectors,
                pulse_count: 1,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.pulse_count += 1;
        let eye = ctx.environment.camera_eye;
        let echoes = self.scanner.pulse_scan(eye, 1.0, &self.reflectors);
        ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
            Vec3::new(eye.x, 0.0, eye.z),
            18.0,
            1.0,
        ));
        if let Some(nearest) = echoes.first() {
            let clip = match nearest.material_class {
                BiosonarMaterialClass::PorousAbsorber => AudioClipId::MODAL_SNOW,
                BiosonarMaterialClass::ResonantOrganicOrTimber => AudioClipId::MODAL_WOOD,
                BiosonarMaterialClass::HighImpedanceMetal => AudioClipId::MODAL_METAL,
                _ => AudioClipId::MODAL_STONE,
            };
            ctx.play_sfx_3d(clip, nearest.hit_position, Vec3::ZERO, -2.5);
            metrics[2] = TelemetryMetric::gauge(
                "Ketsu · Live Biosonar Nearest Echo",
                format!(
                    "Pulse #{} -> {:?} ({:.1} ms ToF)",
                    self.pulse_count,
                    nearest.material_class,
                    nearest.round_trip_delay_s * 1_000.0
                ),
                nearest.echo_amplitude_01,
            );
        }
    }
}

fn main() {
    run_primitive_demo::<BiosonarDemo>();
}
