#![forbid(unsafe_code)]
//! Primitive #35 (`AI-011`) — Unscripted Physical Crime-Scene & Trace-Evidence Graph (`ForensicCausalGraph`).

use monorok::prelude::*;
use monorok::{AudioClipId, ForensicCausalGraph, ForensicDeduction, ForensicTraceKind};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct ForensicDemo {
    chain: Vec<ForensicDeduction>,
    focus_idx: usize,
    scanner_halo: Entity,
}

impl PrimitiveDemo for ForensicDemo {
    const NUMBER: u32 = 35;
    const SLUG: &'static str = "prim_35_forensic_causal_graph";
    const TITLE: &'static str = "Unscripted Physical Crime-Scene & Trace-Evidence Graph";
    const RUST_SYMBOL: &'static str = "monorok_ai::ForensicCausalGraph";
    const SPEC_IDS: &'static str = "AI-011";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Step Forensic Scanner Across Chronological Deductions (1 -> 2 -> 3)!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let torus_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::torus(0.75, 0.08, 32, 14));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let mut graph = ForensicCausalGraph::new();
        let ambient_k = 293.0;
        let actor = 0xCA5E_0035_u64;

        // 1. Entry window mud scuff (120 s ago, 50% moisture remaining):
        let _ = graph.record_trace(
            Vec3::new(-3.4, 0.15, 0.0),
            actor,
            ForensicTraceKind::SubstanceTransfer {
                substance_tag: "BasaltMud",
                contact_impulse_ns: 410.0,
                decay_half_life_s: 120.0,
                remaining_fraction_01: 0.50,
            },
        );
        // 2. Vault lock cryo-shattered at 82 K (75 s ago):
        let _ = graph.record_trace(
            Vec3::new(0.0, 0.85, 0.0),
            actor,
            ForensicTraceKind::BrittleCryoFracture {
                fracture_kelvin: 82.0,
                recorded_age_s: 75.0,
            },
        );
        // 3. Dropped thermal cutter still cooling via Newton's Law (30 s ago):
        let t_30s = ambient_k + 90.0 * (-0.02_f32 * 30.0).exp();
        let _ = graph.record_trace(
            Vec3::new(3.4, 0.45, 0.0),
            actor,
            ForensicTraceKind::ThermalResidual {
                measured_kelvin: t_30s,
                initial_delta_kelvin: 90.0,
                cooling_rate_s_inv: 0.02,
            },
        );

        let chain = graph.reconstruct_timeline(300.0, ambient_k);
        assert_eq!(chain.len(), 3);
        assert!((chain[0].estimated_age_s - 120.0).abs() < 0.25);
        assert!((chain[2].estimated_age_s - 30.0).abs() < 0.25);
        assert!(chain[2].predecessor_trace_id.is_some());

        // 3D physical evidence stations (Ki = Mud Scuff, Sho = Cryo Lock, Ten = Cooling Torch):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.4, 0.12, 0.0),
            Vec3::new(1.1, 0.12, 0.8),
            box_mesh,
            Color::BROWN,
            0.05,
            0.85,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.75, 0.0),
            Vec3::new(0.95, 1.5, 0.95),
            box_mesh,
            Color::SKYBLUE,
            0.35,
            0.20,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(3.4, 0.35, 0.0),
            Vec3::new(0.85, 0.32, 0.45),
            box_mesh,
            Color::ORANGE,
            0.92,
            0.22,
        );
        let scanner_halo = ctx.spawn_pbr_prop(
            Vec3::new(chain[0].position.x, 0.15, 0.0),
            Vec3::ONE,
            torus_mesh,
            Color::GOLD,
            0.95,
            0.14,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Step 1 (Oldest · t - 120 s)",
                format!(
                    "{} · Conf {:.0}%",
                    chain[0].summary_tag,
                    chain[0].confidence_01 * 100.0
                ),
            ),
            TelemetryMetric::text(
                "Step 2 (Middle · t - 75 s)",
                format!("{} · Linked to #0", chain[1].summary_tag),
            ),
            TelemetryMetric::gauge(
                "Step 3 (Newest · Newton Cooling)",
                format!(
                    "Age {:.1} s · Conf {:.0}%",
                    chain[2].estimated_age_s,
                    chain[2].confidence_01 * 100.0
                ),
                chain[2].confidence_01,
            ),
        ];

        (
            Self {
                chain,
                focus_idx: 0,
                scanner_halo,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.focus_idx = (self.focus_idx + 1) % self.chain.len();
        let ev = self.chain[self.focus_idx];
        if let Some(tr) = ctx.world.transforms.get_mut(self.scanner_halo) {
            tr.position = Vec3::new(ev.position.x, 0.18, ev.position.z);
        }
        ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
            Vec3::new(ev.position.x, 0.0, ev.position.z),
            5.0,
            0.85,
        ));
        ctx.play_sfx_3d(AudioClipId::MODAL_GLASS, ev.position, Vec3::ZERO, -3.5);
        metrics[2] = TelemetryMetric::gauge(
            "Ketsu · Active Forensic Focus",
            format!(
                "Clue #{}: {} (t - {:.0} s · {:.0}%)",
                self.focus_idx + 1,
                ev.summary_tag,
                ev.estimated_age_s,
                ev.confidence_01 * 100.0
            ),
            ev.confidence_01,
        );
    }
}

fn main() {
    run_primitive_demo::<ForensicDemo>();
}
