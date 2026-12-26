#![forbid(unsafe_code)]
//! Primitive #37 (`PHY-021 · REN-M12`) — Live Hydraulic Stream-Power Erosion & Talus Field (`GeomorphicErosionField`).

use monorok::prelude::*;
use monorok::{AudioClipId, GeomorphicErosionField};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct ErosionDemo {
    erosion: GeomorphicErosionField,
    silt_column: Entity,
    alluvial_fan: Entity,
    storms: u32,
}

impl PrimitiveDemo for ErosionDemo {
    const NUMBER: u32 = 37;
    const SLUG: &'static str = "prim_37_geomorphic_erosion_field";
    const TITLE: &'static str = "Live Hydraulic Stream-Power Erosion & Talus Repose";
    const RUST_SYMBOL: &'static str = "monorok_scene::GeomorphicErosionField";
    const SPEC_IDS: &'static str = "PHY-021 · REN-M12";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Unleash Monsoon Cloudburst -> Scour Soft Silt & Grow Alluvial Delta!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cyl_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.95, 1.0, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let cols = 16usize;
        let rows = 16usize;
        let mut h = vec![0.0_f32; cols * rows];
        for z in 0..rows {
            for x in 0..cols {
                h[z * cols + x] = (15 - z) as f32 * 0.45;
            }
        }
        h[3 * cols + 3] += 4.0;
        let mut erosion = GeomorphicErosionField::new(cols, rows, 1.0, h);
        erosion.set_hardness_disc(10, 8, 2, 0.97); // Resistant volcanic basalt spire
        erosion.set_hardness_disc(5, 8, 2, 0.10); // Soft alluvial silt bank

        let init_basalt = erosion.heights_m[erosion.idx(10, 8)];
        let init_silt = erosion.heights_m[erosion.idx(5, 8)];
        let mut slumps = 0u32;
        for _ in 0..24 {
            let rep = erosion.step_storm_erosion(0.18, 0.1);
            slumps += rep.talus_slump_events;
        }
        let loss_basalt = (init_basalt - erosion.heights_m[erosion.idx(10, 8)]).max(0.0);
        let loss_silt = (init_silt - erosion.heights_m[erosion.idx(5, 8)]).max(0.0);
        assert!(loss_silt > loss_basalt * 5.0);
        assert!(slumps > 0);

        // Ki (Left): Resistant Volcanic Basalt Spire (hardness 0.97 — stands tall):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.8, 1.35, 0.0),
            Vec3::new(1.0, 2.7, 1.0),
            cyl_mesh,
            Color::DARKGRAY,
            0.18,
            0.48,
        );
        // Sho (Center): Soft Silt Mound scoured down by hydraulic stream power:
        let silt_column = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.85, 0.0),
            Vec3::new(1.15, 1.7, 1.15),
            cyl_mesh,
            Color::BROWN,
            0.02,
            0.85,
        );
        // Ten (Right): Downstream Alluvial Sediment Delta growing in basin:
        let alluvial_fan = ctx.spawn_pbr_prop(
            Vec3::new(3.0, 0.22, 0.6),
            Vec3::new(1.65, 0.44, 1.65),
            cyl_mesh,
            Color::GOLD,
            0.05,
            0.78,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Hard Basalt Spire (H = 0.97)",
                format!("Scour Loss {:.3} m (Resistant)", loss_basalt),
            ),
            TelemetryMetric::gauge(
                "Sho · Soft Silt Gully (H = 0.10)",
                format!("Scour Loss {:.2} m (> 5x Basalt)", loss_silt),
                (loss_silt / 1.5).clamp(0.1, 1.0),
            ),
            TelemetryMetric::text(
                "Ten · Talus Angle-of-Repose",
                format!("{slumps} Scree Avalanche Slumps Settled"),
            ),
        ];

        (
            Self {
                erosion,
                silt_column,
                alluvial_fan,
                storms: 1,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.storms += 1;
        let mut eroded = 0.0_f32;
        for _ in 0..12 {
            eroded += self
                .erosion
                .step_storm_erosion(0.24, 0.1)
                .total_eroded_volume_m3;
        }
        let shrink = (1.0 - (self.storms as f32) * 0.12).clamp(0.30, 1.0);
        let fan_grow = (1.0 + (self.storms as f32) * 0.18).clamp(1.0, 2.4);
        if let Some(tr) = ctx.world.transforms.get_mut(self.silt_column) {
            tr.scale.y = 1.7 * shrink;
            tr.position.y = 0.85 * shrink;
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.alluvial_fan) {
            tr.scale = Vec3::new(
                1.65 * fan_grow.sqrt(),
                0.44 * fan_grow,
                1.65 * fan_grow.sqrt(),
            );
            tr.position.y = 0.22 * fan_grow;
        }
        ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
            Vec3::ZERO,
            7.0,
            0.9,
        ));
        ctx.play_sfx_3d(AudioClipId::MODAL_WATER, Vec3::ZERO, Vec3::ZERO, -3.0);
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Monsoon Storm Erosion",
            format!(
                "Storm #{} · +{:.2} m^3 Silt Transported!",
                self.storms, eroded
            ),
            1.0 - shrink * 0.7,
        );
    }
}

fn main() {
    run_primitive_demo::<ErosionDemo>();
}
