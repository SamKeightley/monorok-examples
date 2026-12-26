#![forbid(unsafe_code)]
//! Primitive #51 (`REN-H23`) — Gray–Scott Turing Reaction–Diffusion Morphogenesis (`TuringMorphogenesisShader`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): `MITOSIS_SPOTS` (`F=0.0367, k=0.0649`) self-dividing fungal colonies baked live onto stone!
//! - *Shō* (Center): `CORAL_FROST_DENDRITES` (`F=0.0545, k=0.0620`) branching crystalline frost on a monolith!
//! - *Ten* (Right): `LABYRINTHINE_LICHEN` (`F=0.0290, k=0.0570`) golden maze stripes grown from a `5×5` seed!
//! - *Ketsu* (`[G]`): Advances `+160` live PDE reaction-diffusion steps & re-bakes the GPU PBR texture!

use monorok::prelude::*;
use monorok::{AudioClipId, TuringMorphogenesisShader, TuringPatternPreset};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct TuringDemo {
    coral: TuringMorphogenesisShader,
    coral_mat_id: u32,
    total_steps: u32,
}

impl PrimitiveDemo for TuringDemo {
    const NUMBER: u32 = 51;
    const SLUG: &'static str = "prim_51_turing_morphogenesis_shader";
    const TITLE: &'static str = "Gray-Scott Turing Reaction-Diffusion Morphogenesis";
    const RUST_SYMBOL: &'static str = "monorok_scene::TuringMorphogenesisShader";
    const SPEC_IDS: &'static str = "REN-H23";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Advance +160 Gray-Scott PDE Steps & Re-Bake Live Coral PBR Texture!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let mut mitosis =
            TuringMorphogenesisShader::new(48, 48, TuringPatternPreset::MITOSIS_SPOTS);
        mitosis.seed_nucleation_square(24, 24, 3);
        let sd_mitosis = mitosis.step_reaction_diffusion(200);

        let mut coral =
            TuringMorphogenesisShader::new(64, 64, TuringPatternPreset::CORAL_FROST_DENDRITES);
        coral.seed_nucleation_square(32, 32, 3);
        coral.seed_nucleation_square(16, 20, 2);
        let sd_coral = coral.step_reaction_diffusion(220);

        let mut lichen =
            TuringMorphogenesisShader::new(48, 48, TuringPatternPreset::LABYRINTHINE_LICHEN);
        lichen.seed_nucleation_square(24, 24, 4);
        let sd_lichen = lichen.step_reaction_diffusion(200);

        assert!(sd_mitosis > 0.02 && sd_coral > 0.02 && sd_lichen > 0.02);

        let make_slab_mat =
            |ctx: &mut EngineContext, sim: &TuringMorphogenesisShader, bg: [u8; 3], fg: [u8; 3]| {
                let tex = ctx.assets.register_rgba8_texture(
                    sim.width as u32,
                    sim.height as u32,
                    sim.to_rgba8(bg, fg),
                );
                ctx.assets.register_material(RuntimeMaterialDesc {
                    base_color: [1.0, 1.0, 1.0, 1.0],
                    albedo_texture: Some(tex),
                    metallic: 0.15,
                    roughness: 0.32,
                    clearcoat: 0.55,
                    ..RuntimeMaterialDesc::default()
                })
            };

        let m_left = make_slab_mat(ctx, &mitosis, [28, 32, 44], [95, 225, 190]);
        let coral_mat_id = make_slab_mat(ctx, &coral, [24, 34, 48], [190, 238, 255]);
        let m_right = make_slab_mat(ctx, &lichen, [38, 34, 28], [238, 188, 72]);

        for (x, mat) in [(-3.3_f32, m_left), (0.0, coral_mat_id), (3.3, m_right)] {
            let _ = ctx.spawn_mesh_with_material(
                Vec3::new(x, 1.15, 0.0),
                Vec3::new(2.1, 2.1, 0.32),
                cube,
                mat,
            );
        }

        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · Mitosis Spots (F=0.0367)",
                format!("48x48 PDE · Contrast sigma = {:.3}", sd_mitosis),
                (sd_mitosis * 8.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Sho · Coral Frost Dendrites",
                format!("64x64 PDE (220 steps) · sigma = {:.3}", sd_coral),
                (sd_coral * 8.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · Labyrinthine Lichen",
                format!("48x48 Golden Maze · sigma = {:.3}", sd_lichen),
                (sd_lichen * 8.0).clamp(0.0, 1.0),
            ),
        ];

        (
            Self {
                coral,
                coral_mat_id,
                total_steps: 220,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        let sd = self.coral.step_reaction_diffusion(160);
        self.total_steps += 160;
        let tex = ctx.assets.register_rgba8_texture(
            self.coral.width as u32,
            self.coral.height as u32,
            self.coral.to_rgba8([24, 34, 48], [190, 238, 255]),
        );
        let _ = ctx.assets.update_material(
            self.coral_mat_id,
            RuntimeMaterialDesc {
                base_color: [1.0, 1.0, 1.0, 1.0],
                albedo_texture: Some(tex),
                metallic: 0.15,
                roughness: 0.28,
                clearcoat: 0.65,
                ..RuntimeMaterialDesc::default()
            },
        );
        ctx.play_sfx_3d(
            AudioClipId::MODAL_SNOW,
            Vec3::new(0.0, 1.15, 0.0),
            Vec3::ZERO,
            -3.0,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Live Morphogenesis Growth",
            format!(
                "{} PDE Steps · Contrast sigma = {:.3}",
                self.total_steps, sd
            ),
            (sd * 8.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<TuringDemo>();
}
