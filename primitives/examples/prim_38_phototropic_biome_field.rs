#![forbid(unsafe_code)]
//! Primitive #38 (`REN-H19 · AI-013`) — `SHARC`-Lit Flora Growth, Shade Dieback & Wildfire (`PhototropicBiomeField`).

use monorok::prelude::*;
use monorok::{AudioClipId, PhototropicBiomeField};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct BiomeDemo {
    biome: PhototropicBiomeField,
    meadow_turf: Entity,
    ember_vfx: u32,
    wildfire_stage: bool,
}

impl PrimitiveDemo for BiomeDemo {
    const NUMBER: u32 = 38;
    const SLUG: &'static str = "prim_38_phototropic_biome_field";
    const TITLE: &'static str = "SHARC-Lit Flora Growth, Shade Dieback & Rothermel Wildfire";
    const RUST_SYMBOL: &'static str = "monorok_scene::PhototropicBiomeField";
    const SPEC_IDS: &'static str = "REN-H19 · AI-013";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Toggle Dry Windward Wildfire Spark <-> Monsoon Ash Regrowth!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let mut biome = PhototropicBiomeField::new(10, 10);
        biome.set_roof_shade_rect(0, 0, 2, 9, 0.05);
        for _ in 0..12 {
            let _ = biome.step_ecology(0.35, Vec2::ZERO, 0.21, 0.5);
        }
        let shaded = biome.patches[biome.idx(1, 5)];
        let sunlit = biome.patches[biome.idx(7, 5)];
        assert!(sunlit.grass_biomass_01 > 0.80);
        assert!(shaded.moss_cover_01 > 0.25);

        // Ki (Left): Stone Canopy Roof casting SHARC shadow -> grass dies back, damp moss thrives:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.2, 2.2, 0.0),
            Vec3::new(2.8, 0.25, 2.6),
            box_mesh,
            Color::DARKGRAY,
            0.05,
            0.72,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.2, 0.15, 0.0),
            Vec3::new(2.4, 0.18, 2.2),
            box_mesh,
            Color::DARKGREEN,
            0.0,
            0.88,
        );

        // Sho & Ten (Right): Open SHARC-lit lush meadow + Rothermel windward wildfire emitter:
        let meadow_turf = ctx.spawn_pbr_prop(
            Vec3::new(2.2, 0.32, 0.0),
            Vec3::new(4.2, 0.55, 2.6),
            box_mesh,
            Color::GREEN,
            0.0,
            0.75,
        );
        let ember_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::particle_additive(
                None,
                [1.0, 0.45, 0.12, 1.0],
                2.0,
                false,
            ));
        let ember_vfx = ctx.spawn_vfx_emitter(RuntimeVfxEmitterDesc::ember_plume(
            Vec3::new(2.2, 0.65, 0.0),
            ember_mat,
        ));

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · Roof-Shaded Patch (PAR 0.05)",
                format!(
                    "Grass {:.0}% · Damp Moss {:.0}%",
                    shaded.grass_biomass_01 * 100.0,
                    shaded.moss_cover_01 * 100.0
                ),
                shaded.moss_cover_01,
            ),
            TelemetryMetric::gauge(
                "Sho · Sunlit Meadow (PAR 1.00)",
                format!(
                    "Photosynthetic Biomass {:.0}%",
                    sunlit.grass_biomass_01 * 100.0
                ),
                sunlit.grass_biomass_01,
            ),
            TelemetryMetric::text("Ten · Wildfire & Ash Cycle", "Standby (Moist Canopy)"),
        ];

        (
            Self {
                biome,
                meadow_turf,
                ember_vfx,
                wildfire_stage: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.wildfire_stage = !self.wildfire_stage;
        if self.wildfire_stage {
            for p in &mut self.biome.patches {
                p.soil_moisture_01 = 0.10;
            }
            self.biome.ignite_patch(5, 5);
            let mut rep = self
                .biome
                .step_ecology(0.0, Vec2::new(6.0, 0.0), 0.21, 0.35);
            for _ in 0..4 {
                rep = self
                    .biome
                    .step_ecology(0.0, Vec2::new(6.0, 0.0), 0.21, 0.35);
            }
            if let Some(tr) = ctx.world.transforms.get_mut(self.meadow_turf) {
                tr.scale.y = 0.16;
                tr.position.y = 0.10;
            }
            let _ = ctx.emit_vfx_burst(self.ember_vfx, 110);
            ctx.play_sfx_3d(
                AudioClipId::MODAL_WOOD,
                Vec3::new(2.2, 0.5, 0.0),
                Vec3::ZERO,
                -3.0,
            );
            metrics[2] = TelemetryMetric::gauge(
                "Ketsu · Rothermel Wildfire Sweep!",
                format!(
                    "{} Patches Burning · Ash Fertility Enriched!",
                    rep.burning_patch_count
                ),
                0.9,
            );
        } else {
            let mut rep = self.biome.step_ecology(0.85, Vec2::ZERO, 0.21, 0.6);
            for _ in 0..8 {
                rep = self.biome.step_ecology(0.55, Vec2::ZERO, 0.21, 0.6);
            }
            if let Some(tr) = ctx.world.transforms.get_mut(self.meadow_turf) {
                tr.scale.y = 0.68;
                tr.position.y = 0.36;
            }
            ctx.play_sfx_3d(
                AudioClipId::MODAL_WATER,
                Vec3::new(2.2, 0.5, 0.0),
                Vec3::ZERO,
                -3.5,
            );
            metrics[2] = TelemetryMetric::gauge(
                "Ketsu · Pioneer Ash Regrowth!",
                format!(
                    "Mean Meadow Biomass {:.0}% (Ash Boosted)",
                    rep.mean_grass_biomass_01 * 100.0
                ),
                rep.mean_grass_biomass_01,
            );
        }
    }
}

fn main() {
    run_primitive_demo::<BiomeDemo>();
}
