#![forbid(unsafe_code)]
//! Primitive #53 (`AI-018 · REN-H24`) — Active Chromatophore & KL-Divergence Camouflage (`ErgodicInformationCamouflage`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Stationary powered suit on coursed slate converges to `< 0.03` KL salience (`invisible`!).
//! - *Shō* (Center): Sprinting (`6.5 m/s`) across `4 cycles/m` tile exceeds chromatophore slew bandwidth (`shimmer > 0.75`!).
//! - *Ten* (Right): Cutting `85 W` busbar power exposes high-contrast unpowered crimson armor (`powered_online = false`).
//! - *Ketsu* (`[G]`): Cycles Suit State (`Stationary Blend` -> `6.5 m/s Sprint Shimmer` -> `EMP Power Loss`)!

use monorok::prelude::*;
use monorok::{AudioClipId, ErgodicInformationCamouflage};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct CamouflageDemo {
    suit: ErgodicInformationCamouflage,
    stalker_mat: u32,
    stalker_entity: Entity,
    mode: u8,
}

impl PrimitiveDemo for CamouflageDemo {
    const NUMBER: u32 = 53;
    const SLUG: &'static str = "prim_53_ergodic_information_camouflage";
    const TITLE: &'static str = "Ergodic KL-Divergence & Chromatophore Camouflage";
    const RUST_SYMBOL: &'static str = "monorok_ai::ErgodicInformationCamouflage";
    const SPEC_IDS: &'static str = "AI-018 · REN-H24";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Cycle Active Camo: Stationary Blend -> 6.5 m/s Sprint Phase-Lag Shimmer -> EMP Power Cut!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.42, 1.75, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.30);

        let slate_bg = Vec3::new(0.18, 0.20, 0.25);
        let mut suit = ErgodicInformationCamouflage::default();
        let mut still = suit.step_camouflage(slate_bg, 4.0, 0.0, 120.0, 0.6);
        for _ in 0..6 {
            still = suit.step_camouflage(slate_bg, 4.0, 0.0, 120.0, 0.6);
        }
        let sprint = suit.step_camouflage(slate_bg, 4.0, 6.5, 120.0, 0.1);
        let mut unpowered = sprint;
        for _ in 0..6 {
            unpowered = suit.step_camouflage(slate_bg, 4.0, 0.0, 0.0, 0.6);
        }

        assert!(still.kl_salience_01 < 0.03);
        assert!(sprint.motion_shimmer_01 > 0.75);
        assert!(!unpowered.powered_online && unpowered.kl_salience_01 > 0.50);

        // Ki (Left): Blended low-visibility suit silhouette:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.4, 0.88, 0.0),
            Vec3::ONE,
            cyl,
            Color::DARKGRAY,
            0.18,
            0.34,
        );

        // Sho (Center): Live interactive chromatophore suit:
        let stalker_mat = ctx.assets.register_material(RuntimeMaterialDesc {
            base_color: [
                still.adapted_rgb.x,
                still.adapted_rgb.y,
                still.adapted_rgb.z,
                1.0,
            ],
            metallic: 0.25,
            roughness: 0.28,
            clearcoat: 0.75,
            ..RuntimeMaterialDesc::default()
        });
        let stalker_entity =
            ctx.spawn_mesh_with_material(Vec3::new(0.0, 0.88, 0.0), Vec3::ONE, cyl, stalker_mat);

        // Ten (Right): Unpowered crimson suit:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(3.4, 0.88, 0.0),
            Vec3::ONE,
            cyl,
            Color::RED,
            0.30,
            0.40,
        );

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · Stationary Slate Match",
                format!(
                    "KL Salience {:.3} (Invisibly Matched!)",
                    still.kl_salience_01
                ),
                still.kl_salience_01,
            ),
            TelemetryMetric::gauge(
                "Sho · 6.5 m/s Sprint Shimmer",
                format!(
                    "Slew Lag {:.0}% · Salience {:.2}",
                    sprint.motion_shimmer_01 * 100.0,
                    sprint.kl_salience_01
                ),
                sprint.motion_shimmer_01,
            ),
            TelemetryMetric::gauge(
                "Ten · 0 W Busbar Power Loss",
                format!(
                    "Online = {} · Exposed Salience {:.2}",
                    unpowered.powered_online, unpowered.kl_salience_01
                ),
                unpowered.kl_salience_01,
            ),
        ];

        let mut fresh = ErgodicInformationCamouflage::default();
        for _ in 0..6 {
            let _ = fresh.step_camouflage(slate_bg, 4.0, 0.0, 120.0, 0.6);
        }
        (
            Self {
                suit: fresh,
                stalker_mat,
                stalker_entity,
                mode: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.mode = (self.mode + 1) % 3;
        let slate_bg = Vec3::new(0.18, 0.20, 0.25);
        let (ev, iridescence, pos_x, label) = match self.mode {
            1 => (
                self.suit.step_camouflage(slate_bg, 4.5, 7.0, 120.0, 0.15),
                0.92,
                0.85,
                "7.0 m/s Sprint -> High Phase-Lag Shimmer!",
            ),
            2 => {
                let mut r = self.suit.step_camouflage(slate_bg, 4.0, 0.0, 0.0, 0.8);
                for _ in 0..4 {
                    r = self.suit.step_camouflage(slate_bg, 4.0, 0.0, 0.0, 0.8);
                }
                (r, 0.0, 0.0, "0 W EMP -> Suit Reverts to Crimson!")
            }
            _ => {
                let mut r = self.suit.step_camouflage(slate_bg, 4.0, 0.0, 120.0, 0.8);
                for _ in 0..4 {
                    r = self.suit.step_camouflage(slate_bg, 4.0, 0.0, 120.0, 0.8);
                }
                (r, 0.08, 0.0, "0.0 m/s Powered -> Vanished into Slate!")
            }
        };
        let _ = ctx.assets.update_material(
            self.stalker_mat,
            RuntimeMaterialDesc {
                base_color: [ev.adapted_rgb.x, ev.adapted_rgb.y, ev.adapted_rgb.z, 1.0],
                metallic: 0.25,
                roughness: 0.22,
                thin_film_iridescence: iridescence,
                thin_film_thickness_nm: 480.0,
                ..RuntimeMaterialDesc::default()
            },
        );
        if let Some(tr) = ctx.world.transforms.get_mut(self.stalker_entity) {
            tr.position.x = pos_x;
        }
        ctx.play_sfx_3d(
            AudioClipId::ALERT_PULSE,
            Vec3::new(pos_x, 0.9, 0.0),
            Vec3::ZERO,
            -3.5,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Live Suit Camouflage",
            format!("{} (Salience {:.2})", label, ev.kl_salience_01),
            ev.kl_salience_01,
        );
    }
}

fn main() {
    run_primitive_demo::<CamouflageDemo>();
}
