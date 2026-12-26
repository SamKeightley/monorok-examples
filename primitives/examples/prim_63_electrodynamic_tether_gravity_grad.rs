#![forbid(unsafe_code)]
//! Primitive #63 (`ASTRO-010 · PHY-033`) — Gravity-Gradient Tidal Torque & Electrodynamic Tethers (`ElectrodynamicTetherGravityGrad`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Roche Limit): Icy rubble-pile moon (`600 kg/m³`) inside `d_Roche` disintegrates under tidal tension!
//! - *Shō* (Generator Mode `0 V`): `5 km` LEO tether sweeps geomagnetic `B` to harvest `> 30 kW` power (drag mode).
//! - *Ten* (Reboost Mode `-2,500 V`): Solar-pumped current reverses `I x B` into propellantless **prograde orbital climb**!
//! - *Ketsu* (`[G]`): Flips Skyhook Busbar (`+31 kW Power Harvest` <-> `-2,500 V Propellantless Prograde Reboost`)!

use monorok::prelude::*;
use monorok::{AudioClipId, ElectrodynamicTetherGravityGrad};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct TetherDemo {
    tether: ElectrodynamicTetherGravityGrad,
    tip_pod: Entity,
    cable_rod: Entity,
    boost_mode: bool,
}

impl PrimitiveDemo for TetherDemo {
    const NUMBER: u32 = 63;
    const SLUG: &'static str = "prim_63_electrodynamic_tether_gravity_grad";
    const TITLE: &'static str = "Electrodynamic I x B Skyhook & Roche Tidal Torque";
    const RUST_SYMBOL: &'static str = "monorok_core::ElectrodynamicTetherGravityGrad";
    const SPEC_IDS: &'static str = "ASTRO-010 · PHY-033";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Flip 5 km Skyhook Busbar: Passive +31 kW Generator <-> Propellantless Prograde Boost!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.08, 2.8, 16));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.45, 18, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.34);

        let tether = ElectrodynamicTetherGravityGrad::default();
        let r_leo = 6_771_000.0_f32;
        let v_orb = Vec3::new(7_660.0, 0.0, 0.0);
        let b_eq = Vec3::new(0.0, 0.0, -3.1e-5);

        let gen = tether.evaluate_tether_state(r_leo, 600.0, v_orb, b_eq, 0.0);
        let boost = tether.evaluate_tether_state(r_leo, 5_500.0, v_orb, b_eq, -2_500.0);

        assert!(gen.inside_roche_disintegration && gen.electrical_power_watts > 20_000.0);
        assert!(gen.lorentz_thrust_force_n.x < 0.0 && boost.lorentz_thrust_force_n.x > 3.0);

        // Lower anchor + radial 5km miniature cable + upper counterweight pod:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.55, 0.0),
            Vec3::splat(1.1),
            sphere,
            Color::LIGHTGRAY,
            0.88,
            0.24,
        );
        let cable_rod = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.95, 0.0),
            Vec3::ONE,
            cyl,
            Color::GOLD,
            0.96,
            0.14,
        );
        let tip_pod = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 3.35, 0.0),
            Vec3::splat(0.85),
            sphere,
            Color::ORANGE,
            0.90,
            0.20,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Roche Limit & Tidal Tension",
                format!(
                    "d_Roche {:.0} km · Cable Tension {:.1} N",
                    gen.roche_limit_radius_m * 0.001,
                    gen.tidal_tension_newtons
                ),
            ),
            TelemetryMetric::gauge(
                "Sho · Passive EMF Generator (0 V)",
                format!(
                    "+{:.0} V EMF -> +{:.1} kW Harvest ({:.1} N Drag)",
                    gen.motional_emf_volts,
                    gen.electrical_power_watts * 0.001,
                    gen.lorentz_thrust_force_n.x
                ),
                (gen.electrical_power_watts / 45_000.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · -2,500 V Propellantless Boost",
                format!(
                    "+{:.2} N Prograde Climb (0 kg Propellant!)",
                    boost.lorentz_thrust_force_n.x
                ),
                (boost.lorentz_thrust_force_n.x / 8.0).clamp(0.0, 1.0),
            ),
        ];

        (
            Self {
                tether,
                tip_pod,
                cable_rod,
                boost_mode: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.boost_mode = !self.boost_mode;
        let pump_v = if self.boost_mode { -2_500.0 } else { 0.0 };
        let rep = self.tether.evaluate_tether_state(
            6_771_000.0,
            5_500.0,
            Vec3::new(7_660.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -3.1e-5),
            pump_v,
        );
        let shift_x = if self.boost_mode { 0.85 } else { -0.45 };
        if let Some(tr) = ctx.world.transforms.get_mut(self.tip_pod) {
            tr.position.x = shift_x;
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.cable_rod) {
            tr.position.x = shift_x * 0.5;
        }
        ctx.play_sfx_3d(
            AudioClipId::CHIME_PING,
            Vec3::new(shift_x, 2.0, 0.0),
            Vec3::ZERO,
            -2.5,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Live Skyhook Polarity",
            format!(
                "Pump {:.0} V -> Fx = {:+.2} N · P = {:+.1} kW",
                pump_v,
                rep.lorentz_thrust_force_n.x,
                rep.electrical_power_watts * 0.001
            ),
            if self.boost_mode { 0.92 } else { 0.65 },
        );
    }
}

fn main() {
    run_primitive_demo::<TetherDemo>();
}
