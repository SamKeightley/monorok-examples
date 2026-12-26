#![forbid(unsafe_code)]
//! Primitive #57 (`ASTRO-004 · PHY-029 · AUD-020`) — Choked-Nozzle Hull Decompression & Vacuum Silence (`ChokedBlowdownHullBreach`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Intact `101.3 kPa` pressurized crew cabin (`100%` airborne audio transmission).
//! - *Shō* (Center): `0.08 m²` railgun hull puncture venting sonic plume & pushing the ship `-4.6 kN` off-axis!
//! - *Ten* (Right): Vacuum compartment (`< 200 Pa`) where airborne sound drops to `0%`, leaving `100%` mag-boot bone conduction!
//! - *Ketsu* (`[G]`): Punctures Cabin -> Vents to Vacuum Silence -> Slams Emergency Bulkhead & Repressurizes!

use monorok::prelude::*;
use monorok::{AudioClipId, ChokedBlowdownHullBreach};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct HullBreachDemo {
    cabin: ChokedBlowdownHullBreach,
    bulkhead_door: Entity,
    plume_sphere: Entity,
    step_idx: u8,
}

impl PrimitiveDemo for HullBreachDemo {
    const NUMBER: u32 = 57;
    const SLUG: &'static str = "prim_57_choked_blowdown_hull_breach";
    const TITLE: &'static str = "Choked Hull Decompression, Thrust & Vacuum Silence";
    const RUST_SYMBOL: &'static str = "monorok_core::ChokedBlowdownHullBreach";
    const SPEC_IDS: &'static str = "ASTRO-004 · PHY-029 · AUD-020";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Cycle Airlock Breach: Sonic Blowdown Thrust -> 0 Pa Vacuum Silence -> Seal Bulkhead!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.55, 18, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.34);

        let mut test_cabin = ChokedBlowdownHullBreach::new_standard_air_cabin(50.0);
        test_cabin.puncture_hull(0.08, Vec3::X);
        let blow = test_cabin.step_decompression(0.2);
        let mut vac = blow;
        for _ in 0..50 {
            vac = test_cabin.step_decompression(0.6);
        }

        assert!(blow.uncommanded_thrust_force_n.x < -3_000.0);
        assert!(vac.cabin_pressure_pa < 200.0 && vac.airborne_audio_gain_01 < 0.05);
        assert_eq!(vac.boot_bone_conduction_gain_01, 1.0);

        // Pressurized airlock bay walls + sliding blast bulkhead + ice-crystal vent plume:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.2, 1.2, 0.0),
            Vec3::new(0.35, 2.4, 3.2),
            cube,
            Color::LIGHTGRAY,
            0.85,
            0.28,
        );
        let bulkhead_door = ctx.spawn_pbr_prop(
            Vec3::new(2.2, 2.65, 0.0),
            Vec3::new(0.32, 2.3, 2.8),
            cube,
            Color::ORANGE,
            0.88,
            0.24,
        );
        let frost_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [0.82, 0.94, 1.0],
                1.31,
                0.15,
                0.02,
            ));
        let plume_sphere = ctx.spawn_mesh_with_material(
            Vec3::new(3.1, 1.2, 0.0),
            Vec3::splat(1.35),
            sphere,
            frost_mat,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Intact Pressurized Cabin",
                "101.3 kPa · 100% Airborne Audio · 0 N Thrust",
            ),
            TelemetryMetric::gauge(
                "Sho · 0.08 m² Sonic Choked Breach",
                format!(
                    "{:.1} kg/s Vent · {:.0} N Hull Push!",
                    blow.mass_loss_rate_kg_s, blow.uncommanded_thrust_force_n.x
                ),
                (blow.mass_loss_rate_kg_s / 25.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · Hard Vacuum Acoustic Cutoff",
                format!(
                    "{:.0} Pa -> {:.1}% Air Sound / 100% Mag-Boot!",
                    vac.cabin_pressure_pa,
                    vac.airborne_audio_gain_01 * 100.0
                ),
                vac.airborne_audio_gain_01,
            ),
        ];

        let mut live_cabin = ChokedBlowdownHullBreach::new_standard_air_cabin(50.0);
        live_cabin.puncture_hull(0.08, Vec3::X);
        (
            Self {
                cabin: live_cabin,
                bulkhead_door,
                plume_sphere,
                step_idx: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.step_idx = (self.step_idx + 1) % 3;
        match self.step_idx {
            1 => {
                let mut rep = self.cabin.step_decompression(0.5);
                for _ in 0..24 {
                    rep = self.cabin.step_decompression(0.5);
                }
                if let Some(tr) = ctx.world.transforms.get_mut(self.plume_sphere) {
                    tr.scale = Vec3::splat(0.18);
                }
                // Only dull low-volume mag-boot thud remains in vacuum!
                ctx.play_sfx_3d(AudioClipId::FOOTSTEP_METAL, Vec3::ZERO, Vec3::ZERO, -9.0);
                metrics[2] = TelemetryMetric::gauge(
                    "Ketsu · Vented to Hard Vacuum!",
                    format!(
                        "{:.0} Pa · Air Audio {:.1}% (Mag-Boot Only!)",
                        rep.cabin_pressure_pa,
                        rep.airborne_audio_gain_01 * 100.0
                    ),
                    rep.airborne_audio_gain_01,
                );
            }
            2 => {
                self.cabin = ChokedBlowdownHullBreach::new_standard_air_cabin(50.0);
                self.cabin.puncture_hull(0.08, Vec3::X);
                self.cabin.bulkhead_sealed = true;
                let rep = self.cabin.step_decompression(1.0);
                if let Some(tr) = ctx.world.transforms.get_mut(self.bulkhead_door) {
                    tr.position.y = 1.18;
                }
                ctx.play_sfx_3d(
                    AudioClipId::MODAL_METAL,
                    Vec3::new(2.2, 1.2, 0.0),
                    Vec3::ZERO,
                    -2.0,
                );
                metrics[2] = TelemetryMetric::gauge(
                    "Ketsu · Blast Bulkhead Sealed!",
                    format!(
                        "{:.1} kPa Restored · 100% Cabin Audio!",
                        rep.cabin_pressure_pa * 0.001
                    ),
                    rep.airborne_audio_gain_01,
                );
            }
            _ => {
                self.cabin.bulkhead_sealed = false;
                let rep = self.cabin.step_decompression(0.2);
                if let Some(tr) = ctx.world.transforms.get_mut(self.bulkhead_door) {
                    tr.position.y = 2.65;
                }
                if let Some(tr) = ctx.world.transforms.get_mut(self.plume_sphere) {
                    tr.scale = Vec3::splat(1.45);
                }
                ctx.play_sfx_3d(
                    AudioClipId::ALERT_PULSE,
                    Vec3::new(2.2, 1.2, 0.0),
                    Vec3::ZERO,
                    -2.5,
                );
                metrics[2] = TelemetryMetric::gauge(
                    "Ketsu · Breach Re-Opened!",
                    format!("{:.0} N Reaction Thrust!", rep.uncommanded_thrust_force_n.x),
                    0.85,
                );
            }
        }
    }
}

fn main() {
    run_primitive_demo::<HullBreachDemo>();
}
