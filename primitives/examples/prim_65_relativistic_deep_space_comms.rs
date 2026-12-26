#![forbid(unsafe_code)]
//! Primitive #65 (`ASTRO-012 · NET-007`) — Light-Lag Deep-Space Command Queues & Tight-Beam Laser Comms (`RelativisticDeepSpaceComms`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): `1,550 nm` tight-beam optical laser (`0.025 mrad` divergence -> `0%` off-axis interception by enemy eavesdroppers!).
//! - *Shō* (Center): `75,000,000 km` Earth-to-Mars light-time packet in flight (`OWLT = 250.2 s`); probe runs local contingency until arrival!
//! - *Ten* (Right): `8 GHz` X-band wide-beam dish (`129 mrad` divergence -> easily intercepted by off-axis ships).
//! - *Ketsu* (`[G]`): Transmits a tight-beam fleet order & steps mission clock (`+120 s In-Flight` -> `+260 s Arrived!`)!

use monorok::prelude::*;
use monorok::{AudioClipId, ContingencyDoctrine, RelativisticDeepSpaceComms};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct DeepSpaceCommsDemo {
    comms: RelativisticDeepSpaceComms,
    clock_s: f64,
    photon_pulse: Entity,
    mars_probe: Entity,
}

const MARS_DIST_M: f64 = 7.5e10;

impl PrimitiveDemo for DeepSpaceCommsDemo {
    const NUMBER: u32 = 65;
    const SLUG: &'static str = "prim_65_relativistic_deep_space_comms";
    const TITLE: &'static str = "Relativistic Light-Lag Command & Tight-Beam Laser Comms";
    const RUST_SYMBOL: &'static str = "monorok_ai::RelativisticDeepSpaceComms";
    const SPEC_IDS: &'static str = "ASTRO-012 · NET-007";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Transmit Tight-Beam Order & Advance Deep-Space Clock (+90 s per press across 250 s OWLT)!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.48, 20, 26));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.45, 0.25, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.32);

        let mut comms = RelativisticDeepSpaceComms::default();
        let laser_link = comms.evaluate_link(MARS_DIST_M, 0.01, 2.5);
        let mut xband_comms = RelativisticDeepSpaceComms::default();
        xband_comms.wavelength_m = 0.0375;
        let xband = xband_comms.evaluate_link(MARS_DIST_M, 0.01, 2.5);

        assert!(laser_link.link_locked && !laser_link.interceptable_by_eavesdropper);
        assert!(xband.interceptable_by_eavesdropper);

        let _ = comms.transmit_order(
            1,
            ContingencyDoctrine::AutonomousPointDefense,
            0.0,
            MARS_DIST_M,
        );

        // Earth laser transceiver (-3.6m) -> in-flight photon packet -> Mars task-force probe (+3.6m):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.6, 1.25, 0.0),
            Vec3::splat(1.15),
            sphere,
            Color::SKYBLUE,
            0.25,
            0.28,
        );
        let photon_pulse = ctx.spawn_pbr_prop(
            Vec3::new(-3.2, 1.25, 0.0),
            Vec3::splat(0.42),
            sphere,
            Color::GOLD,
            0.95,
            0.10,
        );
        let mars_probe = ctx.spawn_pbr_prop(
            Vec3::new(3.6, 1.25, 0.0),
            Vec3::new(1.3, 1.3, 1.3),
            cyl,
            Color::ORANGE,
            0.88,
            0.22,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · 1,550 nm Tight-Beam Laser",
                format!(
                    "{:.3} mrad Half-Angle · Eavesdropper Intercept = {}",
                    laser_link.beam_half_angle_mrad, laser_link.interceptable_by_eavesdropper
                ),
            ),
            TelemetryMetric::gauge(
                "Sho · 75M km Light-Cone Transit",
                format!(
                    "t = 0.0 / {:.1} s OWLT · Probe: {:?}",
                    laser_link.one_way_light_time_s, comms.active_remote_doctrine
                ),
                0.02,
            ),
            TelemetryMetric::text(
                "Ten · 8 GHz X-Band Dish Contrast",
                format!(
                    "{:.1} mrad Wide Beam -> Intercepted = {}!",
                    xband.beam_half_angle_mrad, xband.interceptable_by_eavesdropper
                ),
            ),
        ];

        (
            Self {
                comms,
                clock_s: 0.0,
                photon_pulse,
                mars_probe,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.clock_s += 90.0;
        if self.clock_s > 320.0 {
            self.clock_s = 0.0;
            self.comms.active_remote_doctrine = ContingencyDoctrine::HoldOrbitSilent;
            let next_doc = ContingencyDoctrine::EvadeToShadowZone;
            let _ = self.comms.transmit_order(2, next_doc, 0.0, MARS_DIST_M);
        }
        let arrived = self.comms.step_receiver(self.clock_s);
        let frac = (self.clock_s / 250.17).clamp(0.0, 1.0) as f32;
        if let Some(tr) = ctx.world.transforms.get_mut(self.photon_pulse) {
            tr.position.x = -3.6 + frac * 7.2;
        }
        if !arrived.is_empty() {
            if let Some(tr) = ctx.world.transforms.get_mut(self.mars_probe) {
                tr.position.z = -0.85;
            }
            ctx.play_sfx_3d(
                AudioClipId::CHIME_PING,
                Vec3::new(3.6, 1.25, 0.0),
                Vec3::ZERO,
                -2.0,
            );
        } else {
            if let Some(tr) = ctx.world.transforms.get_mut(self.mars_probe) {
                tr.position.z = 0.0;
            }
            ctx.play_sfx_3d(
                AudioClipId::ALERT_PULSE,
                Vec3::new(-3.6 + frac * 7.2, 1.25, 0.0),
                Vec3::ZERO,
                -3.5,
            );
        }
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Deep-Space Mission Clock",
            format!(
                "t = {:.0} / 250 s · Remote Doctrine: {:?}",
                self.clock_s, self.comms.active_remote_doctrine
            ),
            frac,
        );
    }
}

fn main() {
    run_primitive_demo::<DeepSpaceCommsDemo>();
}
