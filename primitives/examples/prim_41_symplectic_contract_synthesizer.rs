#![forbid(unsafe_code)]
//! Primitive #41 (`DET-013 · TOOL-008`) — Multi-Archetype Game-Balance & Exploit Prover (`SymplecticContractSynthesizer`).

use monorok::prelude::*;
use monorok::{AudioClipId, PlayableVaultContract, SymplecticContractSynthesizer, VaultSolidBox};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct ContractSynthDemo {
    contract: PlayableVaultContract,
    barrier_wall: Entity,
    patched: bool,
}

impl PrimitiveDemo for ContractSynthDemo {
    const NUMBER: u32 = 41;
    const SLUG: &'static str = "prim_41_symplectic_contract_synthesizer";
    const TITLE: &'static str = "Multi-Archetype Game-Balance & Sequence-Break Prover";
    const RUST_SYMBOL: &'static str = "monorok::SymplecticContractSynthesizer";
    const SPEC_IDS: &'static str = "DET-013 · TOOL-008";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Toggle Vault Patch (1.3 m Cheesable Wall <-> 3.8 m Certified Wall) & Re-Prove!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.28, 16, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let contract = PlayableVaultContract {
            start_pos: Vec3::new(0.0, 0.0, 4.5),
            goal_pos: Vec3::new(0.0, 0.0, -4.5),
            goal_radius_m: 0.9,
            min_fair_clear_time_s: 2.0,
            max_fair_clear_time_s: 4.5,
            solids: vec![VaultSolidBox {
                min: Vec3::new(-3.2, 0.0, -0.5),
                max: Vec3::new(3.2, 1.3, 0.5),
                lethal_hazard: false,
            }],
        };

        let synth = SymplecticContractSynthesizer::default();
        let flawed = synth.verify_vault_contract(&contract, &ctx.job_pool);
        assert!(flawed.fair_solvable);
        assert!(flawed.sequence_break_detected);

        // Start pedestal, Goal relic, Central 1.3m flawed barrier, and glowing speedrunner exploit trail:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.15, 4.5),
            Vec3::new(1.2, 0.3, 1.2),
            box_mesh,
            Color::SKYBLUE,
            0.6,
            0.25,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.85, -4.5),
            Vec3::splat(1.8),
            sphere_mesh,
            Color::GOLD,
            0.95,
            0.15,
        );
        let barrier_wall = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.65, 0.0),
            Vec3::new(6.4, 1.3, 1.0),
            box_mesh,
            Color::DARKGRAY,
            0.15,
            0.62,
        );
        for &pt in &flawed.exploit_witness_path {
            let _ = ctx.spawn_pbr_prop(
                pt + Vec3::new(0.0, 0.35, 0.0),
                Vec3::splat(0.75),
                sphere_mesh,
                Color::ORANGE,
                0.85,
                0.20,
            );
        }

        let metrics = vec![
            TelemetryMetric::text(
                "Parallel Archetype Rollouts",
                format!(
                    "{} Timelines (Raider / Speedrunner / Ghost)",
                    flawed.rollouts_evaluated
                ),
            ),
            TelemetryMetric::text(
                "Methodical Raider Solvability",
                format!(
                    "PASS ({:.2} s Fair Detour)",
                    flawed.methodical_best_time_s.unwrap_or(0.0)
                ),
            ),
            TelemetryMetric::gauge(
                "Speedrunner Exploit Audit",
                format!(
                    "EXPLOIT FOUND! Ledge-Skip in {:.2} s (< 2.00 s)",
                    flawed.speedrunner_best_time_s.unwrap_or(0.0)
                ),
                1.0,
            ),
        ];

        (
            Self {
                contract,
                barrier_wall,
                patched: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.patched = !self.patched;
        let synth = SymplecticContractSynthesizer::default();
        if self.patched {
            self.contract.solids[0].max.y = 3.8;
            self.contract.min_fair_clear_time_s = 1.55;
            if let Some(tr) = ctx.world.transforms.get_mut(self.barrier_wall) {
                tr.scale.y = 3.8;
                tr.position.y = 1.9;
            }
            let rep = synth.verify_vault_contract(&self.contract, &ctx.job_pool);
            assert!(rep.fair_solvable && !rep.sequence_break_detected);
            ctx.play_sfx_2d(AudioClipId::CHIME_PING, -3.5);
            metrics[2] = TelemetryMetric::gauge(
                "Ketsu · Vault Patched (3.8 m Wall)",
                "CERTIFIED! 0 Sequence Breaks · Fair Solvable!",
                0.0,
            );
        } else {
            self.contract.solids[0].max.y = 1.3;
            self.contract.min_fair_clear_time_s = 2.0;
            if let Some(tr) = ctx.world.transforms.get_mut(self.barrier_wall) {
                tr.scale.y = 1.3;
                tr.position.y = 0.65;
            }
            let rep = synth.verify_vault_contract(&self.contract, &ctx.job_pool);
            ctx.play_sfx_2d(AudioClipId::ALERT_PULSE, -3.5);
            metrics[2] = TelemetryMetric::gauge(
                "Ketsu · Unpatched 1.3 m Wall",
                format!(
                    "EXPLOIT FOUND! Ledge-Skip in {:.2} s!",
                    rep.speedrunner_best_time_s.unwrap_or(0.0)
                ),
                1.0,
            );
        }
    }
}

fn main() {
    run_primitive_demo::<ContractSynthDemo>();
}
