#![forbid(unsafe_code)]
//! Primitive #62 (`ASTRO-009 · RES-004`) — Magnetospheric Radiation Belts, Water Shelters & TMR Avionics (`MagnetosphericRadiationBelt`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): `30 cm` hydrogen-rich drinking-water storm shelter slashing inner-belt dose by `> 92%` (`0` Bremsstrahlung!).
//! - *Shō* (Center): Bare `Z=26` steel hull generating secondary Bremsstrahlung X-rays (`1.17×` penalty!).
//! - *Ten* (Right): 2-of-3 Triple-Modular-Redundancy (`TMR`) flight computer scrubbing cosmic-ray SEU bit-flips in `O(1)`!
//! - *Ketsu* (`[G]`): Triggers a `+18 Sv/hr` Solar Coronal Mass Ejection (`CME`) & injects live cosmic-ray SEU bit-flips!

use monorok::prelude::*;
use monorok::{AudioClipId, MagnetosphericRadiationBelt, RadiationShieldLayer};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct RadiationBeltDemo {
    belt: MagnetosphericRadiationBelt,
    cme_halo: Entity,
    cme_active: bool,
}

impl PrimitiveDemo for RadiationBeltDemo {
    const NUMBER: u32 = 62;
    const SLUG: &'static str = "prim_62_magnetospheric_radiation_belt";
    const TITLE: &'static str = "Magnetospheric Radiation, Water Shielding & TMR SEU";
    const RUST_SYMBOL: &'static str = "monorok_core::MagnetosphericRadiationBelt";
    const SPEC_IDS: &'static str = "ASTRO-009 · RES-004";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Toggle +18 Sv/hr Solar CME Proton Storm & Test 2-of-3 TMR Cosmic-Ray Bit-Flip Voter!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.85, 2.0, 24));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(1.0, 20, 26));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.34);

        let belt = MagnetosphericRadiationBelt {
            belt_peak_sv_hr: 8.0,
            peak_l_shell_radii: 2.0,
            cme_solar_storm_sv_hr: 0.0,
        };
        let water = belt.evaluate_exposure(2.0, &RadiationShieldLayer::WATER_STORM_SHELTER_30CM);
        let steel = belt.evaluate_exposure(2.0, &RadiationShieldLayer::UNLINED_STEEL_HULL);
        assert!(water.interior_sieverts_hr < steel.interior_sieverts_hr * 0.08);

        let golden = 0xDEAD_BEEF_CAFE_0042_u64;
        let tmr = MagnetosphericRadiationBelt::vote_triple_modular_redundancy(
            golden,
            golden ^ 0x0040_0001_8000_0010,
            golden,
        );
        assert!(tmr.single_bit_upset_scrubbed && tmr.consensus_command_bits == golden);

        // Ki (Left): Translucent blue 30cm drinking-water storm shelter cylinder:
        let water_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [0.45, 0.82, 1.0],
                1.333,
                0.06,
                0.02,
            ));
        let _ = ctx.spawn_mesh_with_material(Vec3::new(-3.2, 1.05, 0.0), Vec3::ONE, cyl, water_mat);

        // Sho (Center): Bare high-Z steel bridge + CME radiation flare halo:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.8, 1.9, 1.8),
            cube,
            Color::DARKGRAY,
            0.90,
            0.26,
        );
        let cme_halo = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 2.55, 0.0),
            Vec3::splat(0.45),
            sphere,
            Color::GOLD,
            0.20,
            0.15,
        );

        // Ten (Right): 3-lane TMR avionics rack:
        for i in 0..3 {
            let _ = ctx.spawn_pbr_prop(
                Vec3::new(3.0 + (i as f32) * 0.55, 0.95, 0.0),
                Vec3::new(0.38, 1.85, 0.95),
                cube,
                Color::SKYBLUE,
                0.82,
                0.22,
            );
        }

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · 30 cm Water Storm Shelter",
                format!(
                    "{:.3} Sv/hr Interior (vs {:.1} Sv/hr Outside!)",
                    water.interior_sieverts_hr, water.unshielded_sieverts_hr
                ),
                (water.interior_sieverts_hr / 8.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Sho · Unlined Steel Bremsstrahlung",
                format!(
                    "{:.2} Sv/hr ({:.2}x X-Ray Penalty · {:.1} Hz SEU)",
                    steel.interior_sieverts_hr,
                    steel.bremsstrahlung_penalty_factor,
                    steel.seu_bitflip_rate_hz
                ),
                (steel.interior_sieverts_hr / 8.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::text(
                "Ten · 2-of-3 TMR Avionics Voter",
                format!(
                    "Scrubbed={} -> 0x{:08X} Intact!",
                    tmr.single_bit_upset_scrubbed, tmr.consensus_command_bits as u32
                ),
            ),
        ];

        (
            Self {
                belt,
                cme_halo,
                cme_active: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.cme_active = !self.cme_active;
        self.belt.cme_solar_storm_sv_hr = if self.cme_active { 18.0 } else { 0.0 };
        let w = self
            .belt
            .evaluate_exposure(2.0, &RadiationShieldLayer::WATER_STORM_SHELTER_30CM);
        let s = self
            .belt
            .evaluate_exposure(2.0, &RadiationShieldLayer::UNLINED_STEEL_HULL);
        if let Some(tr) = ctx.world.transforms.get_mut(self.cme_halo) {
            tr.scale = Vec3::splat(if self.cme_active { 1.45 } else { 0.45 });
        }
        ctx.play_sfx_3d(
            if self.cme_active {
                AudioClipId::ALERT_PULSE
            } else {
                AudioClipId::CHIME_PING
            },
            Vec3::new(0.0, 2.2, 0.0),
            Vec3::ZERO,
            -2.5,
        );
        metrics[0] = TelemetryMetric::gauge(
            "Ketsu · CME Storm Comparison",
            format!(
                "Water {:.2} Sv/hr vs Bare Steel {:.2} Sv/hr!",
                w.interior_sieverts_hr, s.interior_sieverts_hr
            ),
            (w.interior_sieverts_hr / 10.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<RadiationBeltDemo>();
}
