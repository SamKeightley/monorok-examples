#![forbid(unsafe_code)]
//! Primitive #34 (`DET-012 · REN-H18`) — Configurable Finite-`c` Lightcone Relativity (`CausalLightconeRelativity`).

use monorok::prelude::*;
use monorok::{AudioClipId, CausalLightconeRelativity, WorldlineEvent};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct RelativityDemo {
    c_modes: [f32; 3],
    mode_idx: usize,
    true_orb: Entity,
    retarded_ghost: Entity,
    time_s: f32,
    history: Vec<WorldlineEvent>,
}

impl PrimitiveDemo for RelativityDemo {
    const NUMBER: u32 = 34;
    const SLUG: &'static str = "prim_34_causal_lightcone_relativity";
    const TITLE: &'static str = "Configurable Finite-c Retarded Lightcone & Doppler Relativity";
    const RUST_SYMBOL: &'static str = "monorok_core::CausalLightconeRelativity";
    const SPEC_IDS: &'static str = "DET-012 · REN-H18";
    const INTERACTION_HINT: Option<&'static str> = Some(
        "[G / Enter] Cycle Speed of Light c_eff: 16 m/s (Ultra-Relativistic) -> 32 m/s -> 120 m/s!",
    );

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let sphere_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.48, 24, 32));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let rel = CausalLightconeRelativity::new(20.0);
        let mut hist = Vec::new();
        for step in 0..=40 {
            let t = (step as f32) * 0.05;
            rel.push_worldline_sample(
                &mut hist,
                t,
                Vec3::new(-24.0 + 12.0 * t, 1.2, 0.0),
                Vec3::new(12.0, 0.0, 0.0),
            );
        }
        let obs = rel
            .evaluate_past_lightcone(&hist, 1.0, Vec3::new(0.0, 1.2, 0.0), Vec3::ZERO)
            .unwrap();
        assert!((obs.doppler_factor - 2.0).abs() < 0.06);

        // True instantaneous coordinate sphere (Gold) vs Past-Lightcone Retarded Ghost (Glass/Blue):
        let true_orb = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.3, -0.8),
            Vec3::ONE,
            sphere_mesh,
            Color::GOLD,
            0.92,
            0.16,
        );
        let ghost_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [0.45, 0.78, 1.0],
                1.52,
                0.04,
                0.14,
            ));
        let retarded_ghost = ctx.spawn_mesh_with_material(
            Vec3::new(-2.2, 1.3, 0.8),
            Vec3::splat(1.08),
            sphere_mesh,
            ghost_mat,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Effective Speed of Light c_eff",
                "16.0 m/s (Slow-Light Arena)",
            ),
            TelemetryMetric::gauge(
                "Lorentz Factor & Proper Time",
                format!(
                    "gamma = {:.2}x · dtau/dt = {:.2}",
                    obs.lorentz_gamma,
                    1.0 / obs.lorentz_gamma
                ),
                (obs.lorentz_gamma - 1.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Relativistic Doppler Shift D",
                format!("D = {:.2}x (Approaching Blueshift)", obs.doppler_factor),
                (obs.doppler_factor / 2.5).clamp(0.0, 1.0),
            ),
        ];

        (
            Self {
                c_modes: [16.0, 32.0, 120.0],
                mode_idx: 0,
                true_orb,
                retarded_ghost,
                time_s: 0.0,
                history: Vec::new(),
            },
            metrics,
        )
    }

    fn step_demo(&mut self, ctx: &mut EngineContext, dt: f32, metrics: &mut Vec<TelemetryMetric>) {
        self.time_s += dt;
        let c_eff = self.c_modes[self.mode_idx];
        let rel = CausalLightconeRelativity::new(c_eff);
        let omega = 2.2_f32;
        let x = (self.time_s * omega).sin() * 4.5;
        let vx = (self.time_s * omega).cos() * 4.5 * omega;
        let true_pos = Vec3::new(x, 1.3, -0.6);
        rel.push_worldline_sample(
            &mut self.history,
            self.time_s,
            true_pos,
            Vec3::new(vx, 0.0, 0.0),
        );

        if let Some(tr) = ctx.world.transforms.get_mut(self.true_orb) {
            tr.position = true_pos;
        }
        if let Some(obs) = rel.evaluate_past_lightcone(
            &self.history,
            self.time_s,
            ctx.environment.camera_eye,
            Vec3::ZERO,
        ) {
            if let Some(tr) = ctx.world.transforms.get_mut(self.retarded_ghost) {
                tr.position = Vec3::new(obs.retarded_position.x, 1.3, 0.7);
            }
            metrics[1] = TelemetryMetric::gauge(
                "Retarded Optical Lag",
                format!(
                    "dt_lag = {:.2} s · gamma = {:.2}x",
                    (self.time_s - obs.retarded_time_s).max(0.0),
                    obs.lorentz_gamma
                ),
                ((self.time_s - obs.retarded_time_s) * 1.5).clamp(0.0, 1.0),
            );
            metrics[2] = TelemetryMetric::gauge(
                "Relativistic Doppler Factor",
                format!("D = {:.2}x", obs.doppler_factor),
                (obs.doppler_factor / 2.2).clamp(0.0, 1.0),
            );
        }
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.mode_idx = (self.mode_idx + 1) % self.c_modes.len();
        let c_eff = self.c_modes[self.mode_idx];
        ctx.play_sfx_2d(AudioClipId::CHIME_PING, -4.0);
        metrics[0] =
            TelemetryMetric::text("Effective Speed of Light c_eff", format!("{c_eff:.1} m/s"));
    }
}

fn main() {
    run_primitive_demo::<RelativityDemo>();
}
