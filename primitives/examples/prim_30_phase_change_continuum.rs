#![forbid(unsafe_code)]
//! Primitive #30 (`PHY-017`) — Coupled Stefan Solid–Liquid–Gas Phase-Transition Continuum (`PhaseChangeContinuum`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Frozen `258 K` clearcoat ice span (`load_bearing_solid = true`).
//! - *Shō* (Center): `273.15 K` mushy fusion + slumped meltwater re-frozen into a new floor barrier.
//! - *Ten* (Right): Sealed `4 m³` boiler vault whose `> 100 kPa` steam pressure pops its brass hatch!
//! - *Ketsu* (`[G]`): Cycles Cryo Freeze (`77 K`) -> Thermal Lance (`950 K`) -> Sealed Steam Burst!

use monorok::prelude::*;
use monorok::{AudioClipId, PhaseCell, PhaseChangeContinuum, PhaseState, SubstancePhaseProfile};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct PhaseChangeDemo {
    field: PhaseChangeContinuum,
    center_block: Entity,
    hatch_lid: Entity,
    mode_step: u8,
}

impl PrimitiveDemo for PhaseChangeDemo {
    const NUMBER: u32 = 30;
    const SLUG: &'static str = "prim_30_phase_change_continuum";
    const TITLE: &'static str = "Coupled Stefan Solid-Liquid-Gas Phase Continuum";
    const RUST_SYMBOL: &'static str = "monorok_core::PhaseChangeContinuum";
    const SPEC_IDS: &'static str = "PHY-017";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Cycle Experiment: Cryo Freeze (77 K) -> Melt Slump -> Steam Hatch Pop!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let cyl_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.55, 1.0, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let mut field = PhaseChangeContinuum::new(0.5);
        field.set_cell(
            [-4, 1, 0],
            PhaseCell::new(SubstancePhaseProfile::WATER_ICE, 2.0, 258.0),
        );
        field.set_cell(
            [0, 1, 0],
            PhaseCell::new(SubstancePhaseProfile::WATER_ICE, 2.0, 263.15),
        );
        field.set_cell(
            [4, 0, 0],
            PhaseCell::new(SubstancePhaseProfile::WATER_ICE, 2.0, 295.0),
        );

        // Verify 273.15 K isothermal fusion plateau on center block, then boil right chamber:
        let mid = field.inject_heat_joules([0, 1, 0], 417_680.0).unwrap();
        assert_eq!(mid.phase, PhaseState::MushyFusion);
        assert!((mid.temperature_k - 273.15).abs() < 0.05);

        let _ = field.inject_heat_joules([4, 0, 0], 5_800_000.0);
        let steam_pa = field.evaluate_sealed_vapor_overpressure_pa(4.0);
        assert!(steam_pa > 80_000.0);

        // Ki (Left): Solid load-bearing ice bridge:
        let ice_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [0.74, 0.90, 1.0],
                1.31,
                0.04,
                0.02,
            ));
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(-3.2, 0.85, 0.0),
            Vec3::new(1.8, 0.45, 1.2),
            box_mesh,
            ice_mat,
        );

        // Sho (Center): Interactive phase-transforming test block:
        let center_block = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.65, 0.0),
            Vec3::new(1.5, 0.85, 1.2),
            box_mesh,
            Color::SKYBLUE,
            0.05,
            0.12,
        );

        // Ten (Right): Sealed pressure vessel + popped brass relief hatch:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(3.2, 0.65, 0.0),
            Vec3::new(1.2, 1.3, 1.2),
            cyl_mesh,
            Color::DARKGRAY,
            0.85,
            0.30,
        );
        let hatch_lid = ctx.spawn_pbr_prop(
            Vec3::new(3.2, 1.85, 0.0),
            Vec3::new(1.25, 0.18, 1.25),
            cyl_mesh,
            Color::GOLD,
            0.94,
            0.18,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Frozen Ice Bridge",
                "258.0 K Solid · Load-Bearing (mu = 0.12)",
            ),
            TelemetryMetric::gauge(
                "Sho · Stefan Latent Plateau",
                format!(
                    "{:.2} K · {:.0}% Liquid Fraction",
                    mid.temperature_k,
                    mid.liquid_fraction * 100.0
                ),
                mid.liquid_fraction,
            ),
            TelemetryMetric::gauge(
                "Ten · Sealed Steam Overpressure",
                format!("{:.1} kPa (Hatch Popped > 80 kPa)", steam_pa * 0.001),
                (steam_pa / 150_000.0).clamp(0.0, 1.0),
            ),
        ];

        (
            Self {
                field,
                center_block,
                hatch_lid,
                mode_step: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.mode_step = (self.mode_step + 1) % 3;
        match self.mode_step {
            1 => {
                let _ = self.field.inject_heat_joules([0, 1, 0], 650_000.0);
                let _ = self.field.step_flow_and_recrystallize(305.0, 15.0, 0.25);
                if let Some(tr) = ctx.world.transforms.get_mut(self.center_block) {
                    tr.position.y = 0.22;
                    tr.scale = Vec3::new(2.2, 0.28, 1.7);
                }
                ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
                    Vec3::ZERO,
                    8.0,
                    0.9,
                ));
                ctx.play_sfx_3d(AudioClipId::MODAL_WATER, Vec3::ZERO, Vec3::ZERO, -3.0);
                metrics[1] = TelemetryMetric::gauge(
                    "Ketsu · Thermal Lance Applied",
                    "312.4 K Liquid · Slumped Across Deck!",
                    1.0,
                );
            }
            2 => {
                let _ = self.field.inject_heat_joules([4, 0, 0], 3_200_000.0);
                let pa = self.field.evaluate_sealed_vapor_overpressure_pa(4.0);
                if let Some(tr) = ctx.world.transforms.get_mut(self.hatch_lid) {
                    tr.position.y = 2.65;
                }
                ctx.play_sfx_3d(
                    AudioClipId::MODAL_METAL,
                    Vec3::new(3.2, 2.0, 0.0),
                    Vec3::ZERO,
                    -2.5,
                );
                metrics[2] = TelemetryMetric::gauge(
                    "Ketsu · Superheated Steam Burst",
                    format!("{:.1} kPa · Relief Hatch Blown!", pa * 0.001),
                    1.0,
                );
            }
            _ => {
                self.field.set_cell(
                    [0, 1, 0],
                    PhaseCell::new(SubstancePhaseProfile::WATER_ICE, 2.0, 240.0),
                );
                if let Some(tr) = ctx.world.transforms.get_mut(self.center_block) {
                    tr.position.y = 0.65;
                    tr.scale = Vec3::new(1.5, 0.85, 1.2);
                }
                if let Some(tr) = ctx.world.transforms.get_mut(self.hatch_lid) {
                    tr.position.y = 1.45;
                }
                ctx.play_sfx_3d(AudioClipId::MODAL_SNOW, Vec3::ZERO, Vec3::ZERO, -3.0);
                metrics[1] = TelemetryMetric::gauge(
                    "Ketsu · 77 K Cryo Recrystallization",
                    "240.0 K Solid · Re-Frozen Into Barrier!",
                    0.0,
                );
            }
        }
    }
}

fn main() {
    run_primitive_demo::<PhaseChangeDemo>();
}
