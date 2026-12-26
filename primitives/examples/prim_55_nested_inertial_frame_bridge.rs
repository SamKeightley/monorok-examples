#![forbid(unsafe_code)]
//! Primitive #55 (`ASTRO-002 · PHY-027`) — Nested Inertial / Rotating Reference-Frame Bridge (`NestedInertialFrameBridge`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): `0-g` inertial hub at `1.0 AU` (`f64` millimetre precision with zero `f32` jitter!).
//! - *Shō* (Center): `3.0 RPM` (`100 m` radius) spin-ring deck generating `1.00 g` centrifugal gravity + Coriolis curve!
//! - *Ten* (Right): `+20 m/s²` evasive thruster burn lurching loose cabin crates `-20 m/s²` aft!
//! - *Ketsu* (`[G]`): Cycles Habitat Frame (`3 RPM Spin-Ring Throw` -> `+20 m/s² Helm Burn Lurch` -> `0-g Free-Float`)!

use monorok::prelude::*;
use monorok::{AudioClipId, NestedInertialFrameBridge};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct NestedFrameDemo {
    bridge: NestedInertialFrameBridge,
    thrown_ball: Entity,
    cargo_crate: Entity,
    mode: u8,
}

impl PrimitiveDemo for NestedFrameDemo {
    const NUMBER: u32 = 55;
    const SLUG: &'static str = "prim_55_nested_inertial_frame_bridge";
    const TITLE: &'static str = "Nested f64/f32 Inertial & Spin-Gravity Coriolis Bridge";
    const RUST_SYMBOL: &'static str = "monorok_core::NestedInertialFrameBridge";
    const SPEC_IDS: &'static str = "ASTRO-002 · PHY-027";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Cycle Ship Frame: 3 RPM Spin-Gravity Coriolis Throw -> 2g Evasive Burn Lurch -> 0-g Hub!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.36, 18, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.32);

        let bridge = NestedInertialFrameBridge {
            angular_velocity_rad_s: Vec3::new(0.0, 0.0, 0.313_155),
            ..NestedInertialFrameBridge::default()
        };
        let b0 = bridge.local_to_barycentric_m(Vec3::ZERO);
        let b1 = bridge.local_to_barycentric_m(Vec3::new(0.002, 0.0, 0.0));
        assert!(((b1[0] - b0[0]) - 0.002).abs() < 1.0e-4);

        let stand = bridge.evaluate_interior_pseudoforces(Vec3::new(0.0, -100.0, 0.0), Vec3::ZERO);
        let throw_up = bridge
            .evaluate_interior_pseudoforces(Vec3::new(0.0, -100.0, 0.0), Vec3::new(0.0, 10.0, 0.0));
        assert!((stand.effective_g_load - 1.0).abs() < 0.02);
        assert!(throw_up.coriolis_accel_m_s2.x.abs() > 6.0);

        // Ki (Left): Zero-g central docking hub marker:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.4, 1.4, 0.0),
            Vec3::splat(0.95),
            sphere,
            Color::LIGHTGRAY,
            0.85,
            0.22,
        );

        // Sho (Center): Spin-ring curved Coriolis test ball:
        let thrown_ball = ctx.spawn_pbr_prop(
            Vec3::new(0.65, 1.35, 0.0),
            Vec3::ONE,
            sphere,
            Color::GOLD,
            0.94,
            0.14,
        );

        // Ten (Right): Unsecured deck cargo crate:
        let cargo_crate = ctx.spawn_pbr_prop(
            Vec3::new(3.2, 0.48, 0.0),
            Vec3::new(0.95, 0.95, 0.95),
            cube,
            Color::ORANGE,
            0.35,
            0.48,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · 1.0 AU f64->f32 Cabin Bridge",
                "2.000 mm Precision Preserved @ 149.6M km!",
            ),
            TelemetryMetric::gauge(
                "Sho · 3 RPM Spin-Ring (R = 100m)",
                format!(
                    "{:.2} g Deck · {:.2} m/s² Coriolis Curve!",
                    stand.effective_g_load,
                    throw_up.coriolis_accel_m_s2.x.abs()
                ),
                (stand.effective_g_load / 2.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::text(
                "Ten · Helm Burn Deck Coupling",
                "-a_ship Inertial Lurch Ready on Unbolted Cargo",
            ),
        ];

        (
            Self {
                bridge,
                thrown_ball,
                cargo_crate,
                mode: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.mode = (self.mode + 1) % 3;
        let (omega_z, thrust_x, ball_pos, crate_pos, label) = match self.mode {
            1 => (
                0.313_155,
                19.6,
                Vec3::new(-1.1, 1.15, 0.0),
                Vec3::new(1.85, 0.48, 0.0),
                "+2g Helm Burn -> Cargo Lurches Aft!",
            ),
            2 => (
                0.0,
                0.0,
                Vec3::new(0.0, 2.25, 0.0),
                Vec3::new(3.2, 1.65, 0.0),
                "0 RPM Hub -> Weightless 0.00 g Free-Float!",
            ),
            _ => (
                0.313_155,
                0.0,
                Vec3::new(0.85, 1.35, 0.0),
                Vec3::new(3.2, 0.48, 0.0),
                "3 RPM Spin Ring -> 1.00 g + Spinward Coriolis!",
            ),
        };
        self.bridge.angular_velocity_rad_s = Vec3::new(0.0, 0.0, omega_z);
        self.bridge.ship_thrust_accel_local_m_s2 = Vec3::new(thrust_x, 0.0, 0.0);
        let rep = self
            .bridge
            .evaluate_interior_pseudoforces(Vec3::new(0.0, -100.0, 0.0), Vec3::new(0.0, 8.0, 0.0));
        if let Some(tr) = ctx.world.transforms.get_mut(self.thrown_ball) {
            tr.position = ball_pos;
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.cargo_crate) {
            tr.position = crate_pos;
        }
        ctx.play_sfx_3d(AudioClipId::MODAL_METAL, crate_pos, Vec3::ZERO, -3.0);
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Live Cabin Pseudoforces",
            format!("{} ({:.2} g)", label, rep.effective_g_load),
            (rep.effective_g_load / 2.5).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<NestedFrameDemo>();
}
