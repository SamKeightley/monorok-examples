#![forbid(unsafe_code)]
//! Primitive #32 (`PHY-019`) — Triboelectric Static-Charge & Paschen Breakdown Field (`TriboelectricChargeField`).

use monorok::prelude::*;
use monorok::{
    paschen_breakdown_volts, AudioClipId, ElectrostaticNode, TriboAffinity,
    TriboelectricChargeField,
};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct TriboelectricDemo {
    field: TriboelectricChargeField,
    collector_id: usize,
    sparks_vfx: u32,
    arc_count: u32,
}

impl PrimitiveDemo for TriboelectricDemo {
    const NUMBER: u32 = 32;
    const SLUG: &'static str = "prim_32_triboelectric_charge_field";
    const TITLE: &'static str = "Triboelectric Static Field & Paschen Spark Breakdown";
    const RUST_SYMBOL: &'static str = "monorok_core::TriboelectricChargeField";
    const SPEC_IDS: &'static str = "PHY-019";
    const INTERACTION_HINT: Option<&'static str> = Some(
        "[G / Enter] Blast Volcanic Ash Squall Across Collector Sphere -> Trigger Paschen Arc!",
    );

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let sphere_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.65, 24, 32));
        let cyl_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.16, 1.0, 20));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let vb_sea = paschen_breakdown_volts(101.325, 0.04);
        let vb_alt = paschen_breakdown_volts(45.0, 0.04);
        assert!(vb_alt < vb_sea * 0.65);

        let mut field = TriboelectricChargeField::new(45.0);
        // Ungrounded collector dome at x = 0, grounded copper rod beside it, grounded control dome at x = -3.2:
        let collector_id = field.add_node(ElectrostaticNode {
            position: Vec3::new(0.0, 1.65, 0.0),
            capacitance_farads: 2.5e-7,
            charge_coulombs: 0.0,
            grounded: false,
            affinity: TriboAffinity::NYLON_SAIL,
        });
        let _ = field.add_node(ElectrostaticNode {
            position: Vec3::new(0.04, 1.65, 0.0),
            capacitance_farads: 1.0e-6,
            charge_coulombs: 0.0,
            grounded: true,
            affinity: TriboAffinity::COPPER_COLLECTOR,
        });

        field.apply_frictional_flux(collector_id, TriboAffinity::VOLCANIC_ASH, 120.0, 30.0, 1.25);
        let (sigs, arcs0) = field.step_breakdown(0.016);
        assert_eq!(arcs0.len(), 0);
        assert!(sigs[0].corona_glow_01 > 0.25);

        field.apply_frictional_flux(collector_id, TriboAffinity::VOLCANIC_ASH, 120.0, 30.0, 0.80);
        let (_sigs2, arcs1) = field.step_breakdown(0.016);
        assert_eq!(arcs1.len(), 1);

        // Ki (Left): Grounded copper-strapped dome (0 V safe baseline):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.2, 0.75, 0.0),
            Vec3::new(1.0, 1.5, 1.0),
            cyl_mesh,
            Color::ORANGE,
            0.95,
            0.18,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.2, 1.65, 0.0),
            Vec3::ONE,
            sphere_mesh,
            Color::LIGHTGRAY,
            0.92,
            0.18,
        );

        // Sho & Ten (Center + Grounded Rod): PTFE-insulated static collector + copper lightning arrestor:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.75, 0.0),
            Vec3::new(1.0, 1.5, 1.0),
            cyl_mesh,
            Color::RAYWHITE,
            0.02,
            0.45,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.65, 0.0),
            Vec3::ONE,
            sphere_mesh,
            Color::GOLD,
            0.96,
            0.14,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(1.35, 1.05, 0.0),
            Vec3::new(0.8, 2.1, 0.8),
            cyl_mesh,
            Color::ORANGE,
            0.96,
            0.16,
        );

        let spark_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::particle_additive(
                None,
                [0.55, 0.80, 1.0, 1.0],
                2.4,
                false,
            ));
        let sparks_vfx = ctx.spawn_vfx_emitter(RuntimeVfxEmitterDesc::sparks(
            Vec3::new(0.65, 1.65, 0.0),
            spark_mat,
        ));
        let _ = ctx.emit_vfx_burst(sparks_vfx, 90);

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Grounded Collector Dome",
                "0.0 kV (Copper Earth Strap Bleeds Static)",
            ),
            TelemetryMetric::gauge(
                "Sho · Pre-Arc Corona Signifier",
                format!(
                    "{:.1} kV · {:.0} Hz Corona Crackle",
                    sigs[0].potential_volts * 0.001,
                    sigs[0].crackle_freq_hz
                ),
                sigs[0].breakdown_ratio_01,
            ),
            TelemetryMetric::text(
                "Ten · Paschen Breakdown (45 kPa)",
                format!(
                    "V_b {:.1} kV (< {:.1} kV Sea Level) · {:.2} J Arc",
                    vb_alt * 0.001,
                    vb_sea * 0.001,
                    arcs1[0].discharge_energy_joules
                ),
            ),
        ];

        (
            Self {
                field,
                collector_id,
                sparks_vfx,
                arc_count: 1,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.field.apply_frictional_flux(
            self.collector_id,
            TriboAffinity::VOLCANIC_ASH,
            135.0,
            32.0,
            0.95,
        );
        let (sigs, arcs) = self.field.step_breakdown(0.016);
        if let Some(arc) = arcs.first() {
            self.arc_count += 1;
            let _ = ctx.emit_vfx_burst(self.sparks_vfx, 120);
            ctx.play_sfx_3d_pitched(
                AudioClipId::MODAL_GLASS,
                Vec3::new(0.65, 1.65, 0.0),
                Vec3::ZERO,
                -2.0,
                1.35,
            );
            metrics[1] = TelemetryMetric::gauge(
                "Ketsu · Paschen Lightning Discharge!",
                format!(
                    "Arc #{} Fired · {:.2} J Transferred to Rod!",
                    self.arc_count, arc.discharge_energy_joules
                ),
                1.0,
            );
        } else if let Some(s) = sigs.first() {
            ctx.play_sfx_3d_pitched(
                AudioClipId::CHIME_PING,
                Vec3::new(0.0, 1.65, 0.0),
                Vec3::ZERO,
                -5.0,
                1.0 + s.corona_glow_01 * 0.5,
            );
            metrics[1] = TelemetryMetric::gauge(
                "Ketsu · Corona Charge Buildup",
                format!(
                    "{:.1} kV ({:.0}% of V_b) · {:.0} Hz Crackle",
                    s.potential_volts * 0.001,
                    s.breakdown_ratio_01 * 100.0,
                    s.crackle_freq_hz
                ),
                s.breakdown_ratio_01,
            );
        }
    }
}

fn main() {
    run_primitive_demo::<TriboelectricDemo>();
}
