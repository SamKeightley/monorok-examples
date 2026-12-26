#![forbid(unsafe_code)]
//! Primitive #50 (`AI-017`) — 2nd-Order Theory-of-Mind (`I-Know-You-Know`) Deception Planner (`TheoryOfMindDeceptionPlanner`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (East): Uncompromised sentinel steps softly (`2 m` noise < `4.5 m` player distance) -> `HoldSilentAmbush`!
//! - *Shō* (East Glass): Sentinel steps on glass (`14 m` audible radius) -> realizes player expects it at East arch!
//! - *Ten* (West Flank): Drops a glowing decoy beacon at the East arch while flanking `180°` around to the West arch!
//! - *Ketsu* (`[G]`): Toggles Silent Ambush <-> Glass-Crunch 2nd-Order Decoy + Orthogonal Flank!

use monorok::prelude::*;
use monorok::{AudioClipId, TacticalTomManeuver, TheoryOfMindDeceptionPlanner};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct TheoryOfMindDemo {
    stalker_entity: Entity,
    decoy_beacon: Entity,
    compromised: bool,
}

impl PrimitiveDemo for TheoryOfMindDemo {
    const NUMBER: u32 = 50;
    const SLUG: &'static str = "prim_50_theory_of_mind_deception_planner";
    const TITLE: &'static str = "2nd-Order Theory-of-Mind Feint & Flank Planner";
    const RUST_SYMBOL: &'static str = "monorok_ai::TheoryOfMindDeceptionPlanner";
    const SPEC_IDS: &'static str = "AI-017";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Toggle Acoustic Leak: Silent East Ambush <-> Drop East Decoy & 180° West Flank!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.38, 1.75, 20));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.30, 16, 20));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.34);

        let player_pos = Vec3::ZERO;
        let east = Vec3::new(4.2, 0.0, 0.0);
        let north = Vec3::new(0.0, 0.0, -4.2);
        let west = Vec3::new(-4.2, 0.0, 0.0);
        let portals = [east, north, west];

        let mut quiet_tom = TheoryOfMindDeceptionPlanner::new(player_pos);
        quiet_tom.record_self_emission(east, 2.0);
        let m_quiet = quiet_tom.plan_maneuver(east, &portals);
        assert!(matches!(
            m_quiet,
            TacticalTomManeuver::HoldSilentAmbush { .. }
        ));

        let mut leaked_tom = TheoryOfMindDeceptionPlanner::new(player_pos);
        leaked_tom.record_self_emission(east, 12.0);
        let m_flank = leaked_tom.plan_maneuver(east, &portals);
        let sep_deg = match m_flank {
            TacticalTomManeuver::ExecuteDeceptiveFlank {
                chosen_flank_portal,
                angular_separation_deg,
                ..
            } => {
                assert_eq!(chosen_flank_portal, west);
                angular_separation_deg
            }
            TacticalTomManeuver::HoldSilentAmbush { .. } => panic!("expected flank"),
        };

        // Three tactical doorway pillars (East, North, West):
        for p in portals {
            let _ = ctx.spawn_pbr_prop(
                Vec3::new(p.x, 1.15, p.z - 0.8),
                Vec3::new(0.45, 2.3, 0.45),
                cube,
                Color::DARKGRAY,
                0.35,
                0.55,
            );
        }

        let stalker_entity = ctx.spawn_pbr_prop(
            Vec3::new(4.2, 0.88, 0.0),
            Vec3::ONE,
            cyl,
            Color::SKYBLUE,
            0.70,
            0.26,
        );
        let decoy_beacon = ctx.spawn_pbr_prop(
            Vec3::new(4.2, 0.30, 0.4),
            Vec3::splat(0.25),
            sphere,
            Color::ORANGE,
            0.90,
            0.15,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Uncompromised Stealth",
                "HoldSilentAmbush @ East Door (0 Vocal Barks!)",
            ),
            TelemetryMetric::gauge(
                "Sho · 2nd-Order Self-Leak Model",
                format!(
                    "Glass Crunch (12m > 4.2m) -> Confidence {:.0}%",
                    leaked_tom.leak_confidence_01 * 100.0
                ),
                leaked_tom.leak_confidence_01,
            ),
            TelemetryMetric::gauge(
                "Ten · Counter-Expectation Flank",
                format!("East Decoy Planted · {:.0}° West Flank Selected!", sep_deg),
                (sep_deg / 180.0).clamp(0.0, 1.0),
            ),
        ];

        (
            Self {
                stalker_entity,
                decoy_beacon,
                compromised: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.compromised = !self.compromised;
        if self.compromised {
            if let Some(tr) = ctx.world.transforms.get_mut(self.decoy_beacon) {
                tr.scale = Vec3::splat(1.25);
            }
            if let Some(tr) = ctx.world.transforms.get_mut(self.stalker_entity) {
                tr.position = Vec3::new(-4.2, 0.88, 0.0);
            }
            ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
                Vec3::new(4.2, 0.05, 0.0),
                10.0,
                0.95,
            ));
            ctx.play_sfx_3d(
                AudioClipId::MODAL_GLASS,
                Vec3::new(4.2, 0.2, 0.0),
                Vec3::ZERO,
                -2.0,
            );
            metrics[2] = TelemetryMetric::gauge(
                "Ketsu · Deceptive Flank Executed!",
                "Decoy Active @ East (+4.2m) · Stalker Now @ West (-4.2m)!",
                1.0,
            );
        } else {
            if let Some(tr) = ctx.world.transforms.get_mut(self.decoy_beacon) {
                tr.scale = Vec3::splat(0.25);
            }
            if let Some(tr) = ctx.world.transforms.get_mut(self.stalker_entity) {
                tr.position = Vec3::new(4.2, 0.88, 0.0);
            }
            ctx.play_sfx_3d(
                AudioClipId::FOOTSTEP_STONE,
                Vec3::new(4.2, 0.1, 0.0),
                Vec3::ZERO,
                -5.0,
            );
            metrics[2] = TelemetryMetric::text(
                "Ketsu · Silent Ambush Restored",
                "Zero Audible Leak -> Holding Disciplined East Ambush",
            );
        }
    }
}

fn main() {
    run_primitive_demo::<TheoryOfMindDemo>();
}
