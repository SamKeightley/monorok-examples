#![forbid(unsafe_code)]
//! Primitive #29 (`SER-004`) — Topology-Invariant Semantic Causal Save Algebra (`LandmarkSaveJournal`).

use std::f32::consts::FRAC_PI_2;

use monorok::prelude::*;
use monorok::scene::LandmarkSaveJournal;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct HomomorphicSaveDemo;

impl PrimitiveDemo for HomomorphicSaveDemo {
    const NUMBER: u32 = 29;
    const SLUG: &'static str = "prim_29_homomorphic_save_journal";
    const TITLE: &'static str = "Topology-Invariant Semantic Causal Save Algebra";
    const RUST_SYMBOL: &'static str = "monorok_scene::LandmarkSaveJournal";
    const SPEC_IDS: &'static str = "SER-004";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(16.0, 12.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let relic_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::trefoil_knot(0.45, 0.10, 64, 14));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        // 1. Original v1.0 level: VaultTable at (-2.5, 0.0, 0.0), player leaves KeyRelic at (-1.5, 0.9, 0.0):
        let mut scene_v1 = Scene::new(SceneId(1), "CitadelVault_v1", "levels/vault.mrk");
        let _ = scene_v1
            .add_child_node(0, "VaultTable", Transform::from_xyz(-2.5, 0.0, 0.0), None)
            .unwrap();

        let mut journal = LandmarkSaveJournal::new(1);
        assert!(journal.record_entity_relative_to_landmark(
            &scene_v1,
            "KeyRelic",
            Vec3::new(-1.5, 0.90, 0.0), // +1.0 m local +X from VaultTable!
            Quat::IDENTITY,
            Vec3::splat(0.25),
            "VaultTable",
        ));
        journal.record_quest_int("vault_cleared", 1);

        let mrksave_bytes = journal.encode_bytes();
        assert!(mrksave_bytes.len() < 8_192);

        // 2. Level designer ships Patch v1.1: moves VaultTable to (+2.2, 0.0, 0.0), rotates it +90 deg around Y,
        //    AND thickens the tabletop from y = 0.65 up to y = 1.05 m!
        let mut scene_v2 = Scene::new(SceneId(1), "CitadelVault_v2_Patched", "levels/vault.mrk");
        let _ = scene_v2
            .add_child_node(
                0,
                "VaultTable",
                Transform::from_xyz(2.2, 0.0, 0.0).with_rotation_y(FRAC_PI_2),
                None,
            )
            .unwrap();
        let thickened_table_aabb = (Vec3::new(1.0, 0.0, -1.6), Vec3::new(3.4, 1.05, 1.6));

        let decoded = LandmarkSaveJournal::decode_bytes(&mrksave_bytes).expect("valid .mrksave");
        let mut restored_world = World::new();
        let report = decoded.apply_to_redesigned_scene(
            &scene_v2,
            &mut restored_world,
            &[thickened_table_aabb],
        );

        assert!(report.unresolved_landmarks.is_empty());
        assert_eq!(report.depenetrated_adjustments, 1);
        let (_, _, new_pos) = report.spawned_entities[0];
        // +1.0 m local +X rotated +90 deg around Y becomes -1.0 m world Z -> (2.2, >= 1.30, -1.0)!
        assert!((new_pos.x - 2.2).abs() < 0.05 && (new_pos.z - (-1.0)).abs() < 0.05);
        assert!(new_pos.y >= 1.29);

        // Render v1.0 table (left, dim) vs v1.1 rotated+thickened table & depenetrated relic (right, gold):
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.5, 0.32, 0.0),
            Vec3::new(2.2, 0.65, 1.2),
            box_mesh,
            Color::DARKGRAY,
            0.2,
            0.7,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(2.2, 0.52, 0.0),
            Vec3::new(1.4, 1.05, 2.4),
            box_mesh,
            Color::BROWN,
            0.1,
            0.65,
        );
        let _ = ctx.spawn_pbr_prop(new_pos, Vec3::ONE, relic_mesh, Color::GOLD, 0.92, 0.16);

        let metrics = vec![
            TelemetryMetric::text(
                "v1.0 -> v1.1 Map Patch",
                "Moved +4.7 m East, rotated 90 deg, +40 cm table",
            ),
            TelemetryMetric::text(
                "Re-Projected Relic Pose",
                format!(
                    "({:.2}, {:.2}, {:.2}) m (SE(3) + depenetrated!)",
                    new_pos.x, new_pos.y, new_pos.z
                ),
            ),
            TelemetryMetric::text(
                "Sealed .mrksave Size",
                format!("{} B / 8,192 B budget (FNV-64 sealed)", mrksave_bytes.len()),
            ),
            TelemetryMetric::gauge(
                "Save Survival Across Patches",
                "100% zero-embed restore",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<HomomorphicSaveDemo>();
}
