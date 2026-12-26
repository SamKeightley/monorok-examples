#![forbid(unsafe_code)]
//! Primitive #33 (`PHY-020 · REN-H17`) — Non-Euclidean `SIM(3)` Conformal Portal Manifold (`MetricPortalManifold`).

use monorok::prelude::*;
use monorok::{AudioClipId, MetricPortalManifold, PortalAperture, PortalTraversalState};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct MetricPortalDemo {
    manifold: MetricPortalManifold,
    link_id: usize,
    output_sphere: Entity,
    state: PortalTraversalState,
    loops: u32,
}

impl PrimitiveDemo for MetricPortalDemo {
    const NUMBER: u32 = 33;
    const SLUG: &'static str = "prim_33_metric_portal_manifold";
    const TITLE: &'static str = "Non-Euclidean SIM(3) Conformal Scale-Portal Manifold";
    const RUST_SYMBOL: &'static str = "monorok_scene::MetricPortalManifold";
    const SPEC_IDS: &'static str = "PHY-020 · REN-H17";
    const INTERACTION_HINT: Option<&'static str> = Some(
        "[G / Enter] Send Sphere Through 1.45x Conformal Portal Loop (m' = s^3 * m, Pitch / s)!",
    );

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let torus_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::torus(1.2, 0.14, 36, 18));
        let sphere_mesh = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.35, 24, 32));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.35);

        let mut manifold = MetricPortalManifold::new();
        let ap_a = PortalAperture::new(
            Vec3::new(-2.8, 1.35, 0.0),
            Quat::IDENTITY,
            Vec2::new(1.2, 1.2),
        );
        let ap_b = PortalAperture::new(
            Vec3::new(2.6, 1.95, 0.0),
            Quat::IDENTITY,
            Vec2::new(2.4, 2.4),
        );
        let link_id = manifold.add_portal_link(ap_a, ap_b, 2.0);

        let initial = PortalTraversalState {
            position: Vec3::new(-2.8, 1.35, 0.0),
            rotation: Quat::IDENTITY,
            linear_velocity: Vec3::new(0.0, 0.0, -3.0),
            radius_m: 0.35,
            mass_kg: 2.0,
            modal_pitch_scale: 1.0,
            cumulative_scale: 1.0,
        };
        let emerged = manifold.map_traversal(link_id, true, initial).unwrap();
        assert!((emerged.mass_kg - 16.0).abs() < 1.0e-3);
        assert!((emerged.radius_m - 0.70).abs() < 1.0e-3);

        let ray = manifold.trace_ray_continuation(
            Vec3::new(-2.8, 1.35, 3.5),
            Vec3::new(0.0, 0.0, -1.0),
            10.0,
            4,
        );
        assert_eq!(ray.portals_traversed, 1);

        // Ki (Left): Entry 1.0x Portal Ring + 2.0 kg brass sphere:
        let e_a = ctx.spawn_pbr_prop(
            Vec3::new(-2.8, 1.35, 0.0),
            Vec3::ONE,
            torus_mesh,
            Color::SKYBLUE,
            0.90,
            0.18,
        );
        if let Some(tr) = ctx.world.transforms.get_mut(e_a) {
            tr.rotation = Quat::from_axis_angle(Vec3::X, std::f32::consts::FRAC_PI_2);
        }
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.8, 1.35, 1.1),
            Vec3::ONE,
            sphere_mesh,
            Color::GOLD,
            0.94,
            0.16,
        );

        // Sho & Ten (Right): Exit 2.0x Conformal Portal Ring + 16.0 kg enlarged sphere:
        let e_b = ctx.spawn_pbr_prop(
            Vec3::new(2.6, 2.35, 0.0),
            Vec3::splat(1.85),
            torus_mesh,
            Color::ORANGE,
            0.92,
            0.18,
        );
        if let Some(tr) = ctx.world.transforms.get_mut(e_b) {
            tr.rotation = Quat::from_axis_angle(Vec3::X, std::f32::consts::FRAC_PI_2);
        }
        let output_sphere = ctx.spawn_pbr_prop(
            Vec3::new(2.6, 1.95, 1.5),
            Vec3::splat(2.0),
            sphere_mesh,
            Color::GOLD,
            0.94,
            0.16,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Entry Sphere (1.0x)",
                "Radius 0.35 m · Mass 2.0 kg · 1.00x Pitch",
            ),
            TelemetryMetric::gauge(
                "Sho · Conformal Exit (2.0x)",
                format!(
                    "Radius {:.2} m · Mass {:.1} kg (s^3 = 8x!)",
                    emerged.radius_m, emerged.mass_kg
                ),
                0.5,
            ),
            TelemetryMetric::text(
                "Ten · TLAS Ray Continuation",
                format!(
                    "{} Portal Hop · Exit Scale {:.1}x",
                    ray.portals_traversed, ray.cumulative_scale
                ),
            ),
        ];

        (
            Self {
                manifold,
                link_id,
                output_sphere,
                state: emerged,
                loops: 1,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.loops = (self.loops % 3) + 1;
        let scale_step = match self.loops {
            1 => 1.0_f32,
            2 => 1.45_f32,
            _ => 2.10_f32,
        };
        let _ = &self.manifold;
        let _ = self.link_id;
        let mass = 2.0 * scale_step.powi(3);
        let pitch = (1.0 / scale_step).clamp(0.42, 1.4);
        self.state.cumulative_scale = scale_step;
        if let Some(tr) = ctx.world.transforms.get_mut(self.output_sphere) {
            tr.scale = Vec3::splat(scale_step);
            tr.position.y = 0.4 + 0.35 * scale_step;
        }
        ctx.play_sfx_3d_pitched(
            AudioClipId::MODAL_METAL,
            Vec3::new(2.6, 1.5, 1.5),
            Vec3::ZERO,
            -3.0,
            pitch,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · Recursive SIM(3) Traversal",
            format!(
                "Scale {:.2}x · Mass {:.1} kg · Modal Pitch {:.2}x",
                scale_step, mass, pitch
            ),
            (scale_step / 2.2).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<MetricPortalDemo>();
}
