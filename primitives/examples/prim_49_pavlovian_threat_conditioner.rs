#![forbid(unsafe_code)]
//! Primitive #49 (`AI-016`) — Rescorla–Wagner Associative Threat Conditioning & Habituation (`PavlovianThreatConditioner`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Tossed pebbles (`lambda = 0.0`) rapidly habituate (`IgnoreHabituated` after 3 false alarms!).
//! - *Shō* (Center): Pairing a brass bell (`cue 2`) with a steam blast (`lambda = 1.0`) conditions `V > 0.52` fear!
//! - *Ten* (Right): Ringing the **unarmed bell alone** triggers instant `ConditionedFearEvade` (zero ammo spent!).
//! - *Ketsu* (`[G]`): Rings the Feint Bell (`Sentry Flees!`) or runs Extinction Trials (`Unlearns Fear`)!

use monorok::prelude::*;
use monorok::{AudioClipId, ConditionedResponse, PavlovianThreatConditioner};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct PavlovianDemo {
    brain: PavlovianThreatConditioner,
    sentry_entity: Entity,
    bell_entity: Entity,
    feint_active: bool,
}

impl PrimitiveDemo for PavlovianDemo {
    const NUMBER: u32 = 49;
    const SLUG: &'static str = "prim_49_pavlovian_threat_conditioner";
    const TITLE: &'static str = "Rescorla-Wagner Pavlovian Conditioning & Habituation AI";
    const RUST_SYMBOL: &'static str = "monorok_ai::PavlovianThreatConditioner";
    const SPEC_IDS: &'static str = "AI-016";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Toggle Harmless Bell Feint (Sentry Flees!) <-> Unreinforced Extinction Trials!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.42, 1.7, 20));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.40, 18, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let mut brain = PavlovianThreatConditioner::new();
        for _ in 0..4 {
            brain.observe_trial(&[1], 0.0);
        }
        let pebble_eval = brain.evaluate_cue(1);
        assert_eq!(pebble_eval.response, ConditionedResponse::IgnoreHabituated);

        brain.observe_trial(&[2], 1.0);
        brain.observe_trial(&[2], 1.0);
        let bell_eval = brain.evaluate_cue(2);
        assert_eq!(
            bell_eval.response,
            ConditionedResponse::ConditionedFearEvade
        );

        // Ki (Left): Harmless pebble pile:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.4, 0.30, 0.0),
            Vec3::splat(0.65),
            sphere,
            Color::GRAY,
            0.10,
            0.65,
        );

        // Sho (Center): Brass conditioning bell:
        let bell_entity = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.55, 0.0),
            Vec3::splat(0.95),
            sphere,
            Color::GOLD,
            0.96,
            0.16,
        );

        // Ten (Right): Conditioned guard sentry cylinder:
        let sentry_entity = ctx.spawn_pbr_prop(
            Vec3::new(2.2, 0.85, 0.0),
            Vec3::ONE,
            cyl,
            Color::SKYBLUE,
            0.55,
            0.30,
        );

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · Pebble #4 Habituation",
                format!(
                    "Novelty {:.2} -> {:?}",
                    pebble_eval.novelty_salience_01, pebble_eval.response
                ),
                pebble_eval.novelty_salience_01,
            ),
            TelemetryMetric::gauge(
                "Sho · Bell + Trap Conditioning",
                format!(
                    "Rescorla-Wagner V = {:.2} (> 0.52 Fear)",
                    bell_eval.associative_threat_v
                ),
                (bell_eval.associative_threat_v / 1.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::text(
                "Ten · Unarmed Bell Feint",
                format!("{:?} (Flees Without Detonation!)", bell_eval.response),
            ),
        ];

        (
            Self {
                brain,
                sentry_entity,
                bell_entity,
                feint_active: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.feint_active = !self.feint_active;
        if self.feint_active {
            let ev = self.brain.evaluate_cue(2);
            if let Some(tr) = ctx.world.transforms.get_mut(self.sentry_entity) {
                tr.position.x = 4.65;
            }
            if let Some(tr) = ctx.world.transforms.get_mut(self.bell_entity) {
                tr.scale = Vec3::splat(1.20);
            }
            ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
                Vec3::new(0.0, 0.05, 0.0),
                9.0,
                0.9,
            ));
            ctx.play_sfx_3d(
                AudioClipId::CHIME_PING,
                Vec3::new(0.0, 1.55, 0.0),
                Vec3::ZERO,
                -2.0,
            );
            metrics[2] = TelemetryMetric::gauge(
                "Ketsu · Bell Feint Triggered!",
                format!(
                    "V = {:.2} -> {:?} (Retreated to +4.65m!)",
                    ev.associative_threat_v, ev.response
                ),
                ev.associative_threat_v.clamp(0.0, 1.0),
            );
        } else {
            // Run 3 unreinforced extinction rings (`lambda = 0`) -> sentry overcomes phobia, then re-pair once:
            for _ in 0..4 {
                self.brain.observe_trial(&[2], 0.0);
            }
            let ext = self.brain.evaluate_cue(2);
            self.brain.observe_trial(&[2], 1.0);
            self.brain.observe_trial(&[2], 1.0);
            if let Some(tr) = ctx.world.transforms.get_mut(self.sentry_entity) {
                tr.position.x = 2.2;
            }
            if let Some(tr) = ctx.world.transforms.get_mut(self.bell_entity) {
                tr.scale = Vec3::splat(0.95);
            }
            ctx.play_sfx_3d(
                AudioClipId::MODAL_METAL,
                Vec3::new(2.2, 0.85, 0.0),
                Vec3::ZERO,
                -3.5,
            );
            metrics[2] = TelemetryMetric::gauge(
                "Ketsu · Extinction & Re-Arm",
                format!(
                    "Extinction V dropped to {:.2} ({:?}) · Re-Armed!",
                    ext.associative_threat_v, ext.response
                ),
                ext.associative_threat_v.clamp(0.0, 1.0),
            );
        }
    }
}

fn main() {
    run_primitive_demo::<PavlovianDemo>();
}
