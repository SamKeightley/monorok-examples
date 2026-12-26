#![forbid(unsafe_code)]
//! Primitive #61 (`ASTRO-008 · PHY-032`) — Hypervelocity (`10.5 km/s`) Whipple-Shield Spallation (`WhippleHypervelocitySpall`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Lightweight `0.20 cm + 15 cm gap + 0.48 cm` Whipple shield **vaporizing** a `1.1 cm` `10.5 km/s` slug (`0` hull perforation!).
//! - *Shō* (Right): Heavier `1.00 cm` solid monolithic plate perforated cleanly (`38` lethal interior spall fragments!).
//! - *Ten* (Orbital Ring): Gabbard Keplerian debris cloud re-converging at the antipodal pinch point in `T_orbit / 2` (`~2,776 s`).
//! - *Ketsu* (`[G]`): Fires `10.5 km/s` vs `2.2 km/s` (slow kinetic regime where Whipple stops vaporizing!) slugs!

use monorok::prelude::*;
use monorok::{AudioClipId, WhippleHypervelocitySpall};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct WhippleDemo {
    slug_marker: Entity,
    spall_cloud: Entity,
    slow_kinetic_mode: bool,
}

impl PrimitiveDemo for WhippleDemo {
    const NUMBER: u32 = 61;
    const SLUG: &'static str = "prim_61_whipple_hypervelocity_spall";
    const TITLE: &'static str = "Hypervelocity Whipple-Shield Vaporization & Spall";
    const RUST_SYMBOL: &'static str = "monorok_core::WhippleHypervelocitySpall";
    const SPEC_IDS: &'static str = "ASTRO-008 · PHY-032";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Toggle Projectile Velocity: 10.5 km/s Vaporizing Orbital Debris <-> 2.2 km/s Slow Slug!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.38, 16, 22));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.34);

        let mu_earth = 3.986e14_f64;
        let r_leo = 6_771_000.0_f64;
        let whipple = WhippleHypervelocitySpall::STUFFED_WHIPPLE_SHIELD
            .evaluate_impact(1.1, 2.7, 10.5, r_leo, mu_earth);
        let mono = WhippleHypervelocitySpall::MONOLITHIC_SOLID_PLATE
            .evaluate_impact(1.1, 2.7, 10.5, r_leo, mu_earth);

        assert!(whipple.bumper_vaporized_projectile && !whipple.rear_hull_perforated);
        assert!(mono.rear_hull_perforated && mono.interior_spall_fragments > 20);

        // Ki (Left): Spaced Whipple outer bumper + 15cm standoff + intact rear bulkhead:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.4, 1.2, 0.65),
            Vec3::new(2.0, 2.0, 0.08),
            cube,
            Color::GOLD,
            0.92,
            0.20,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.4, 1.2, -0.35),
            Vec3::new(2.0, 2.0, 0.16),
            cube,
            Color::LIGHTGRAY,
            0.88,
            0.25,
        );

        // Sho (Right): Thick monolithic plate + spall debris cone behind it:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(2.4, 1.2, 0.15),
            Vec3::new(2.0, 2.0, 0.32),
            cube,
            Color::DARKGRAY,
            0.86,
            0.30,
        );
        let spall_cloud = ctx.spawn_pbr_prop(
            Vec3::new(2.4, 1.2, -0.95),
            Vec3::splat(1.25),
            sphere,
            Color::RED,
            0.40,
            0.35,
        );
        let slug_marker = ctx.spawn_pbr_prop(
            Vec3::new(-2.4, 1.2, 0.15),
            Vec3::splat(0.75),
            sphere,
            Color::SKYBLUE,
            0.20,
            0.18,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Spaced Whipple (0.68cm Al)",
                format!(
                    "10.5 km/s Vaporized! Perforated={} (0 Spall)",
                    whipple.rear_hull_perforated
                ),
            ),
            TelemetryMetric::gauge(
                "Sho · Solid Plate (1.00cm Al)",
                format!(
                    "PERFORATED! {} Spall Shrapnel ({:.0} kJ)",
                    mono.interior_spall_fragments, mono.impact_kinetic_energy_kj
                ),
                1.0,
            ),
            TelemetryMetric::text(
                "Ten · Gabbard Orbital Pinch Node",
                format!(
                    "Debris Cloud Re-Crosses Orbit in {:.1} min!",
                    whipple.debris_antipodal_return_s / 60.0
                ),
            ),
        ];

        (
            Self {
                slug_marker,
                spall_cloud,
                slow_kinetic_mode: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.slow_kinetic_mode = !self.slow_kinetic_mode;
        let v_kms = if self.slow_kinetic_mode { 2.2 } else { 10.5 };
        let w = WhippleHypervelocitySpall::STUFFED_WHIPPLE_SHIELD.evaluate_impact(
            1.1,
            2.7,
            v_kms,
            6_771_000.0,
            3.986e14,
        );
        if let Some(tr) = ctx.world.transforms.get_mut(self.slug_marker) {
            tr.position.z = if w.rear_hull_perforated { -1.1 } else { 0.15 };
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.spall_cloud) {
            tr.scale = Vec3::splat(if self.slow_kinetic_mode { 0.65 } else { 1.35 });
        }
        ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
            Vec3::new(-2.4, 0.05, 0.0),
            9.0,
            0.95,
        ));
        ctx.play_sfx_3d(
            AudioClipId::MODAL_METAL,
            Vec3::new(-2.4, 1.2, 0.0),
            Vec3::ZERO,
            -2.0,
        );
        metrics[0] = TelemetryMetric::gauge(
            "Ketsu · Christiansen Ballistic Paradox",
            format!(
                "{:.1} km/s -> Vaporized={} · Whipple Perforated={}!",
                v_kms, w.bumper_vaporized_projectile, w.rear_hull_perforated
            ),
            if w.rear_hull_perforated { 1.0 } else { 0.12 },
        );
    }
}

fn main() {
    run_primitive_demo::<WhippleDemo>();
}
