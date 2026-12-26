#![forbid(unsafe_code)]
//! Primitive #43 (`PHY-023`) — Direct & Converse Piezoelectric Mechano-Electric Coupler (`PiezoMechanoElectricCoupler`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Light `120 N` cat-step on Alpha-Quartz slab (`< 20 V` — below temple gate threshold).
//! - *Shō* (Center): Heavy `4,800 N` boulder drop harvesting `> 350 V` open-circuit pulse to unlock the battery-free gate!
//! - *Ten* (Right): Converse `28.4 kHz` AC drive shattering a resonant quartz lock crystal via Lorentzian Q-gain.
//! - *Ketsu* (`[G]`): Drops the bronze anvil onto the piezo floor pad & sweeps ultrasonic resonance!

use monorok::prelude::*;
use monorok::{AudioClipId, PiezoCrystalProfile, PiezoMechanoElectricCoupler};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct PiezoCouplerDemo {
    coupler: PiezoMechanoElectricCoupler,
    anvil_entity: Entity,
    gate_entity: Entity,
    crystal_entity: Entity,
    mode: u8,
}

impl PrimitiveDemo for PiezoCouplerDemo {
    const NUMBER: u32 = 43;
    const SLUG: &'static str = "prim_43_piezo_mechano_electric_coupler";
    const TITLE: &'static str = "Direct & Converse Piezoelectric Mechano-Electric Coupler";
    const RUST_SYMBOL: &'static str = "monorok_core::PiezoMechanoElectricCoupler";
    const SPEC_IDS: &'static str = "PHY-023";
    const INTERACTION_HINT: Option<&'static str> = Some(
        "[G / Enter] Drop Anvil on Quartz Harvester -> Tune 28.4 kHz Ultrasonic Shatter -> Reset!",
    );

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.48, 20, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let mut coupler =
            PiezoMechanoElectricCoupler::new(PiezoCrystalProfile::ALPHA_QUARTZ_SLAB, 0.002);
        let light_step = coupler.harvest_compression(120.0);
        let heavy_drop = coupler.harvest_compression(36_000.0);

        let off_res = coupler.step_converse_drive(180.0, 19_000.0, 0.5);
        assert!(!off_res.resonance_shattered);

        let mut on_res = off_res;
        for _ in 0..12 {
            on_res = coupler.step_converse_drive(1_800.0, 28_400.0, 0.5);
        }
        assert!(light_step.open_circuit_volts < 5.0);
        assert!(heavy_drop.open_circuit_volts > 300.0);
        assert!(on_res.resonance_shattered);

        let quartz_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [0.88, 0.94, 1.0],
                1.54,
                0.06,
                0.02,
            ));

        // Ki (Left): Quiet quartz floor tile:
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(-3.2, 0.12, 0.0),
            Vec3::new(1.5, 0.22, 1.5),
            cube,
            quartz_mat,
        );

        // Sho (Center): Harvester quartz pad + bronze drop-anvil + solenoid temple gate:
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 0.12, 0.0),
            Vec3::new(1.6, 0.24, 1.6),
            cube,
            quartz_mat,
        );
        let anvil_entity = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.45, 0.0),
            Vec3::new(0.85, 0.65, 0.85),
            cube,
            Color::GOLD,
            0.94,
            0.20,
        );
        let gate_entity = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.15, -2.2),
            Vec3::new(2.2, 2.2, 0.28),
            cube,
            Color::DARKGRAY,
            0.82,
            0.32,
        );

        // Ten (Right): Resonant quartz seal crystal:
        let crystal_entity = ctx.spawn_mesh_with_material(
            Vec3::new(3.2, 0.95, 0.0),
            Vec3::new(1.0, 1.4, 1.0),
            sphere,
            quartz_mat,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Light Stealth Step (120 N)",
                format!(
                    "{:.1} V Open-Circuit (Gate Remains Locked)",
                    light_step.open_circuit_volts
                ),
            ),
            TelemetryMetric::gauge(
                "Sho · Heavy Anvil Harvest (4.8 kN)",
                format!(
                    "{:.0} V · {:.2} mJ Capacitor Pulse",
                    heavy_drop.open_circuit_volts,
                    heavy_drop.harvested_energy_joules * 1_000.0
                ),
                (heavy_drop.open_circuit_volts / 500.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · 28.4 kHz Converse Resonance",
                format!(
                    "Q-Gain {:.2} · Crystal Shattered = {}",
                    on_res.lorentzian_gain, on_res.resonance_shattered
                ),
                on_res.lorentzian_gain,
            ),
        ];

        (
            Self {
                coupler: PiezoMechanoElectricCoupler::new(
                    PiezoCrystalProfile::ALPHA_QUARTZ_SLAB,
                    0.002,
                ),
                anvil_entity,
                gate_entity,
                crystal_entity,
                mode: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.mode = (self.mode + 1) % 3;
        match self.mode {
            1 => {
                let pulse = self.coupler.harvest_compression(42_000.0);
                if let Some(tr) = ctx.world.transforms.get_mut(self.anvil_entity) {
                    tr.position.y = 0.56;
                }
                if let Some(tr) = ctx.world.transforms.get_mut(self.gate_entity) {
                    tr.position.y = 3.10;
                }
                ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
                    Vec3::ZERO,
                    8.5,
                    0.95,
                ));
                ctx.play_sfx_3d(AudioClipId::MODAL_STONE, Vec3::ZERO, Vec3::ZERO, -2.5);
                metrics[1] = TelemetryMetric::gauge(
                    "Ketsu · Anvil Impact Harvested!",
                    format!(
                        "{:.0} V Surge -> Solenoid Gate Raised!",
                        pulse.open_circuit_volts
                    ),
                    1.0,
                );
            }
            2 => {
                let mut res = self.coupler.step_converse_drive(1_800.0, 28_400.0, 1.0);
                for _ in 0..8 {
                    res = self.coupler.step_converse_drive(1_800.0, 28_400.0, 1.0);
                }
                if let Some(tr) = ctx.world.transforms.get_mut(self.crystal_entity) {
                    tr.scale = Vec3::new(1.35, 0.25, 1.35);
                    tr.position.y = 0.22;
                }
                ctx.play_sfx_3d(
                    AudioClipId::MODAL_GLASS,
                    Vec3::new(3.2, 0.9, 0.0),
                    Vec3::ZERO,
                    -2.0,
                );
                metrics[2] = TelemetryMetric::gauge(
                    "Ketsu · 28.4 kHz Eigenmode Lock!",
                    format!(
                        "Shattered = {} (Strain {:.4})",
                        res.resonance_shattered, res.accumulated_strain
                    ),
                    1.0,
                );
            }
            _ => {
                self.coupler =
                    PiezoMechanoElectricCoupler::new(PiezoCrystalProfile::ALPHA_QUARTZ_SLAB, 0.002);
                if let Some(tr) = ctx.world.transforms.get_mut(self.anvil_entity) {
                    tr.position.y = 1.45;
                }
                if let Some(tr) = ctx.world.transforms.get_mut(self.gate_entity) {
                    tr.position.y = 1.15;
                }
                if let Some(tr) = ctx.world.transforms.get_mut(self.crystal_entity) {
                    tr.scale = Vec3::new(1.0, 1.4, 1.0);
                    tr.position.y = 0.95;
                }
                metrics[1] =
                    TelemetryMetric::text("Ketsu · Reset", "Anvil Hoisted · Crystal Restored");
            }
        }
    }
}

fn main() {
    run_primitive_demo::<PiezoCouplerDemo>();
}
