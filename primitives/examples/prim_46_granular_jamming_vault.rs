#![forbid(unsafe_code)]
//! Primitive #46 (`PHY-025`) — Granular Jamming, Janssen Silo Arching & Shear-Thickening Quicksand (`GranularJammingVault`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): `30 m` granular silo where Janssen wall friction caps floor pressure at `< 16%` of hydrostatic!
//! - *Shō* (Center): Jammed rubble arch holding back tons of ore until a `LithicWaveNetwork` hammer shock unjams Beverloo flow!
//! - *Ten* (Right): Bagnold shear-thickening wet silt—standing still sinks (`0.45 m/s`), while sprinting jams solid underfoot!
//! - *Ketsu* (`[G]`): Fires a `22 m/s²` seismic hammer blow to unjam the rubble chute or re-pack the arch!

use monorok::prelude::*;
use monorok::{AudioClipId, GranularJammingVault};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct GranularJammingDemo {
    vault: GranularJammingVault,
    arch_keystone: Entity,
    rubble_pile: Entity,
    unjammed: bool,
}

impl PrimitiveDemo for GranularJammingDemo {
    const NUMBER: u32 = 46;
    const SLUG: &'static str = "prim_46_granular_jamming_vault";
    const TITLE: &'static str = "Granular Jamming, Janssen Silo Arching & Dilatant Silt";
    const RUST_SYMBOL: &'static str = "monorok_core::GranularJammingVault";
    const SPEC_IDS: &'static str = "PHY-025";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Toggle Seismic Hammer Blow (22 m/s²): Unjam Beverloo Rubble Avalanche <-> Re-Jam Arch!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.75, 2.2, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.38);

        let vault = GranularJammingVault::default();
        let hydro_kpa = 1_620.0 * 9.81 * 30.0 * 0.001;
        let janssen_kpa = vault.janssen_vertical_pressure_pa(30.0, 9.81) * 0.001;
        assert!(janssen_kpa < hydro_kpa * 0.20);

        let stand_silt = vault.evaluate_quicksand_step(0.1, 0.35, 18_000.0);
        let sprint_silt = vault.evaluate_quicksand_step(5.5, 0.35, 18_000.0);
        assert!(!stand_silt.jammed_solid_underfoot && stand_silt.sink_speed_mps > 0.2);
        assert!(sprint_silt.jammed_solid_underfoot && sprint_silt.sink_speed_mps == 0.0);

        // Ki (Left): Tall Janssen grain/ore silo tower:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.4, 1.1, 0.0),
            Vec3::ONE,
            cyl,
            Color::LIGHTGRAY,
            0.78,
            0.34,
        );

        // Sho (Center): Jammed compressive rubble arch + chute floor pile:
        let arch_keystone = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.85, 0.0),
            Vec3::new(1.6, 0.55, 1.1),
            cube,
            Color::ORANGE,
            0.15,
            0.68,
        );
        let rubble_pile = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.18, 0.0),
            Vec3::new(0.9, 0.25, 0.9),
            cube,
            Color::GOLD,
            0.12,
            0.72,
        );

        // Ten (Right): Shear-thickening wet silt basin:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(3.4, 0.15, 0.0),
            Vec3::new(2.0, 0.28, 2.0),
            cube,
            Color::SKYBLUE,
            0.08,
            0.16,
        );

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · 30 m Janssen Silo Saturation",
                format!(
                    "{:.1} kPa Floor Load (vs {:.0} kPa Hydrostatic!)",
                    janssen_kpa, hydro_kpa
                ),
                (janssen_kpa / hydro_kpa).clamp(0.0, 1.0),
            ),
            TelemetryMetric::text(
                "Sho · Force-Chain Rubble Arch",
                "JAMMED SOLID (0.0 kg/s until > 14 m/s² Shock)",
            ),
            TelemetryMetric::text(
                "Ten · Bagnold Dilatant Silt",
                format!(
                    "Stand: Sink {:.2} m/s · Sprint (5.5 m/s): JAMMED SOLID!",
                    stand_silt.sink_speed_mps
                ),
            ),
        ];

        (
            Self {
                vault,
                arch_keystone,
                rubble_pile,
                unjammed: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.unjammed = !self.unjammed;
        if self.unjammed {
            let flow_kgs = self
                .vault
                .apply_seismic_shock_and_discharge(22.0, 0.85, 9.81);
            if let Some(tr) = ctx.world.transforms.get_mut(self.arch_keystone) {
                tr.position.y = 0.55;
            }
            if let Some(tr) = ctx.world.transforms.get_mut(self.rubble_pile) {
                tr.scale = Vec3::new(2.1, 0.85, 2.1);
                tr.position.y = 0.42;
            }
            ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
                Vec3::ZERO,
                9.5,
                1.0,
            ));
            ctx.play_sfx_3d(AudioClipId::MODAL_STONE, Vec3::ZERO, Vec3::ZERO, -2.0);
            metrics[1] = TelemetryMetric::gauge(
                "Ketsu · 22 m/s² Hammer Shock!",
                format!("Arch Unjammed -> {:.0} kg/s Beverloo Avalanche!", flow_kgs),
                1.0,
            );
        } else {
            self.vault.arch_jammed = true;
            if let Some(tr) = ctx.world.transforms.get_mut(self.arch_keystone) {
                tr.position.y = 1.85;
            }
            if let Some(tr) = ctx.world.transforms.get_mut(self.rubble_pile) {
                tr.scale = Vec3::new(0.9, 0.25, 0.9);
                tr.position.y = 0.18;
            }
            ctx.play_sfx_3d(AudioClipId::MODAL_STONE, Vec3::ZERO, Vec3::ZERO, -4.0);
            metrics[1] = TelemetryMetric::text(
                "Ketsu · Compressive Arch Re-Jammed",
                "Force-Chain Vault Locked (0.0 kg/s)",
            );
        }
    }
}

fn main() {
    run_primitive_demo::<GranularJammingDemo>();
}
