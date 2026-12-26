#![forbid(unsafe_code)]
//! Primitive #07 (`RES-003`) — Self-Healing ACID Tick Micro-Transactions (`TransactionalTickSandbox`).

use monorok::prelude::*;
use monorok::{FaultDomainId, TransactionalTickSandbox, MAX_INCIDENT_CAPSULE_BYTES};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct TransactionalSandboxDemo;

impl PrimitiveDemo for TransactionalSandboxDemo {
    const NUMBER: u32 = 7;
    const SLUG: &'static str = "prim_07_transactional_tick_sandbox";
    const TITLE: &'static str = "Self-Healing ACID Tick Micro-Transactions";
    const RUST_SYMBOL: &'static str = "monorok::TransactionalTickSandbox";
    const SPEC_IDS: &'static str = "RES-003";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 14.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.48, 20, 32));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let hero = ctx.spawn_pbr_prop(
            Vec3::new(-1.5, 0.8, 0.0),
            Vec3::ONE,
            sphere,
            Color::GOLD,
            0.85,
            0.18,
        );
        let _ = ctx.physics_mut();
        let mut phys = ctx.physics().unwrap().fork_lightweight();

        let core_domain = FaultDomainId(1);
        let buggy_mod_domain = FaultDomainId(99);
        let mut sandbox = TransactionalTickSandbox::new(500.0);

        let mut core_step = |w: &mut World, _p: &mut PhysicsWorld, dt: f32| -> Result<(), String> {
            let t = w.tick;
            if let Some(tr) = w.transforms.get_mut_tracked(hero, t) {
                tr.position.x += 6.0 * dt;
            }
            Ok(())
        };
        let mut nan_mod_step =
            |w: &mut World, _p: &mut PhysicsWorld, _dt: f32| -> Result<(), String> {
                let t = w.tick;
                if let Some(tr) = w.transforms.get_mut_tracked(hero, t) {
                    // Simulate a divide-by-zero NaN bug in an external mod script:
                    tr.position.y = f32::NAN;
                }
                Ok(())
            };

        let report = sandbox.execute_acid_tick(
            &mut ctx.world,
            &mut phys,
            1.0 / 60.0,
            &mut [
                (core_domain, &mut core_step),
                (buggy_mod_domain, &mut nan_mod_step),
            ],
        );

        assert!(report.rolled_back_and_healed);
        assert!(sandbox.is_quarantined(buggy_mod_domain));
        assert!(!sandbox.is_quarantined(core_domain));
        let healed_pos = ctx.position(hero);
        assert!(healed_pos.x.is_finite() && healed_pos.y.is_finite());
        let capsule_len = report.incidents[0].mrkflight_capsule.len();
        assert!(capsule_len <= MAX_INCIDENT_CAPSULE_BYTES);

        let metrics = vec![
            TelemetryMetric::text(
                "Injected Fault",
                "FaultDomainId(99) wrote f32::NAN to hero.y",
            ),
            TelemetryMetric::text(
                "ACID Recovery",
                "Rolled back T->T-1, quarantined #99, re-committed T",
            ),
            TelemetryMetric::text(
                "Healed Hero Pose",
                format!(
                    "({:.2}, {:.2}, {:.2}) m (finite!)",
                    healed_pos.x, healed_pos.y, healed_pos.z
                ),
            ),
            TelemetryMetric::gauge(
                "Forensic Incident Capsule",
                format!("{} B / 128 KiB max", capsule_len),
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<TransactionalSandboxDemo>();
}
