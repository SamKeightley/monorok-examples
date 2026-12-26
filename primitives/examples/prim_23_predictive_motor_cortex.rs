#![forbid(unsafe_code)]
//! Primitive #23 (`ANIM-007 · PHY-013`) — Predictive Neuromuscular Balance & Gait Motor Cortex (`PredictiveMotorCortex`).

use monorok::physics::{BipedMotorState, MotorRigConfig, PredictiveMotorCortex};
use monorok::prelude::*;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct PredictiveMotorDemo;

impl PrimitiveDemo for PredictiveMotorDemo {
    const NUMBER: u32 = 23;
    const SLUG: &'static str = "prim_23_predictive_motor_cortex";
    const TITLE: &'static str = "Predictive Neuromuscular Balance & Gait Motor Cortex";
    const RUST_SYMBOL: &'static str = "monorok_physics::PredictiveMotorCortex";
    const SPEC_IDS: &'static str = "ANIM-007 · PHY-013";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.32, 1.4, 24));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.28, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let cortex = PredictiveMotorCortex::default();
        let rig_healthy = MotorRigConfig::default();
        let desired_vel = Vec3::new(0.0, 0.0, -4.2);

        // 1. Concrete (mu = 0.74) vs Fresh Snow (mu = 0.14): MPC shortens stride & widens stance on snow!
        let cmd_concrete = cortex.solve_mpc_step(
            &rig_healthy,
            &BipedMotorState {
                surface_friction_mu: PhysicalSubstance::REINFORCED_CONCRETE.dry_friction_coeff,
                ..BipedMotorState::default()
            },
            desired_vel,
            &ctx.job_pool,
        );
        let cmd_snow = cortex.solve_mpc_step(
            &rig_healthy,
            &BipedMotorState {
                surface_friction_mu: PhysicalSubstance::FRESH_SNOW.dry_friction_coeff,
                ..BipedMotorState::default()
            },
            desired_vel,
            &ctx.job_pool,
        );
        assert!(cmd_snow.optimal_stride_length_m < cmd_concrete.optimal_stride_length_m);

        // 2. Heavy 28 kg right-hand payload + wounded left knee (health = 0.22) -> contra-lateral lean + limp!
        let rig_injured = MotorRigConfig {
            left_leg_health: 0.22,
            ..MotorRigConfig::default()
        };
        let cmd_loaded = cortex.solve_mpc_step(
            &rig_injured,
            &BipedMotorState {
                carried_payload_offset: Vec3::new(0.45, 0.1, 0.0),
                carried_payload_mass_kg: 28.0,
                ..BipedMotorState::default()
            },
            desired_vel,
            &ctx.job_pool,
        );
        assert!(cmd_loaded.target_spine_lean_rad[0] < -0.05);
        assert!(cmd_loaded.healthy_leg_weight_bias > 0.65);

        // Visualize the 3 biped rigs (Concrete, Snow, Loaded/Injured):
        for (x, tilt, color) in [
            (-2.6_f32, 0.0_f32, Color::GOLD),
            (0.0, 0.0, Color::RAYWHITE),
            (2.6, cmd_loaded.target_spine_lean_rad[0], Color::ORANGE),
        ] {
            let torso =
                ctx.spawn_pbr_prop(Vec3::new(x, 0.95, 0.0), Vec3::ONE, cyl, color, 0.5, 0.35);
            if let Some(tr) = ctx.world.transforms.get_mut(torso) {
                tr.rotation = Quat::from_axis_angle(Vec3::Z, tilt);
            }
            let _ = ctx.spawn_pbr_prop(Vec3::new(x, 1.9, 0.0), Vec3::ONE, sphere, color, 0.5, 0.35);
        }

        let metrics = vec![
            TelemetryMetric::text(
                "Concrete vs Snow Stride",
                format!(
                    "{:.2} m (mu=0.74) -> {:.2} m (mu=0.14)",
                    cmd_concrete.optimal_stride_length_m, cmd_snow.optimal_stride_length_m
                ),
            ),
            TelemetryMetric::text(
                "28 kg Right-Hand Payload Lean",
                format!(
                    "{:.1} deg contra-lateral spine lean",
                    cmd_loaded.target_spine_lean_rad[0].to_degrees()
                ),
            ),
            TelemetryMetric::text(
                "Wounded Left Leg Weight Shift",
                format!(
                    "{:.0}% duty shifted onto healthy leg",
                    cmd_loaded.healthy_leg_weight_bias * 100.0
                ),
            ),
            TelemetryMetric::gauge(
                "Pre-Baked Mocap Clips Used",
                "0 clips (real-time LIPM MPC)",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<PredictiveMotorDemo>();
}
