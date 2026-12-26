#![forbid(unsafe_code)]
//! Primitive #31 (`PHY-018`) — Galvanic Electro-Chemical Corrosion & Sacrificial Anode Cell (`GalvanicCorrosionCell`).

use monorok::prelude::*;
use monorok::{AudioClipId, ElectrodeMetal, GalvanicCorrosionCell};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct GalvanicDemo {
    bare_joint: GalvanicCorrosionCell,
    zn_joint: GalvanicCorrosionCell,
    bare_bolt_entity: Entity,
    zn_anode_entity: Entity,
    exposures: u32,
}

impl PrimitiveDemo for GalvanicDemo {
    const NUMBER: u32 = 31;
    const SLUG: &'static str = "prim_31_galvanic_corrosion_cell";
    const TITLE: &'static str = "Galvanic Corrosion & Sacrificial Zinc Anode Cell";
    const RUST_SYMBOL: &'static str = "monorok_core::GalvanicCorrosionCell";
    const SPEC_IDS: &'static str = "PHY-018";
    const INTERACTION_HINT: Option<&'static str> = Some(
        "[G / Enter] Surge 3.5% Seawater Brine + 24 V Electrolysis Across Both Bimetallic Joints!",
    );

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let cyl_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.32, 1.0, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let mut bare_joint = GalvanicCorrosionCell::new_bimetallic_joint(
            ElectrodeMetal::CARBON_STEEL,
            ElectrodeMetal::COPPER,
            0.012,
            0.080,
        );
        let mut zn_joint = bare_joint.clone();
        zn_joint.attach_sacrificial_anode(ElectrodeMetal::ZINC_ANODE, 0.050);

        let mut h2_rate = 0.0_f32;
        for _ in 0..20 {
            let _ = bare_joint.step_electrochemistry(4.8, 0.0, 1_800.0, 1.0);
            let r_zn = zn_joint.step_electrochemistry(4.8, 24.0, 1_800.0, 1.0);
            h2_rate = r_zn.hydrogen_evolution_mol_s;
        }
        assert!(bare_joint.structural_integrity_01() < 0.65);
        assert!((zn_joint.structural_integrity_01() - 1.0).abs() < 1.0e-4);
        assert!(h2_rate > 1.0e-5);

        // Ki (Left): Zn-protected Copper+Steel joint (100% intact steel + sacrificial zinc block):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.8, 0.35, 0.0),
            Vec3::new(2.0, 0.22, 1.0),
            box_mesh,
            Color::ORANGE,
            0.95,
            0.18,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.8, 0.95, 0.0),
            Vec3::new(1.0, 1.1, 1.0),
            cyl_mesh,
            Color::LIGHTGRAY,
            0.90,
            0.22,
        );
        let zn_anode_entity = ctx.spawn_pbr_prop(
            Vec3::new(-2.0, 0.58, 0.35),
            Vec3::new(0.45, 0.35, 0.45),
            box_mesh,
            Color::SKYBLUE,
            0.75,
            0.38,
        );

        // Sho (Right): Unprotected Copper+Steel joint corroded in seawater (pitted rust thinning!):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(2.8, 0.35, 0.0),
            Vec3::new(2.0, 0.22, 1.0),
            box_mesh,
            Color::ORANGE,
            0.95,
            0.18,
        );
        let bare_scale = bare_joint.structural_integrity_01().max(0.25);
        let bare_bolt_entity = ctx.spawn_pbr_prop(
            Vec3::new(2.8, 0.95, 0.0),
            Vec3::new(bare_scale, 1.1, bare_scale),
            cyl_mesh,
            Color::BROWN,
            0.25,
            0.82,
        );

        let bare_yield = bare_joint.effective_yield_strength_mpa(530.0);
        let metrics = vec![
            TelemetryMetric::gauge(
                "Ki · Zn-Protected Steel Bolt",
                format!(
                    "Integrity {:.1}% (Cathodically Protected)",
                    zn_joint.structural_integrity_01() * 100.0
                ),
                zn_joint.structural_integrity_01(),
            ),
            TelemetryMetric::gauge(
                "Sho · Unprotected Cu-Fe Bolt",
                format!(
                    "Integrity {:.1}% · Yield {:.0} MPa",
                    bare_joint.structural_integrity_01() * 100.0,
                    bare_yield
                ),
                bare_joint.structural_integrity_01(),
            ),
            TelemetryMetric::text(
                "Ten · 24 V Seawater Electrolysis",
                format!("H2 Gas Evolution {:.4} mol/s", h2_rate),
            ),
        ];

        (
            Self {
                bare_joint,
                zn_joint,
                bare_bolt_entity,
                zn_anode_entity,
                exposures: 1,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.exposures += 1;
        let mut r_zn = self.zn_joint.step_electrochemistry(4.8, 24.0, 1_800.0, 1.0);
        for _ in 0..8 {
            let _ = self
                .bare_joint
                .step_electrochemistry(4.8, 0.0, 1_800.0, 1.0);
            r_zn = self.zn_joint.step_electrochemistry(4.8, 24.0, 1_800.0, 1.0);
        }
        let s = self.bare_joint.structural_integrity_01().max(0.18);
        if let Some(tr) = ctx.world.transforms.get_mut(self.bare_bolt_entity) {
            tr.scale = Vec3::new(s, 1.1 * s.max(0.4), s);
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.zn_anode_entity) {
            let zs = r_zn.sacrificial_anode_remaining_01.max(0.15);
            tr.scale = Vec3::new(0.45 * zs, 0.35 * zs, 0.45 * zs);
        }
        ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
            Vec3::new(2.8, 0.0, 0.0),
            6.5,
            0.85,
        ));
        ctx.play_sfx_3d(
            AudioClipId::MODAL_WATER,
            Vec3::new(2.8, 0.8, 0.0),
            Vec3::ZERO,
            -3.5,
        );
        metrics[0] = TelemetryMetric::gauge(
            "Ki · Zn-Protected Steel + Anode",
            format!(
                "Steel {:.0}% · Zn Remaining {:.0}%",
                self.zn_joint.structural_integrity_01() * 100.0,
                r_zn.sacrificial_anode_remaining_01 * 100.0
            ),
            r_zn.sacrificial_anode_remaining_01,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Brine Surge Corrosion",
            format!(
                "Wave #{} · Integrity {:.1}% · {:.0} MPa",
                self.exposures,
                self.bare_joint.structural_integrity_01() * 100.0,
                self.bare_joint.effective_yield_strength_mpa(530.0)
            ),
            self.bare_joint.structural_integrity_01(),
        );
    }
}

fn main() {
    run_primitive_demo::<GalvanicDemo>();
}
