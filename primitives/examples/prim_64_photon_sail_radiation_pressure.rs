#![forbid(unsafe_code)]
//! Primitive #64 (`ASTRO-011 · PHY-034`) — Solar / Laser Photon Sail Momentum & Pitted-Mirror Meltdown (`PhotonSailRadiationPressure`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Solar Sail `1 AU`): Pure sunlight radiation pressure gently accelerating a `100,000 m²` dielectric sail.
//! - *Shō* (5 GW Laser Push): Pristine `99.8%` Bragg mirror reflects `99.8%` of a `5 GW` pushing laser (`~33.5 N` thrust, `< 700 K`!).
//! - *Ten* (Dust-Pitted Meltdown): Micrometeoroid pitting (`R_refl = 0.72`) spikes absorbed power `140×`, vaporizing the sail (`> 1,800 K`)!
//! - *Ketsu* (`[G]`): Cycles Sail Condition (`1 AU Solar Tack` -> `5 GW Laser on Pristine Mirror` -> `Pitted Mirror Meltdown`)!

use monorok::prelude::*;
use monorok::{AudioClipId, PhotonSailRadiationPressure};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct PhotonSailDemo {
    sail: PhotonSailRadiationPressure,
    sail_sheet: Entity,
    sail_mat: u32,
    mode: u8,
}

impl PrimitiveDemo for PhotonSailDemo {
    const NUMBER: u32 = 64;
    const SLUG: &'static str = "prim_64_photon_sail_radiation_pressure";
    const TITLE: &'static str = "Solar & Gigawatt-Laser Photon Sail Propulsion";
    const RUST_SYMBOL: &'static str = "monorok_core::PhotonSailRadiationPressure";
    const SPEC_IDS: &'static str = "ASTRO-011 · PHY-034";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Cycle Photon Sail: 1 AU Solar Tack -> 5 GW Laser Boost -> Pitted-Mirror Meltdown!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.35, 18, 22));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.30);

        let mut sail = PhotonSailRadiationPressure {
            sail_area_m2: 1_200.0,
            total_craft_mass_kg: 120.0,
            ..PhotonSailRadiationPressure::default()
        };
        let solar = sail.evaluate_propulsion(Vec3::Z, Vec3::Z, 0.15, 0.0);
        let laser_ok = sail.evaluate_propulsion(Vec3::Z, Vec3::Z, 1.0, 5.0e9);
        sail.mirror_reflectivity = 0.72;
        let laser_melt = sail.evaluate_propulsion(Vec3::Z, Vec3::Z, 1.0, 5.0e9);

        assert!(solar.radiation_thrust_n.z > 0.4);
        assert!(laser_ok.radiation_thrust_n.z > 30.0 && !laser_ok.sail_vaporized_meltdown);
        assert!(laser_melt.sail_vaporized_meltdown && laser_melt.equilibrium_sail_kelvin > 1_800.0);

        let sail_mat = ctx.assets.register_material(RuntimeMaterialDesc {
            base_color: [0.94, 0.96, 1.0, 1.0],
            metallic: 0.98,
            roughness: 0.04,
            thin_film_iridescence: 0.85,
            thin_film_thickness_nm: 520.0,
            ..RuntimeMaterialDesc::default()
        });
        let sail_sheet = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 1.65, -0.4),
            Vec3::new(3.6, 2.8, 0.05),
            cube,
            sail_mat,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.65, 1.15),
            Vec3::ONE,
            sphere,
            Color::GOLD,
            0.94,
            0.16,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · 1 AU Pure Solar Tack",
                format!(
                    "{:.2} N Thrust · {:.0} K Mirror Equilibrium",
                    solar.radiation_thrust_n.z, solar.equilibrium_sail_kelvin
                ),
            ),
            TelemetryMetric::gauge(
                "Sho · 5 GW Laser (99.8% Mirror)",
                format!(
                    "+{:.1} N Thrust ({:.2} m/s²) · {:.0} K SAFE!",
                    laser_ok.radiation_thrust_n.z,
                    laser_ok.acceleration_m_s2,
                    laser_ok.equilibrium_sail_kelvin
                ),
                (laser_ok.equilibrium_sail_kelvin / 1_650.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · Pitted Mirror (72% Refl)",
                format!(
                    "{:.0} K -> Vaporized Meltdown = {}!",
                    laser_melt.equilibrium_sail_kelvin, laser_melt.sail_vaporized_meltdown
                ),
                1.0,
            ),
        ];

        (
            Self {
                sail: PhotonSailRadiationPressure {
                    sail_area_m2: 1_200.0,
                    total_craft_mass_kg: 120.0,
                    ..PhotonSailRadiationPressure::default()
                },
                sail_sheet,
                sail_mat,
                mode: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.mode = (self.mode + 1) % 3;
        let (refl, laser_w, z_pos, em, label) = match self.mode {
            1 => (
                0.998,
                5.0e9,
                -1.35,
                [0.1, 0.25, 0.6],
                "5 GW Laser · Pristine 99.8% Sail",
            ),
            2 => (
                0.72,
                5.0e9,
                -0.4,
                [4.5, 0.6, 0.08],
                "5 GW Laser · Pitted 72% MELTDOWN!",
            ),
            _ => (0.998, 0.0, -0.4, [0.0, 0.0, 0.0], "1 AU Passive Solar Tack"),
        };
        self.sail.mirror_reflectivity = refl;
        let ev = self
            .sail
            .evaluate_propulsion(Vec3::Z, Vec3::Z, 1.0, laser_w);
        if let Some(tr) = ctx.world.transforms.get_mut(self.sail_sheet) {
            tr.position.z = z_pos;
        }
        let _ = ctx.assets.update_material(
            self.sail_mat,
            RuntimeMaterialDesc {
                base_color: [0.95, 0.96, 1.0, 1.0],
                emissive: em,
                metallic: 0.96,
                roughness: if ev.sail_vaporized_meltdown {
                    0.45
                } else {
                    0.04
                },
                thin_film_iridescence: 0.85,
                thin_film_thickness_nm: 520.0,
                ..RuntimeMaterialDesc::default()
            },
        );
        ctx.play_sfx_3d(
            AudioClipId::CHIME_PING,
            Vec3::new(0.0, 1.65, z_pos),
            Vec3::ZERO,
            -2.5,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Live Sail Telemetry",
            format!(
                "{} -> {:.1} N · {:.0} K",
                label, ev.radiation_thrust_n.z, ev.equilibrium_sail_kelvin
            ),
            (ev.equilibrium_sail_kelvin / 1_800.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<PhotonSailDemo>();
}
