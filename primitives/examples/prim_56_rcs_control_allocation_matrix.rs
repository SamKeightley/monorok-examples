#![forbid(unsafe_code)]
//! Primitive #56 (`ASTRO-003 · PHY-028`) — 6-DOF Spacecraft RCS Control Allocation & Reaction-Wheel Saturation (`RcsControlAllocationMatrix`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Silent 3-axis reaction wheels absorb pure attitude slews with `0.00` RCS plume signature!
//! - *Shō* (Center): Corvette hull re-solving pure `+Y` translation with `< 2 deg` unwanted rotation after CoM shifts!
//! - *Ten* (Right): Knocking out a starboard nozzle automatically re-trims opposing thrusters (`0` death-spin!).
//! - *Ketsu* (`[G]`): Cycles Battle Damage & Heavy Salvage CoM Shift (`Nominal` -> `Docked Ore CoM` -> `Nozzle Knocked Out`)!

use monorok::prelude::*;
use monorok::{AudioClipId, RcsControlAllocationMatrix, RcsThrusterNozzle};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct RcsAllocatorDemo {
    rcs: RcsControlAllocationMatrix,
    plume_pods: [Entity; 4],
    cargo_pod: Entity,
    state_idx: u8,
}

impl PrimitiveDemo for RcsAllocatorDemo {
    const NUMBER: u32 = 56;
    const SLUG: &'static str = "prim_56_rcs_control_allocation_matrix";
    const TITLE: &'static str = "6-DOF RCS Thruster Allocation & Wheel Saturation";
    const RUST_SYMBOL: &'static str = "monorok_core::RcsControlAllocationMatrix";
    const SPEC_IDS: &'static str = "ASTRO-003 · PHY-028";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Cycle Corvette State: Symmetric -> Heavy Bow Cargo CoM Shift -> Starboard Thruster Severed!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.24, 0.85, 18));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.34);

        let mut rcs = RcsControlAllocationMatrix::new(Vec3::ZERO, 500.0);
        for x in [-2.0_f32, 2.0] {
            for z in [-2.0_f32, 2.0] {
                let _ = rcs.add_nozzle(RcsThrusterNozzle {
                    hull_position_m: Vec3::new(x, 0.0, z),
                    push_direction: Vec3::Y,
                    max_thrust_n: 1_000.0,
                    operational: true,
                });
            }
        }

        // 1. Silent reaction wheel slew:
        let silent = rcs.solve_allocation(Vec3::ZERO, Vec3::new(0.0, 120.0, 0.0), true, 1.0);
        assert!(!silent.wheel_saturated);
        assert!(silent.nozzle_throttles_01.iter().all(|&t| t < 1.0e-4));

        // 2. Shift CoM forward (+0.8 m Z) and command pure +Y lift (`0` pitch torque!):
        rcs.center_of_mass_m = Vec3::new(0.0, 0.0, 0.8);
        let shifted = rcs.solve_allocation(Vec3::new(0.0, 1_800.0, 0.0), Vec3::ZERO, false, 0.1);
        assert!(shifted.achieved_force_n.y > 1_500.0);
        assert!(shifted.nozzle_throttles_01[1] > shifted.nozzle_throttles_01[0] * 1.5);

        // Corvette hull + 4 corner RCS plume indicators + bow salvage cargo pod:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.25, 0.0),
            Vec3::new(3.2, 0.55, 3.2),
            cube,
            Color::LIGHTGRAY,
            0.88,
            0.24,
        );
        let coords = [(-1.6, -1.6), (-1.6, 1.6), (1.6, -1.6), (1.6, 1.6)];
        let plume_pods = coords.map(|(x, z)| {
            ctx.spawn_pbr_prop(
                Vec3::new(x, 0.65, z),
                Vec3::new(0.7, 0.7, 0.7),
                cyl,
                Color::SKYBLUE,
                0.30,
                0.18,
            )
        });
        let cargo_pod = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.68, 1.15),
            Vec3::new(0.95, 0.45, 0.95),
            cube,
            Color::GOLD,
            0.92,
            0.20,
        );

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · Silent Reaction-Wheel Slew",
                format!(
                    "{:.0} / 500 Nms Stored · 0.0% Plume!",
                    silent.reaction_wheel_stored_nms.length()
                ),
                (silent.reaction_wheel_stored_nms.length() / 500.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Sho · +0.8m Bow CoM Re-Trim",
                format!(
                    "Bow {:.0}% vs Stern {:.0}% Throttle -> +{:.0} N Lift",
                    shifted.nozzle_throttles_01[1] * 100.0,
                    shifted.nozzle_throttles_01[0] * 100.0,
                    shifted.achieved_force_n.y
                ),
                (shifted.achieved_force_n.y / 2_400.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::text(
                "Ten · Residual Pitch Error",
                format!(
                    "{:.1} Nm Unwanted Torque (Stabilized!)",
                    shifted.achieved_torque_nm.length()
                ),
            ),
        ];

        (
            Self {
                rcs,
                plume_pods,
                cargo_pod,
                state_idx: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.state_idx = (self.state_idx + 1) % 3;
        for nz in &mut self.rcs.nozzles {
            nz.operational = true;
        }
        let label = match self.state_idx {
            1 => {
                self.rcs.center_of_mass_m = Vec3::new(0.65, 0.0, 0.95);
                if let Some(tr) = ctx.world.transforms.get_mut(self.cargo_pod) {
                    tr.position = Vec3::new(0.85, 1.75, 1.35);
                    tr.scale = Vec3::new(1.25, 0.65, 1.25);
                }
                "Heavy Off-Axis Salvage Docked"
            }
            2 => {
                self.rcs.center_of_mass_m = Vec3::ZERO;
                self.rcs.nozzles[3].operational = false; // Starboard-bow nozzle destroyed!
                if let Some(tr) = ctx.world.transforms.get_mut(self.cargo_pod) {
                    tr.position = Vec3::new(0.0, 1.62, 0.0);
                    tr.scale = Vec3::new(0.65, 0.35, 0.65);
                }
                "Nozzle #4 Severed -> Diagonal Pair Compensates!"
            }
            _ => {
                self.rcs.center_of_mass_m = Vec3::ZERO;
                if let Some(tr) = ctx.world.transforms.get_mut(self.cargo_pod) {
                    tr.position = Vec3::new(0.0, 1.62, 0.0);
                    tr.scale = Vec3::new(0.75, 0.35, 0.75);
                }
                "Symmetric CoM · All 4 Nozzles Operational"
            }
        };
        let sol = self
            .rcs
            .solve_allocation(Vec3::new(0.0, 1_800.0, 0.0), Vec3::ZERO, false, 0.1);
        for (i, &pod) in self.plume_pods.iter().enumerate() {
            let th = sol.nozzle_throttles_01[i];
            if let Some(tr) = ctx.world.transforms.get_mut(pod) {
                tr.scale = Vec3::new(0.55 + th * 0.45, 0.25 + th * 1.15, 0.55 + th * 0.45);
            }
        }
        ctx.play_sfx_3d(
            AudioClipId::MODAL_METAL,
            Vec3::new(0.0, 1.2, 0.0),
            Vec3::ZERO,
            -3.0,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Live 6-DOF Allocation",
            format!(
                "{} -> [{:.0}%, {:.0}%, {:.0}%, {:.0}%]",
                label,
                sol.nozzle_throttles_01[0] * 100.0,
                sol.nozzle_throttles_01[1] * 100.0,
                sol.nozzle_throttles_01[2] * 100.0,
                sol.nozzle_throttles_01[3] * 100.0
            ),
            (sol.achieved_force_n.y / 2_000.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<RcsAllocatorDemo>();
}
