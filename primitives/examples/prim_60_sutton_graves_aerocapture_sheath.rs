#![forbid(unsafe_code)]
//! Primitive #60 (`ASTRO-007 · PHY-031`) — Planetary Aerocapture, Sutton–Graves Heating & Plasma RF Blackout (`SuttonGravesAerocaptureSheath`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (High Orbit `190 km`): Zero atmospheric drag, `0 W/m²` convective heat, crisp S-band telemetry.
//! - *Shō* (Mach-24 Corridor `62 km`): `> 600 kW/m²` stagnation heat ablating PICA-X char while `> 2.2 GHz` plasma sheath blacks out radio!
//! - *Ten* (Parachute `5 km`): Subsonic `220 m/s` descent exits ionization blackout with heatshield intact!
//! - *Ketsu* (`[G]`): Cycles Entry Altitude (`62 km Plasma Blackout` -> `42 km Peak G-Load` -> `5 km Subsonic Clear`)!

use monorok::prelude::*;
use monorok::{AudioClipId, SuttonGravesAerocaptureSheath};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct AerocaptureDemo {
    sheath: SuttonGravesAerocaptureSheath,
    capsule_entity: Entity,
    plasma_shell: Entity,
    phase_idx: u8,
}

impl PrimitiveDemo for AerocaptureDemo {
    const NUMBER: u32 = 60;
    const SLUG: &'static str = "prim_60_sutton_graves_aerocapture_sheath";
    const TITLE: &'static str = "Sutton-Graves Aerocapture & Plasma RF Blackout";
    const RUST_SYMBOL: &'static str = "monorok_core::SuttonGravesAerocaptureSheath";
    const SPEC_IDS: &'static str = "ASTRO-007 · PHY-031";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Step Entry Corridor: 62 km Plasma RF Blackout -> 42 km Peak G-Brake -> 5 km Chute!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.95, 1.15, 28));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(1.25, 22, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.34);

        let mut sheath = SuttonGravesAerocaptureSheath::default();
        let mut v_orb = 7_800.0_f32;
        let vacuum = sheath.step_entry(195_000.0, &mut v_orb, 2.2, 1.0);
        let mach24 = sheath.step_entry(46_000.0, &mut v_orb, 2.2, 2.0);
        let mut v_sub = 220.0_f32;
        let chute = sheath.step_entry(5_000.0, &mut v_sub, 2.2, 1.0);

        assert!(!vacuum.rf_plasma_blackout);
        assert!(mach24.rf_plasma_blackout && mach24.stagnation_heat_flux_w_m2 > 5.0e5);
        assert!(!chute.rf_plasma_blackout && !chute.heatshield_burned_through);

        let capsule_entity = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.45, 0.0),
            Vec3::ONE,
            cyl,
            Color::DARKGRAY,
            0.78,
            0.32,
        );
        let plasma_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [1.0, 0.52, 0.18],
                1.08,
                0.14,
                0.02,
            ));
        let plasma_shell = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 1.35, 0.0),
            Vec3::new(1.25, 0.85, 1.25),
            sphere,
            plasma_mat,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · 195 km Exoatmospheric",
                "0.0 kW/m² · 2.2 GHz S-Band Link CLEAR",
            ),
            TelemetryMetric::gauge(
                "Sho · 62 km Mach-24 Aerocapture",
                format!(
                    "{:.0} kW/m² · f_p {:.1} GHz -> RF BLACKOUT!",
                    mach24.stagnation_heat_flux_w_m2 * 0.001,
                    mach24.plasma_freq_ghz
                ),
                (mach24.plasma_freq_ghz / 25.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · PICA-X Ablator Remaining",
                format!(
                    "{:.2} / 48.00 mm Intact · Chute Clear!",
                    mach24.ablator_remaining_mm
                ),
                (mach24.ablator_remaining_mm / 48.0).clamp(0.0, 1.0),
            ),
        ];

        (
            Self {
                sheath: SuttonGravesAerocaptureSheath::default(),
                capsule_entity,
                plasma_shell,
                phase_idx: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.phase_idx = (self.phase_idx + 1) % 3;
        let (alt_m, mut spd, shell_scale, cap_y, label) = match self.phase_idx {
            1 => (
                42_000.0,
                5_600.0_f32,
                1.65,
                1.25,
                "42 km Peak Decel Corridor",
            ),
            2 => (5_000.0, 210.0_f32, 0.10, 0.85, "5 km Subsonic Drogue Chute"),
            _ => {
                self.sheath = SuttonGravesAerocaptureSheath::default();
                (62_000.0, 7_800.0_f32, 1.25, 1.45, "62 km Entry Interface")
            }
        };
        let rep = self.sheath.step_entry(alt_m, &mut spd, 2.2, 2.5);
        if let Some(tr) = ctx.world.transforms.get_mut(self.plasma_shell) {
            tr.scale = Vec3::new(shell_scale, shell_scale * 0.7, shell_scale);
            tr.position.y = cap_y - 0.1;
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.capsule_entity) {
            tr.position.y = cap_y;
        }
        ctx.play_sfx_3d(
            if rep.rf_plasma_blackout {
                AudioClipId::ALERT_PULSE
            } else {
                AudioClipId::CHIME_PING
            },
            Vec3::new(0.0, cap_y, 0.0),
            Vec3::ZERO,
            -3.0,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Live Entry Telemetry",
            format!(
                "{} · {:.1} g · Blackout={}",
                label, rep.decel_g_load, rep.rf_plasma_blackout
            ),
            (rep.decel_g_load / 8.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<AerocaptureDemo>();
}
