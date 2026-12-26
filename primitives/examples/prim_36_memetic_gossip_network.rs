#![forbid(unsafe_code)]
//! Primitive #36 (`AI-012`) — Non-Telepathic Epistemic Rumor, Radio & Deception Network (`MemeticGossipNetwork`).

use monorok::prelude::*;
use monorok::{AudioClipId, GossipLinkMedium, MemeticGossipNetwork};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct GossipDemo {
    net: MemeticGossipNetwork,
    captain_entity: Entity,
    spoofed_active: bool,
}

impl PrimitiveDemo for GossipDemo {
    const NUMBER: u32 = 36;
    const SLUG: &'static str = "prim_36_memetic_gossip_network";
    const TITLE: &'static str = "Non-Telepathic Epistemic Rumor, Radio & Deception Network";
    const RUST_SYMBOL: &'static str = "monorok_ai::MemeticGossipNetwork";
    const SPEC_IDS: &'static str = "AI-012";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Broadcast Spoofed 450 MHz Radio Order -> March Squad Captain to Decoy!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.42, 20, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let mut net = MemeticGossipNetwork::new(3.5);
        let player_id = 1u64;
        net.set_agent_position(1, Vec3::new(-3.2, 0.0, 0.0)); // Scout
        net.set_agent_position(2, Vec3::new(-1.0, 0.0, 0.0)); // Relay guard
        net.set_agent_position(3, Vec3::new(1.6, 0.0, 0.0)); // UHF Captain
        net.set_agent_position(4, Vec3::new(4.2, 0.0, -1.8)); // Sealed Faraday-bunker sentry

        net.add_bidirectional_edge(
            1,
            2,
            GossipLinkMedium::VoiceEarshot {
                max_range_m: 10.0,
                door_sealed: false,
            },
        );
        net.add_bidirectional_edge(
            2,
            3,
            GossipLinkMedium::UhfSquadRadio {
                snr_db: 15.0,
                jammed: false,
            },
        );
        net.add_bidirectional_edge(
            2,
            4,
            GossipLinkMedium::UhfSquadRadio {
                snr_db: -9.0, // Blocked by 8 mm steel bulkhead!
                jammed: false,
            },
        );

        net.observe_firsthand(1, player_id, Vec3::new(-3.2, 0.0, 2.2), 10.0);
        let _ = net.step_gossip_round();
        let _ = net.step_gossip_round();
        assert!(net.agent_belief(4, player_id).is_none());
        let b3 = net.agent_belief(3, player_id).unwrap();
        assert_eq!(b3.hop_count, 2);

        // Scout (-3.2), Relay (-1.0), UHF Captain (1.6), and Steel Faraday Bunker (4.2):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.2, 0.85, 0.0),
            Vec3::ONE,
            sphere_mesh,
            Color::GOLD,
            0.85,
            0.22,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-1.0, 0.85, 0.0),
            Vec3::ONE,
            sphere_mesh,
            Color::ORANGE,
            0.85,
            0.22,
        );
        let captain_entity = ctx.spawn_pbr_prop(
            Vec3::new(1.6, 0.85, 0.0),
            Vec3::splat(1.25),
            sphere_mesh,
            Color::SKYBLUE,
            0.90,
            0.18,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(4.2, 0.9, -1.8),
            Vec3::new(1.8, 1.8, 1.8),
            box_mesh,
            Color::DARKGRAY,
            0.92,
            0.28,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Faraday Bunker Guard #4",
                "0 Leaks (-9 dB SNR Steel Cage)",
            ),
            TelemetryMetric::gauge(
                "Sho · 2-Hop Hearsay Uncertainty",
                format!("Radius +/- {:.1} m (Hop #2)", b3.uncertainty_radius_m),
                (b3.uncertainty_radius_m / 8.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::text(
                "Ten · UHF Radio Channel",
                "Active (15.0 dB SNR · Unspoofed)",
            ),
        ];

        (
            Self {
                net,
                captain_entity,
                spoofed_active: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.spoofed_active = !self.spoofed_active;
        if self.spoofed_active {
            let decoy = Vec3::new(3.6, 0.85, 2.4);
            let n = self.net.inject_spoofed_radio_decoy(
                1,
                decoy,
                25.0,
                &[(2, 16.0), (3, 15.0), (4, -9.0)],
            );
            if let Some(tr) = ctx.world.transforms.get_mut(self.captain_entity) {
                tr.position = decoy;
            }
            ctx.play_sfx_3d(AudioClipId::ALERT_PULSE, decoy, Vec3::ZERO, -3.5);
            metrics[2] = TelemetryMetric::gauge(
                "Ketsu · Spoofed Radio Injected!",
                format!("{n} Guards Lured to Decoy (3.6, 2.4) m!"),
                1.0,
            );
        } else {
            if let Some(tr) = ctx.world.transforms.get_mut(self.captain_entity) {
                tr.position = Vec3::new(1.6, 0.85, 0.0);
            }
            ctx.play_sfx_2d(AudioClipId::CHIME_PING, -4.5);
            metrics[2] = TelemetryMetric::text(
                "Ketsu · Patrol Reset",
                "Captain Returned to Post (1.6, 0.0) m",
            );
        }
    }
}

fn main() {
    run_primitive_demo::<GossipDemo>();
}
