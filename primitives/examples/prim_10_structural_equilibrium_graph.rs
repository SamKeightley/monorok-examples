#![forbid(unsafe_code)]
//! Primitive #10 (`PHY-014`) — Progressive Structural Load-Path & Collapse Graph (`StructuralEquilibriumGraph`).

use monorok::prelude::*;
use monorok::{GpuEntropySharcCell, StructuralEquilibriumGraph, StructuralMember};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct StructuralCollapseDemo;

impl PrimitiveDemo for StructuralCollapseDemo {
    const NUMBER: u32 = 10;
    const SLUG: &'static str = "prim_10_structural_equilibrium_graph";
    const TITLE: &'static str = "Progressive Structural Load-Path & Collapse Graph";
    const RUST_SYMBOL: &'static str = "monorok_physics::StructuralEquilibriumGraph";
    const SPEC_IDS: &'static str = "PHY-014";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        let steel = PhysicalSubstance::STRUCTURAL_STEEL;
        let concrete = PhysicalSubstance::REINFORCED_CONCRETE;
        let mut graph = StructuralEquilibriumGraph::new();

        // Two slender steel columns supporting a heavy 75-tonne reinforced-concrete bridge deck:
        let col_ext = Vec3::new(0.04, 1.6, 0.04);
        let (_left_e, left_b) = ctx.spawn_pbr_rigid_body(
            RigidBodyDesc {
                position: Vec3::new(-1.8, 1.6, 0.0),
                velocity: Vec3::ZERO,
                half_extents: col_ext,
                inv_mass: 0.0,
                restitution: 0.2,
                friction: 0.6,
            },
            ColliderShape::Box {
                half_extents: col_ext,
            },
            col_ext * 2.0,
            box_mesh,
            Color::ORANGE,
            0.85,
            0.25,
        );
        let (_right_e, right_b) = ctx.spawn_pbr_rigid_body(
            RigidBodyDesc {
                position: Vec3::new(1.8, 1.6, 0.0),
                velocity: Vec3::ZERO,
                half_extents: col_ext,
                inv_mass: 0.0,
                restitution: 0.2,
                friction: 0.6,
            },
            ColliderShape::Box {
                half_extents: col_ext,
            },
            col_ext * 2.0,
            box_mesh,
            Color::GRAY,
            0.85,
            0.25,
        );
        let deck_ext = Vec3::new(2.4, 0.55, 2.8);
        let (_deck_e, deck_b) = ctx.spawn_pbr_rigid_body(
            RigidBodyDesc {
                position: Vec3::new(0.0, 3.75, 0.0),
                velocity: Vec3::ZERO,
                half_extents: deck_ext,
                inv_mass: 0.0,
                restitution: 0.15,
                friction: 0.7,
            },
            ColliderShape::Box {
                half_extents: deck_ext,
            },
            deck_ext * 2.0,
            box_mesh,
            Color::LIGHTGRAY,
            0.05,
            0.75,
        );

        let m_left = graph.add_member(StructuralMember::from_box_body(
            left_b,
            Vec3::new(-1.8, 1.6, 0.0),
            col_ext,
            steel,
            true,
        ));
        let _m_right = graph.add_member(StructuralMember::from_box_body(
            right_b,
            Vec3::new(1.8, 1.6, 0.0),
            col_ext,
            steel,
            true,
        ));
        let m_deck = graph.add_member(StructuralMember::from_box_body(
            deck_b,
            Vec3::new(0.0, 3.75, 0.0),
            deck_ext,
            concrete,
            false,
        ));
        graph.set_extra_live_load_n(m_deck, 420_000.0);
        let _ = graph.auto_connect_touching_members(0.08);

        // 1. At ambient 293 K, both columns carry the 1.14 MN slab at static inv_mass == 0:
        let mut phys = ctx.physics().unwrap().fork_lightweight();
        let intact_report = graph.solve_and_trigger_collapse(9.81, &mut phys);
        assert!(intact_report.collapsed_bodies.is_empty());

        // 2. Superheat left column to 1,480 K -> Eurocode-3 Euler buckling cascades onto right column & roof!
        graph.set_member_entropy(
            m_left,
            GpuEntropySharcCell {
                temperature_k: 1_480.0,
                ..Default::default()
            },
        );
        let collapse_report = graph.solve_and_trigger_collapse(9.81, &mut phys);
        assert_eq!(collapse_report.collapsed_bodies.len(), 3);

        let metrics = vec![
            TelemetryMetric::text(
                "Ambient 293 K Equilibrium",
                "Intact (0 solver cost, inv_mass = 0)",
            ),
            TelemetryMetric::text(
                "Fire-Softened Left Pillar",
                "1,480 K -> Euler buckling P_crit(T) drop",
            ),
            TelemetryMetric::text(
                "Progressive Domino Cascade",
                format!(
                    "{} members promoted to 6-DOF dynamic ({} waves)",
                    collapse_report.collapsed_bodies.len(),
                    collapse_report.cascade_iterations
                ),
            ),
            TelemetryMetric::gauge("Floating Roof Prevention", "100% load-path verified", 1.0),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<StructuralCollapseDemo>();
}
