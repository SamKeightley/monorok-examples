#![forbid(unsafe_code)]
//! Primitive #58 (`ASTRO-005 · PHY-030`) — Vacuum Stefan–Boltzmann Radiator Wings & Heat-Sink Timer (`StefanBoltzmannRadiatorLoop`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Deployed): `180 m²` graphene radiator wings feathered edge-on to Sun (`0.02 cos`), stabilizing `2.2 MW` reactor `< 880 K`!
//! - *Shō* (Broadside Sun): Turning broadside at `0.35 AU` Mercury orbit adds solar megawatts into the coolant loop.
//! - *Ten* (Combat Retract): Retracting vulnerable wings slashes radiating area by `96.5%`, racing toward `1,180 K` SCRAM!
//! - *Ketsu* (`[G]`): Toggles Combat Wing Retraction (`Overheat SCRAM!`) <-> Full Wing Deployment (`T^4` Radiative Cool-Down)!

use monorok::prelude::*;
use monorok::{AudioClipId, StefanBoltzmannRadiatorLoop};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct RadiatorLoopDemo {
    loop_sim: StefanBoltzmannRadiatorLoop,
    left_wing: Entity,
    right_wing: Entity,
    wing_mat: u32,
}

impl PrimitiveDemo for RadiatorLoopDemo {
    const NUMBER: u32 = 58;
    const SLUG: &'static str = "prim_58_stefan_boltzmann_radiator_loop";
    const TITLE: &'static str = "Vacuum Stefan-Boltzmann T^4 Radiator Wings";
    const RUST_SYMBOL: &'static str = "monorok_core::StefanBoltzmannRadiatorLoop";
    const SPEC_IDS: &'static str = "ASTRO-005 · PHY-030";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Toggle Radiator Wings: Retract for Armor Protection (Heat Spikes!) <-> Deploy T^4 Cooling!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.65, 2.8, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.34);

        let mut dep = StefanBoltzmannRadiatorLoop::default();
        let mut ret = StefanBoltzmannRadiatorLoop {
            wings_deployed: false,
            ..StefanBoltzmannRadiatorLoop::default()
        };
        let mut r_dep = dep.step_thermal_loop(2.2e6, 1.0, 0.02, 35.0);
        let mut r_ret = ret.step_thermal_loop(2.2e6, 1.0, 0.02, 35.0);
        for _ in 0..40 {
            r_dep = dep.step_thermal_loop(2.2e6, 1.0, 0.02, 35.0);
            r_ret = ret.step_thermal_loop(2.2e6, 1.0, 0.02, 35.0);
        }
        assert!(!r_dep.reactor_scram_overheat && r_ret.reactor_scram_overheat);

        // Central fusion reactor spine + two deployable cherry-red radiator wings:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.4, 0.0),
            Vec3::ONE,
            cyl,
            Color::LIGHTGRAY,
            0.90,
            0.22,
        );
        let wing_mat = ctx.assets.register_material(RuntimeMaterialDesc {
            base_color: [0.92, 0.32, 0.12, 1.0],
            emissive: [1.8, 0.25, 0.04],
            metallic: 0.35,
            roughness: 0.28,
            ..RuntimeMaterialDesc::default()
        });
        let left_wing = ctx.spawn_mesh_with_material(
            Vec3::new(-2.4, 1.4, 0.0),
            Vec3::new(3.2, 1.15, 0.08),
            cube,
            wing_mat,
        );
        let right_wing = ctx.spawn_mesh_with_material(
            Vec3::new(2.4, 1.4, 0.0),
            Vec3::new(3.2, 1.15, 0.08),
            cube,
            wing_mat,
        );

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · Deployed 180 m² Wings",
                format!(
                    "{:.0} K Equilibrium · {:.2} MW Radiated",
                    r_dep.coolant_kelvin,
                    r_dep.radiated_watts * 1.0e-6
                ),
                (r_dep.coolant_kelvin / 1_200.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Sho · Draper Cherry-Red Glow",
                format!(
                    "Incandescence {:.0}% (> 798 K)",
                    r_dep.cherry_red_glow_01 * 100.0
                ),
                r_dep.cherry_red_glow_01,
            ),
            TelemetryMetric::gauge(
                "Ten · Retracted Combat Countdown",
                format!(
                    "{:.0} K -> Reactor SCRAM = {}!",
                    r_ret.coolant_kelvin, r_ret.reactor_scram_overheat
                ),
                1.0,
            ),
        ];

        (
            Self {
                loop_sim: dep,
                left_wing,
                right_wing,
                wing_mat,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.loop_sim.wings_deployed = !self.loop_sim.wings_deployed;
        let mut rep = self.loop_sim.step_thermal_loop(2.2e6, 1.0, 0.02, 5.0);
        for _ in 0..24 {
            rep = self.loop_sim.step_thermal_loop(2.2e6, 1.0, 0.02, 5.0);
        }
        let (wing_w, wing_x, em_scale) = if self.loop_sim.wings_deployed {
            (3.2, 2.4, 1.6)
        } else {
            (0.35, 0.85, 5.5)
        };
        if let Some(tr) = ctx.world.transforms.get_mut(self.left_wing) {
            tr.position.x = -wing_x;
            tr.scale.x = wing_w;
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.right_wing) {
            tr.position.x = wing_x;
            tr.scale.x = wing_w;
        }
        let _ = ctx.assets.update_material(
            self.wing_mat,
            RuntimeMaterialDesc {
                base_color: [0.95, 0.28, 0.10, 1.0],
                emissive: [em_scale, em_scale * 0.16, 0.03],
                metallic: 0.35,
                roughness: 0.25,
                ..RuntimeMaterialDesc::default()
            },
        );
        ctx.play_sfx_3d(
            AudioClipId::ALERT_PULSE,
            Vec3::new(0.0, 1.4, 0.0),
            Vec3::ZERO,
            -3.0,
        );
        metrics[0] = TelemetryMetric::gauge(
            "Ketsu · Live Thermal Bus",
            format!(
                "Deployed={} -> {:.0} K (SCRAM={})",
                self.loop_sim.wings_deployed, rep.coolant_kelvin, rep.reactor_scram_overheat
            ),
            (rep.coolant_kelvin / 1_250.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<RadiatorLoopDemo>();
}
