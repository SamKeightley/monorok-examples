#![forbid(unsafe_code)]
//! Primitive #45 (`REN-H21`) — Eikonal Atmospheric & Dense-Gas Mirage Ray Tracer (`MirageRefractiveGradient`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Isothermal `295 K` tarmac (`0.00 mrad` straight Euclidean sightline).
//! - *Shō* (Center): `+65 K` superheated basalt burner bending grazing rays upward (`mirage_concealed_ground = true`!).
//! - *Ten* (Right): Invisible dense `SF6` gas pocket refracting a targeting laser beam off-target.
//! - *Ketsu* (`[G]`): Cycles Burner Heat (`+65 K Inferior Mirage` -> `-35 K Arctic Looming` -> `Dense Gas Plume`)!

use monorok::prelude::*;
use monorok::{AudioClipId, MirageRefractiveGradient};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct MirageDemo {
    field: MirageRefractiveGradient,
    ray_marker: Entity,
    burner_plate: Entity,
    mode: u8,
}

impl PrimitiveDemo for MirageDemo {
    const NUMBER: u32 = 45;
    const SLUG: &'static str = "prim_45_mirage_refractive_gradient";
    const TITLE: &'static str = "Eikonal Atmospheric & Dense-Gas Refractive Mirage";
    const RUST_SYMBOL: &'static str = "monorok_core::MirageRefractiveGradient";
    const SPEC_IDS: &'static str = "REN-H21";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Cycle Thermal Gradient: +65 K Desert Mirage -> -35 K Fata Morgana -> SF6 Gas Lens!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cube = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.32, 16, 24));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.32);

        let iso_field = MirageRefractiveGradient {
            surface_delta_kelvin: 0.0,
            ..MirageRefractiveGradient::default()
        };
        let hot_field = MirageRefractiveGradient {
            surface_delta_kelvin: 65.0,
            boundary_scale_height_m: 0.40,
            ..MirageRefractiveGradient::default()
        };
        let gas_field = MirageRefractiveGradient {
            surface_delta_kelvin: 0.0,
            gas_pocket_center: Some(Vec3::new(0.0, 1.0, -4.0)),
            gas_pocket_radius_m: 1.4,
            gas_pocket_dn: 0.000_85,
            ..MirageRefractiveGradient::default()
        };

        let origin = Vec3::new(0.0, 0.35, 4.0);
        let graze_dir = Vec3::new(0.0, -0.015, -1.0).normalize_or_zero();
        let r_iso = iso_field.trace_eikonal_ray(origin, graze_dir, 24.0, 64);
        let r_hot = hot_field.trace_eikonal_ray(origin, graze_dir, 24.0, 64);
        let r_gas = gas_field.trace_eikonal_ray(
            Vec3::new(0.5, 1.0, 4.0),
            Vec3::new(0.0, 0.0, -1.0),
            16.0,
            48,
        );

        assert!(r_iso.angular_deflection_mrad < 0.05);
        assert!(r_hot.mirage_concealed_ground && r_hot.angular_deflection_mrad > 1.0);
        assert!(r_gas.angular_deflection_mrad > 0.5);

        // Ki (Left): Cool reference calibration target:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-3.4, 0.65, 0.0),
            Vec3::new(1.1, 1.3, 0.35),
            cube,
            Color::LIGHTGRAY,
            0.25,
            0.40,
        );

        // Sho (Center): Superheated basalt tarmac strip + elevated refracted apparent image sphere:
        let burner_plate = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.08, 0.0),
            Vec3::new(2.2, 0.14, 5.2),
            cube,
            Color::ORANGE,
            0.35,
            0.45,
        );
        let ray_marker = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.15, -2.2),
            Vec3::ONE,
            sphere,
            Color::GOLD,
            0.92,
            0.12,
        );

        // Ten (Right): Dense SF6 optical gas lens containment ring:
        let glass_mat = ctx
            .assets
            .register_material(RuntimeMaterialDesc::dielectric_glass(
                [0.80, 0.94, 0.98],
                1.42,
                0.05,
                0.02,
            ));
        let _ = ctx.spawn_mesh_with_material(
            Vec3::new(3.4, 0.95, 0.0),
            Vec3::splat(1.8),
            sphere,
            glass_mat,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Isothermal Tarmac (295 K)",
                format!(
                    "{:.3} mrad Deflection (True Sightline)",
                    r_iso.angular_deflection_mrad
                ),
            ),
            TelemetryMetric::gauge(
                "Sho · +65 K Inferior Sky Mirage",
                format!(
                    "{:.2} mrad Upward Bend · Ground Cloaked = {}",
                    r_hot.angular_deflection_mrad, r_hot.mirage_concealed_ground
                ),
                (r_hot.angular_deflection_mrad / 12.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · Invisible SF6 Gas Plume",
                format!(
                    "{:.2} mrad Laser Spoof Deflection",
                    r_gas.angular_deflection_mrad
                ),
                (r_gas.angular_deflection_mrad / 8.0).clamp(0.0, 1.0),
            ),
        ];

        (
            Self {
                field: hot_field,
                ray_marker,
                burner_plate,
                mode: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.mode = (self.mode + 1) % 3;
        let (dk, gas_dn, marker_y, label) = match self.mode {
            1 => (
                -35.0,
                0.0,
                0.42,
                "-35 K Arctic Inversion · Superior Looming!",
            ),
            2 => (
                15.0,
                0.001_4,
                1.65,
                "Dense SF6 Plume · Heavy Laser Refraction!",
            ),
            _ => (
                65.0,
                0.0,
                1.15,
                "+65 K Basalt Mirage · Prone Scout Cloaked!",
            ),
        };
        self.field.surface_delta_kelvin = dk;
        self.field.gas_pocket_center = if gas_dn > 0.0 {
            Some(Vec3::new(0.2, 0.8, -2.0))
        } else {
            None
        };
        self.field.gas_pocket_dn = gas_dn;
        let res = self.field.trace_eikonal_ray(
            Vec3::new(0.0, 0.35, 4.0),
            Vec3::new(0.0, -0.015, -1.0).normalize_or_zero(),
            24.0,
            64,
        );
        if let Some(tr) = ctx.world.transforms.get_mut(self.ray_marker) {
            tr.position.y = marker_y;
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.burner_plate) {
            tr.scale.y = if dk > 0.0 { 0.18 } else { 0.10 };
        }
        ctx.play_sfx_3d(
            AudioClipId::MODAL_GLASS,
            Vec3::new(0.0, 1.0, -2.0),
            Vec3::ZERO,
            -3.5,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Eikonal Ray Trace",
            format!("{} ({:.2} mrad)", label, res.angular_deflection_mrad),
            (res.angular_deflection_mrad / 12.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<MirageDemo>();
}
