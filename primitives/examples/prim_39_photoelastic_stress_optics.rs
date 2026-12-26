#![forbid(unsafe_code)]
//! Primitive #39 (`REN-H20 · AUD-016`) — Brewster Photoelastic Stress Fringes & Voight Creaks (`PhotoelasticStressOptics`).

use monorok::prelude::*;
use monorok::{AudioClipId, PhotoelasticStressOptics, StressOpticProfile};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct PhotoelasticDemo {
    glass: PhotoelasticStressOptics,
    glass_span: Entity,
    glass_mat_slot: u32,
    weight_block: Entity,
    load_step: u8,
}

impl PrimitiveDemo for PhotoelasticDemo {
    const NUMBER: u32 = 39;
    const SLUG: &'static str = "prim_39_photoelastic_stress_optics";
    const TITLE: &'static str = "Brewster Photoelastic Stress Fringes & Voight Creak Forewarning";
    const RUST_SYMBOL: &'static str = "monorok_core::PhotoelasticStressOptics";
    const SPEC_IDS: &'static str = "REN-H20 · AUD-016";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Increase Bridge Load (25 -> 75 -> 114 MPa) -> Watch Rainbow Fringes & Hear Creaks!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let mut glass = PhotoelasticStressOptics::new(StressOpticProfile::TEMPERED_GLASS_SPAN);
        let mid = glass.evaluate_stress(72.0);
        assert!(mid.kaiser_exceeded && mid.voight_creak_rate_hz > 0.4);
        let reload_below = glass.evaluate_stress(55.0);
        assert!(!reload_below.kaiser_exceeded); // Kaiser memory!

        // Support piers + Tempered Glass Bridge Span + Heavy Steel Test Weight:
        for sx in [-2.8_f32, 2.8] {
            let _ = ctx.spawn_pbr_prop(
                Vec3::new(sx, 0.65, 0.0),
                Vec3::new(0.8, 1.3, 1.6),
                box_mesh,
                Color::DARKGRAY,
                0.2,
                0.65,
            );
        }
        let mut glass_desc =
            RuntimeMaterialDesc::dielectric_glass([0.85, 0.95, 1.0], 1.52, 0.03, 0.16);
        glass_desc.thin_film_iridescence = 0.75;
        glass_desc.thin_film_thickness_nm = 380.0;
        let glass_mat_slot = ctx.assets.register_material(glass_desc);
        let glass_span = ctx.spawn_mesh_with_material(
            Vec3::new(0.0, 1.38, 0.0),
            Vec3::new(6.4, 0.16, 1.5),
            box_mesh,
            glass_mat_slot,
        );
        let weight_block = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.82, 0.0),
            Vec3::new(0.9, 0.72, 0.9),
            box_mesh,
            Color::GOLD,
            0.94,
            0.18,
        );

        let metrics = vec![
            TelemetryMetric::gauge(
                "Michel-Levy Optical Retardation",
                format!("{:.0} nm Isochromatic Fringe", mid.optical_retardation_nm),
                mid.stress_ratio_01,
            ),
            TelemetryMetric::text(
                "Kaiser Stress-Memory Law",
                "Verified (Silent on 55 MPa < 72 MPa Peak)",
            ),
            TelemetryMetric::gauge(
                "Voight Pre-Rupture Creak Rate",
                format!("{:.2} Hz Acoustic Forewarning", mid.voight_creak_rate_hz),
                (mid.voight_creak_rate_hz / 6.0).clamp(0.0, 1.0),
            ),
        ];

        (
            Self {
                glass,
                glass_span,
                glass_mat_slot,
                weight_block,
                load_step: 1,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.load_step = (self.load_step + 1) % 3;
        let (stress_mpa, weight_scale) = match self.load_step {
            0 => {
                self.glass = PhotoelasticStressOptics::new(StressOpticProfile::TEMPERED_GLASS_SPAN);
                (25.0_f32, 0.55_f32)
            }
            1 => (78.0_f32, 1.05_f32),
            _ => (115.0_f32, 1.55_f32),
        };
        let eval = self.glass.evaluate_stress(stress_mpa);

        let mut gmat = RuntimeMaterialDesc::dielectric_glass(
            [
                0.55 + 0.45 * eval.isochromatic_fringe_rgb[0],
                0.55 + 0.45 * eval.isochromatic_fringe_rgb[1],
                0.55 + 0.45 * eval.isochromatic_fringe_rgb[2],
            ],
            1.52,
            0.03,
            0.22,
        );
        gmat.thin_film_iridescence = (eval.stress_ratio_01 * 1.1).clamp(0.15, 1.0);
        gmat.thin_film_thickness_nm = eval.optical_retardation_nm.clamp(220.0, 780.0);
        let _ = ctx.assets.update_material(self.glass_mat_slot, gmat);

        if let Some(tr) = ctx.world.transforms.get_mut(self.weight_block) {
            tr.scale = Vec3::splat(weight_scale);
            tr.position.y = 1.46 + 0.5 * weight_scale;
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.glass_span) {
            tr.position.y = 1.38 - eval.stress_ratio_01 * 0.08;
        }
        ctx.play_sfx_3d_pitched(
            AudioClipId::MODAL_GLASS,
            Vec3::new(0.0, 1.38, 0.0),
            Vec3::ZERO,
            -2.5,
            0.85 + eval.stress_ratio_01 * 0.65,
        );

        metrics[0] = TelemetryMetric::gauge(
            "Ketsu · Principal Shear Load",
            format!(
                "{:.0} / 120 MPa · {:.0} nm Fringe",
                stress_mpa, eval.optical_retardation_nm
            ),
            eval.stress_ratio_01,
        );
        metrics[2] = TelemetryMetric::gauge(
            "Ketsu · Voight Acoustic Forewarning",
            format!("{:.2} Hz Micro-Fracture Creaks!", eval.voight_creak_rate_hz),
            (eval.voight_creak_rate_hz / 6.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<PhotoelasticDemo>();
}
