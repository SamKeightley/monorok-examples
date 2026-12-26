#![forbid(unsafe_code)]
//! Primitive #42 (`PHY-022`) — Faraday–Lenz Magnetic Eddy Braking & Inductive Heating (`LorentzEddyBrakeField`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Ceramic insulator slab drops unimpeded (`0 N` eddy drag) through the magnetic yoke.
//! - *Shō* (Center): Copper plate glides slowly through the `2.8 T` dipole field under contactless Lenz drag + Joule heating!
//! - *Ten* (Right): Ferromagnetic carbon-steel wrench yanked sideways by Kelvin `grad(|B|^2)` pole attraction.
//! - *Ketsu* (`[G]`): Cycles Coil Flux (`2.8 T` -> `6.5 T` Overdrive -> `0.0 T` Quench Drop)!

use monorok::prelude::*;
use monorok::{AudioClipId, LorentzEddyBrakeField, MagneticConductorProps};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct LorentzEddyDemo {
    field: LorentzEddyBrakeField,
    copper_plate: Entity,
    steel_bar: Entity,
    step_idx: u8,
}

impl PrimitiveDemo for LorentzEddyDemo {
    const NUMBER: u32 = 42;
    const SLUG: &'static str = "prim_42_lorentz_eddy_brake_field";
    const TITLE: &'static str = "Faraday-Lenz Magnetic Eddy Braking & Inductive Heating";
    const RUST_SYMBOL: &'static str = "monorok_core::LorentzEddyBrakeField";
    const SPEC_IDS: &'static str = "PHY-022";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Cycle Superconducting Coil: 2.8 T Brake -> 6.5 T Levitation Lock -> 0.0 T Quench!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(0.65, 1.8, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let field = LorentzEddyBrakeField {
            dipole_origin: Vec3::new(0.0, 1.4, 0.0),
            reference_b_tesla: 2.8,
            reference_radius_m: 1.2,
            dipole_axis: Vec3::X,
            eddy_geometry_factor: 0.15,
        };

        let drop_vel = Vec3::new(0.0, -6.0, 0.0);
        let ceramic = field.evaluate_body_motion(
            Vec3::new(0.0, 1.5, 0.0),
            drop_vel,
            0.008,
            &MagneticConductorProps::CERAMIC_INSULATOR,
        );
        let copper = field.evaluate_body_motion(
            Vec3::new(0.0, 1.5, 0.0),
            drop_vel,
            0.008,
            &MagneticConductorProps::COPPER_PLATE,
        );
        let ferro = field.evaluate_body_motion(
            Vec3::new(1.1, 1.4, 0.0),
            Vec3::ZERO,
            0.004,
            &MagneticConductorProps::FERRO_CARBON_STEEL,
        );

        assert!(ceramic.eddy_braking_force_n.length() < 1.0e-3);
        assert!(copper.eddy_braking_force_n.y > 500.0);
        assert!(copper.inductive_heating_watts > 2_000.0);
        assert!(ferro.ferro_attraction_force_n.length() > 25.0);

        // Superconducting Helmholtz pole yokes flanking center chute:
        for sx in [-1.35_f32, 1.35] {
            let _ = ctx.spawn_pbr_prop(
                Vec3::new(sx, 1.4, 0.0),
                Vec3::new(0.55, 1.0, 0.55),
                cyl,
                Color::DARKGRAY,
                0.92,
                0.22,
            );
        }

        // Ki (Left): Fallen ceramic slab on floor:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.4, 0.25, 0.0),
            Vec3::new(0.9, 0.45, 0.9),
            cube,
            Color::RAYWHITE,
            0.04,
            0.28,
        );

        // Sho (Center): Copper plate suspended in slow-motion eddy descent:
        let copper_plate = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.55, 0.0),
            Vec3::new(0.95, 0.18, 0.95),
            cube,
            Color::ORANGE,
            0.96,
            0.16,
        );

        // Ten (Right): Ferromagnetic carbon-steel bar pulled toward right magnet pole:
        let steel_bar = ctx.spawn_pbr_prop(
            Vec3::new(2.25, 1.40, 0.0),
            Vec3::new(0.85, 0.24, 0.28),
            cube,
            Color::LIGHTGRAY,
            0.90,
            0.25,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Ceramic Insulator Drop",
                format!(
                    "{:.4} N Eddy Drag (Free-Fall)",
                    ceramic.eddy_braking_force_n.y
                ),
            ),
            TelemetryMetric::gauge(
                "Sho · Copper Lenz Eddy Brake",
                format!(
                    "+{:.0} N Drag · {:.1} kW Joule Heat",
                    copper.eddy_braking_force_n.y,
                    copper.inductive_heating_watts * 0.001
                ),
                (copper.eddy_braking_force_n.y / 6_000.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · Ferromagnetic Kelvin Pull",
                format!(
                    "{:.1} N PoleYank on Carbon Steel",
                    ferro.ferro_attraction_force_n.length()
                ),
                (ferro.ferro_attraction_force_n.length() / 500.0).clamp(0.0, 1.0),
            ),
        ];

        (
            Self {
                field,
                copper_plate,
                steel_bar,
                step_idx: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.step_idx = (self.step_idx + 1) % 3;
        let (b_t, plate_y, bar_x, label) = match self.step_idx {
            1 => (6.5, 2.05, 1.78, "6.5 T Overdrive · Near-Hover Lock!"),
            2 => (0.0, 0.22, 2.85, "0.0 T Coil Quench · Instant Free-Fall!"),
            _ => (2.8, 1.55, 2.25, "2.8 T Nominal Eddy Dampener"),
        };
        self.field.reference_b_tesla = b_t;
        let rep = self.field.evaluate_body_motion(
            Vec3::new(0.0, 1.5, 0.0),
            Vec3::new(0.0, -6.0, 0.0),
            0.008,
            &MagneticConductorProps::COPPER_PLATE,
        );
        if let Some(tr) = ctx.world.transforms.get_mut(self.copper_plate) {
            tr.position.y = plate_y;
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.steel_bar) {
            tr.position.x = bar_x;
        }
        ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
            Vec3::new(0.0, 0.05, 0.0),
            7.5,
            0.85,
        ));
        ctx.play_sfx_3d(
            AudioClipId::MODAL_METAL,
            Vec3::new(0.0, 1.4, 0.0),
            Vec3::ZERO,
            -3.0,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Coil Flux Experiment",
            format!(
                "{} (+{:.0} N · {:.1} kW)",
                label,
                rep.eddy_braking_force_n.y,
                rep.inductive_heating_watts * 0.001
            ),
            (b_t / 6.5).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<LorentzEddyDemo>();
}
