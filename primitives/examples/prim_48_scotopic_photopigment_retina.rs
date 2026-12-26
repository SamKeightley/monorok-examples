#![forbid(unsafe_code)]
//! Primitive #48 (`AI-015 · REN-H22`) — Biochemical Rhodopsin Dark-Adaptation & Red-Light Preservation (`ScotopicPhotopigmentRetina`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): `655 nm` deep-red map lantern (`350 lux`) preserving `> 94%` scotopic rod rhodopsin!
//! - *Shō* (Center): `1,400 K` warm campfire (`350 lux`) bleaching guard night vision down below `35%`.
//! - *Ten* (Right): `18,000 lux` magnesium flashbang inducing transient flash scotoma (`acuity < 0.15`).
//! - *Ketsu* (`[G]`): Cycles Lighting Exposure (`655 nm Red Lantern` -> `18,000 lux Flashbang` -> `90 s Dark Recovery`)!

use monorok::prelude::*;
use monorok::{AudioClipId, LightSpectrumClass, ScotopicPhotopigmentRetina};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct ScotopicDemo {
    retina: ScotopicPhotopigmentRetina,
    beacon_sphere: Entity,
    step_idx: u8,
}

impl PrimitiveDemo for ScotopicDemo {
    const NUMBER: u32 = 48;
    const SLUG: &'static str = "prim_48_scotopic_photopigment_retina";
    const TITLE: &'static str = "Scotopic Rhodopsin Dark-Adaptation & 655nm Red Stealth";
    const RUST_SYMBOL: &'static str = "monorok_ai::ScotopicPhotopigmentRetina";
    const SPEC_IDS: &'static str = "AI-015 · REN-H22";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Cycle Retinal Exposure: 655nm Red Map Light -> 18,000 lux Flashbang -> Dark Recovery!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.32, 1.4, 20));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.42, 18, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.36);

        let mut scout_red = ScotopicPhotopigmentRetina::default();
        let mut guard_fire = ScotopicPhotopigmentRetina::default();
        let mut sentry_flash = ScotopicPhotopigmentRetina::default();

        let mut rep_red =
            scout_red.step_exposure(350.0, LightSpectrumClass::DeepRedTactical655nm, 2.0);
        let mut rep_fire = guard_fire.step_exposure(350.0, LightSpectrumClass::WarmFirelight, 2.0);
        for _ in 0..9 {
            rep_red = scout_red.step_exposure(350.0, LightSpectrumClass::DeepRedTactical655nm, 2.0);
            rep_fire = guard_fire.step_exposure(350.0, LightSpectrumClass::WarmFirelight, 2.0);
        }
        let rep_flash =
            sentry_flash.step_exposure(18_000.0, LightSpectrumClass::BroadbandWhite, 0.25);

        assert!(rep_red.low_light_acuity_01 > 0.92);
        assert!(rep_fire.low_light_acuity_01 < 0.35);
        assert!(rep_flash.flash_scotoma_01 > 0.65);

        // Ki (Left): 655 nm deep-red tactical chart pedestal:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.4, 0.7, 0.0),
            Vec3::ONE,
            cyl,
            Color::RED,
            0.45,
            0.28,
        );

        // Sho (Center): Interactive light beacon sphere:
        let beacon_sphere = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.35, 0.0),
            Vec3::ONE,
            sphere,
            Color::ORANGE,
            0.20,
            0.15,
        );

        // Ten (Right): White magnesium flare canister:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(3.4, 0.7, 0.0),
            Vec3::ONE,
            cyl,
            Color::RAYWHITE,
            0.85,
            0.16,
        );

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · 655 nm Red Lantern (20 s)",
                format!(
                    "{:.1}% Rhodopsin Spared · Acuity {:.0}%",
                    rep_red.unbleached_rhodopsin_01 * 100.0,
                    rep_red.low_light_acuity_01 * 100.0
                ),
                rep_red.low_light_acuity_01,
            ),
            TelemetryMetric::gauge(
                "Sho · 350 lux Campfire Guard",
                format!(
                    "Bleached to {:.1}% Night Acuity!",
                    rep_fire.low_light_acuity_01 * 100.0
                ),
                rep_fire.low_light_acuity_01,
            ),
            TelemetryMetric::gauge(
                "Ten · 18,000 lux Flashbang",
                format!(
                    "Scotoma {:.0}% · Blinded Acuity {:.1}%",
                    rep_flash.flash_scotoma_01 * 100.0,
                    rep_flash.low_light_acuity_01 * 100.0
                ),
                rep_flash.flash_scotoma_01,
            ),
        ];

        (
            Self {
                retina: ScotopicPhotopigmentRetina::default(),
                beacon_sphere,
                step_idx: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.step_idx = (self.step_idx + 1) % 3;
        let (rep, scale, label) = match self.step_idx {
            1 => (
                self.retina
                    .step_exposure(22_000.0, LightSpectrumClass::BroadbandWhite, 0.35),
                1.85,
                "22,000 lux Strobe Dazzle!",
            ),
            2 => {
                let mut r =
                    self.retina
                        .step_exposure(0.4, LightSpectrumClass::DeepRedTactical655nm, 15.0);
                for _ in 0..5 {
                    r = self.retina.step_exposure(
                        0.4,
                        LightSpectrumClass::DeepRedTactical655nm,
                        15.0,
                    );
                }
                (r, 0.65, "90 s Starlight Rhodopsin Regeneration")
            }
            _ => (
                self.retina
                    .step_exposure(350.0, LightSpectrumClass::DeepRedTactical655nm, 10.0),
                1.0,
                "655 nm Deep-Red Chart Lamp",
            ),
        };
        if let Some(tr) = ctx.world.transforms.get_mut(self.beacon_sphere) {
            tr.scale = Vec3::splat(scale);
        }
        ctx.play_sfx_3d(
            AudioClipId::ALERT_PULSE,
            Vec3::new(0.0, 1.35, 0.0),
            Vec3::ZERO,
            -3.0,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Live Observer Retina",
            format!(
                "{} -> Night Acuity {:.0}% (Scotoma {:.0}%)",
                label,
                rep.low_light_acuity_01 * 100.0,
                rep.flash_scotoma_01 * 100.0
            ),
            rep.low_light_acuity_01,
        );
    }
}

fn main() {
    run_primitive_demo::<ScotopicDemo>();
}
