#![forbid(unsafe_code)]
//! Primitive #44 (`PHY-024 · AUD-018`) — Hydrodynamic Bernoulli Cavitation & Supercavitation (`BernoulliCavitationWake`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Deep `220 m` sub screw turning below `max_silent_rpm` (`sigma > 0.85` -> silent `78 dB`).
//! - *Shō* (Center): Shallow `12 m` high-RPM screw crossing vapor pressure (`172 dB` Rayleigh-Plesset sonar shriek!).
//! - *Ten* (Right): `95 m/s` supercavitating torpedo riding inside a vapor envelope (`drag_multiplier = 0.12`!).
//! - *Ketsu* (`[G]`): Cycles Sub Depth & Throttle (`Silent Deep` -> `Shallow Cavitation` -> `Supercavitating Torpedo`)!

use monorok::prelude::*;
use monorok::{AudioClipId, BernoulliCavitationWake};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct CavitationDemo {
    solver: BernoulliCavitationWake,
    prop_hub: Entity,
    vapor_sheath: Entity,
    state_idx: u8,
}

impl PrimitiveDemo for CavitationDemo {
    const NUMBER: u32 = 44;
    const SLUG: &'static str = "prim_44_bernoulli_cavitation_wake";
    const TITLE: &'static str = "Hydrodynamic Bernoulli Cavitation & Supercavitation";
    const RUST_SYMBOL: &'static str = "monorok_core::BernoulliCavitationWake";
    const SPEC_IDS: &'static str = "PHY-024 · AUD-018";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Cycle Hydrofoil Regime: Silent 220 m -> Shallow Cavitation Shriek -> 95 m/s Supercavitation!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.50, 1.8, 24));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.65, 18, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.25);

        let solver = BernoulliCavitationWake::default();
        let rpm_shallow = solver.max_silent_rpm(10.0, 0.8);
        let rpm_deep = solver.max_silent_rpm(220.0, 0.8);
        assert!(rpm_deep > rpm_shallow * 2.5);

        let silent_deep = solver.evaluate_speed(220.0, 16.0);
        let noisy_shallow = solver.evaluate_speed(10.0, 28.0);
        let supercav = solver.evaluate_speed(20.0, 95.0);

        assert!(!silent_deep.cavitating);
        assert!(noisy_shallow.cavitating && noisy_shallow.acoustic_source_db > 155.0);
        assert!(supercav.supercavitating && supercav.drag_multiplier < 0.20);

        // Ki (Left): Silent deep bronze propeller hub:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.4, 1.0, 0.0),
            Vec3::new(0.85, 0.9, 0.85),
            cyl,
            Color::GOLD,
            0.94,
            0.20,
        );

        // Sho (Center): Test tunnel propeller + translucent cavitation bubble cloud:
        let prop_hub = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.05, 0.0),
            Vec3::new(0.95, 1.0, 0.95),
            cyl,
            Color::ORANGE,
            0.92,
            0.22,
        );
        let bubble_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [0.82, 0.95, 1.0],
                1.15,
                0.18,
                0.02,
            ));
        let vapor_sheath = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 1.05, 0.0),
            Vec3::new(1.35, 1.35, 1.35),
            sphere,
            bubble_mat,
        );

        // Ten (Right): High-speed supercavitating dart body:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(3.4, 1.05, 0.0),
            Vec3::new(0.45, 1.4, 0.45),
            cyl,
            Color::LIGHTGRAY,
            0.95,
            0.14,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · 220 m Silent Running",
                format!(
                    "Max Silent {:.0} RPM (vs {:.0} RPM @ 10m) · {:.0} dB",
                    rpm_deep, rpm_shallow, silent_deep.acoustic_source_db
                ),
            ),
            TelemetryMetric::gauge(
                "Sho · 10 m Blade Tip Cavitation",
                format!(
                    "sigma {:.2} · {:.0} dB Sonar · {:.0} us Collapse",
                    noisy_shallow.cavitation_number,
                    noisy_shallow.acoustic_source_db,
                    noisy_shallow.rayleigh_collapse_us
                ),
                (noisy_shallow.acoustic_source_db / 190.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · 95 m/s Supercavitation",
                format!(
                    "sigma {:.3} · Drag {:.0}% of Wetted Hull!",
                    supercav.cavitation_number,
                    supercav.drag_multiplier * 100.0
                ),
                1.0 - supercav.drag_multiplier,
            ),
        ];

        (
            Self {
                solver,
                prop_hub,
                vapor_sheath,
                state_idx: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.state_idx = (self.state_idx + 1) % 3;
        let (depth, speed, bubble_scale, tag) = match self.state_idx {
            1 => (
                8.0,
                34.0,
                1.85,
                "8 m Flank Speed · Heavy Cavitation Shriek!",
            ),
            2 => (25.0, 98.0, 2.45, "98 m/s Full Vapor Supercavitation!"),
            _ => (240.0, 14.0, 0.35, "240 m Ultra-Quiet Creep · Zero Bubbles"),
        };
        let ev = self.solver.evaluate_speed(depth, speed);
        if let Some(tr) = ctx.world.transforms.get_mut(self.vapor_sheath) {
            tr.scale = Vec3::splat(bubble_scale);
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.prop_hub) {
            tr.position.y = if ev.supercavitating { 1.35 } else { 1.05 };
        }
        ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
            Vec3::ZERO,
            9.0,
            0.9,
        ));
        ctx.play_sfx_3d(AudioClipId::MODAL_WATER, Vec3::ZERO, Vec3::ZERO, -2.5);
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Tunnel Throttle State",
            format!(
                "{} ({:.0} dB · sigma {:.2})",
                tag, ev.acoustic_source_db, ev.cavitation_number
            ),
            (ev.acoustic_source_db / 190.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<MirageOrCavitationAlias>();
}

type MirageOrCavitationAlias = CavitationDemo;
