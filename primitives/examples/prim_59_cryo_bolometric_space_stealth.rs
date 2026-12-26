#![forbid(unsafe_code)]
//! Primitive #59 (`ASTRO-006 · AI-019`) — Cryogenic Bolometric Space IR Stealth (`CryoBolometricSpaceStealth`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Nose-On): `24 K` liquid-$H_2$ forward shadow baffle shifts Wien peak to `120.7 um` (`max range ~164 km` -> UNDETECTED at `500 km`!).
//! - *Shō* (Broadside / Aft): Exposing `920 K` aft radiators flares IR detection out past `240,000 km`!
//! - *Ten* (Solar Glare Transit): Skimming a solar/planetary limb raises IRST background floor `250×`.
//! - *Ketsu* (`[G]`): Yaws the Stealth Corvette (`Nose-On 24 K Stealth` <-> `Broadside 920 K Radiator Flare`)!

use monorok::prelude::*;
use monorok::{AudioClipId, CryoBolometricSpaceStealth};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct SpaceStealthDemo {
    stealth: CryoBolometricSpaceStealth,
    corvette_hull: Entity,
    baffle_disc: Entity,
    yawed_broadside: bool,
}

impl PrimitiveDemo for SpaceStealthDemo {
    const NUMBER: u32 = 59;
    const SLUG: &'static str = "prim_59_cryo_bolometric_space_stealth";
    const TITLE: &'static str = "Cryogenic LH2 Bolometric Space IR Stealth";
    const RUST_SYMBOL: &'static str = "monorok_ai::CryoBolometricSpaceStealth";
    const SPEC_IDS: &'static str = "ASTRO-006 · AI-019";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Yaw Corvette Relative to 500 km Enemy IRST: 24 K Nose Stealth <-> 920 K Aft Flare!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(1.15, 0.14, 28));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.32);

        let stealth = CryoBolometricSpaceStealth::default();
        let nose = stealth.evaluate_ir_detection(Vec3::NEG_Z, Vec3::new(0.0, 0.0, -500.0), 0.0);
        let tail = stealth.evaluate_ir_detection(Vec3::NEG_Z, Vec3::new(0.0, 0.0, 500.0), 0.0);
        let glare = stealth.evaluate_ir_detection(Vec3::NEG_Z, Vec3::new(0.0, 0.0, 500.0), 1.0);

        assert!(!nose.detected_at_current_range && nose.max_detection_range_km < 250.0);
        assert!(tail.detected_at_current_range && tail.max_detection_range_km > 150_000.0);
        assert!(glare.max_detection_range_km < tail.max_detection_range_km * 0.10);

        // Stealth corvette fuselage + oversized 24 K LH2 cryo nosecone umbrella:
        let corvette_hull = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.35, 0.4),
            Vec3::new(0.95, 0.85, 2.8),
            cube,
            Color::DARKGRAY,
            0.85,
            0.26,
        );
        let baffle_disc = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.35, -1.25),
            Vec3::new(1.3, 1.0, 1.3),
            cyl,
            Color::SKYBLUE,
            0.94,
            0.12,
        );

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · 24 K LH2 Nose-On @ 500 km",
                format!(
                    "UNDETECTED! (Max {:.0} km · Wien {:.0} um)",
                    nose.max_detection_range_km, nose.wien_peak_wavelength_um
                ),
                0.04,
            ),
            TelemetryMetric::gauge(
                "Sho · 920 K Exposed Aft Radiators",
                format!(
                    "DETECTED Out to {:.0} km! (Wien {:.1} um)",
                    tail.max_detection_range_km, tail.wien_peak_wavelength_um
                ),
                1.0,
            ),
            TelemetryMetric::gauge(
                "Ten · Solar Limb Glare Masking",
                format!(
                    "Glare Cuts Enemy IRST Range to {:.0} km",
                    glare.max_detection_range_km
                ),
                0.22,
            ),
        ];

        (
            Self {
                stealth,
                corvette_hull,
                baffle_disc,
                yawed_broadside: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.yawed_broadside = !self.yawed_broadside;
        let fwd = if self.yawed_broadside {
            Vec3::X
        } else {
            Vec3::NEG_Z
        };
        let rep = self
            .stealth
            .evaluate_ir_detection(fwd, Vec3::new(0.0, 0.0, -500.0), 0.0);
        let q = if self.yawed_broadside {
            Quat::from_axis_angle(Vec3::Y, std::f32::consts::FRAC_PI_2)
        } else {
            Quat::IDENTITY
        };
        if let Some(tr) = ctx.world.transforms.get_mut(self.corvette_hull) {
            tr.rotation = q;
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.baffle_disc) {
            tr.position = if self.yawed_broadside {
                Vec3::new(1.65, 1.35, 0.4)
            } else {
                Vec3::new(0.0, 1.35, -1.25)
            };
        }
        ctx.play_sfx_3d(
            if rep.detected_at_current_range {
                AudioClipId::ALERT_PULSE
            } else {
                AudioClipId::CHIME_PING
            },
            Vec3::new(0.0, 1.35, 0.0),
            Vec3::ZERO,
            -3.0,
        );
        metrics[0] = TelemetryMetric::gauge(
            "Ketsu · 500 km IRST Bore-Sight",
            format!(
                "Detected={} · Apparent {:.0} K · Max {:.0} km",
                rep.detected_at_current_range, rep.apparent_hull_kelvin, rep.max_detection_range_km
            ),
            if rep.detected_at_current_range {
                1.0
            } else {
                0.05
            },
        );
    }
}

fn main() {
    run_primitive_demo::<SpaceStealthDemo>();
}
