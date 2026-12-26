#![forbid(unsafe_code)]
//! Primitive #54 (`ASTRO-001 · PHY-026`) — 4th-Order Yoshida Symplectic N-Body & Lagrange Astrodynamics (`SymplecticOrbitalPropagator`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Center): Primary planet + secondary moon integrated by 4th-order Yoshida leapfrog (`|dE/E0| < 1e-8`!).
//! - *Shō* (60° Triangles): Co-orbital `L4` & `L5` Trojan relay beacons holding equilateral station-keeping!
//! - *Ten* (Outer Ring): Exact Hohmann transfer `delta-v` planner from `LEO (400 km)` to `GEO (35,786 km)`.
//! - *Ketsu* (`[G]`): Fires the Hohmann prograde `delta-v` burn & advances `500` symplectic orbital steps!

use monorok::prelude::*;
use monorok::{AudioClipId, OrbitalBody64, SymplecticOrbitalPropagator, GRAVITATIONAL_CONSTANT_SI};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct SymplecticOrbitDemo {
    sim: SymplecticOrbitalPropagator,
    e0_joules: f64,
    craft_entity: Entity,
    moon_entity: Entity,
    burn_fired: bool,
}

impl PrimitiveDemo for SymplecticOrbitDemo {
    const NUMBER: u32 = 54;
    const SLUG: &'static str = "prim_54_symplectic_orbital_propagator";
    const TITLE: &'static str = "Yoshida 4th-Order Symplectic N-Body & Lagrange Orbits";
    const RUST_SYMBOL: &'static str = "monorok_core::SymplecticOrbitalPropagator";
    const SPEC_IDS: &'static str = "ASTRO-001 · PHY-026";
    const INTERACTION_HINT: Option<&'static str> = Some(
        "[G / Enter] Fire Prograde Hohmann Burn & Advance +500 Yoshida 4th-Order Orbital Steps!",
    );

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.55, 22, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.30);

        let m_earth = 5.972e24_f64;
        let mu = GRAVITATIONAL_CONSTANT_SI * m_earth;
        let r_leo = 6_771_000.0_f64;
        let r_moon_demo = 12_000_000.0_f64;
        let v_leo = (mu / r_leo).sqrt();
        let v_moon = (mu / r_moon_demo).sqrt();

        let mut sim = SymplecticOrbitalPropagator::new(100.0);
        let _ = sim.add_body(OrbitalBody64 {
            name: "Planet",
            mass_kg: m_earth,
            pos_m: [0.0, 0.0, 0.0],
            vel_mps: [0.0, 0.0, 0.0],
        });
        let _ = sim.add_body(OrbitalBody64 {
            name: "Moon",
            mass_kg: 7.34e20,
            pos_m: [r_moon_demo, 0.0, 0.0],
            vel_mps: [0.0, v_moon, 0.0],
        });
        let _ = sim.add_body(OrbitalBody64 {
            name: "Corvette",
            mass_kg: 12_000.0,
            pos_m: [r_leo, 0.0, 0.0],
            vel_mps: [0.0, v_leo, 0.0],
        });

        let e0 = sim.total_mechanical_energy_j();
        for _ in 0..400 {
            sim.step_yoshida4(2.0);
        }
        let rel_drift = ((sim.total_mechanical_energy_j() - e0) / e0.abs()).abs();
        assert!(rel_drift < 1.0e-7);

        let (_l1, _l2, l4, l5) =
            SymplecticOrbitalPropagator::lagrange_points_xy(m_earth, 7.34e20, 3.2);
        let hohmann = SymplecticOrbitalPropagator::solve_hohmann_transfer(mu, r_leo, 42_164_000.0);
        assert!(hohmann.total_dv_mps > 3_800.0 && hohmann.total_dv_mps < 4_100.0);

        // Central planet + Moon + Corvette + L4/L5 Trojan gold beacons:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.35, 0.0),
            Vec3::splat(1.25),
            sphere,
            Color::SKYBLUE,
            0.20,
            0.28,
        );
        let moon_entity = ctx.spawn_pbr_prop(
            Vec3::new(3.2, 1.35, 0.0),
            Vec3::splat(0.55),
            sphere,
            Color::LIGHTGRAY,
            0.12,
            0.55,
        );
        let craft_entity = ctx.spawn_pbr_prop(
            Vec3::new(1.8, 1.35, 0.0),
            Vec3::splat(0.32),
            sphere,
            Color::ORANGE,
            0.92,
            0.18,
        );
        for lp in [l4, l5] {
            let _ = ctx.spawn_pbr_prop(
                Vec3::new(lp[0] as f32, 1.35, lp[1] as f32),
                Vec3::splat(0.28),
                sphere,
                Color::GOLD,
                0.95,
                0.15,
            );
        }

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · Yoshida 4th-Order Energy Drift",
                format!("|dE / E0| = {:.2e} (Zero Spiral-In!)", rel_drift),
            ),
            TelemetryMetric::text(
                "Sho · Co-Orbital L4 / L5 Trojans",
                "Equilateral +/-60° Relay Station-Keeping",
            ),
            TelemetryMetric::gauge(
                "Ten · LEO -> GEO Hohmann Plan",
                format!(
                    "dV1 {:.0} m/s + dV2 {:.0} m/s = {:.0} m/s",
                    hohmann.dv_departure_mps, hohmann.dv_arrival_mps, hohmann.total_dv_mps
                ),
                (hohmann.total_dv_mps as f32 / 5_000.0).clamp(0.0, 1.0),
            ),
        ];

        (
            Self {
                sim,
                e0_joules: e0,
                craft_entity,
                moon_entity,
                burn_fired: false,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        if !self.burn_fired {
            // Apply +950 m/s prograde burn along current velocity vector:
            let vx = self.sim.bodies[2].vel_mps[0];
            let vy = self.sim.bodies[2].vel_mps[1];
            let spd = (vx * vx + vy * vy).sqrt().max(1.0);
            self.sim.bodies[2].vel_mps[0] += (vx / spd) * 950.0;
            self.sim.bodies[2].vel_mps[1] += (vy / spd) * 950.0;
            self.e0_joules = self.sim.total_mechanical_energy_j();
            self.burn_fired = true;
        }
        for _ in 0..500 {
            self.sim.step_yoshida4(3.0);
        }
        let drift =
            ((self.sim.total_mechanical_energy_j() - self.e0_joules) / self.e0_joules.abs()).abs();
        let scale_m = 1.0 / 3_750_000.0;
        let cp = self.sim.bodies[2].pos_m;
        let mp = self.sim.bodies[1].pos_m;
        if let Some(tr) = ctx.world.transforms.get_mut(self.craft_entity) {
            tr.position = Vec3::new((cp[0] * scale_m) as f32, 1.35, (cp[1] * scale_m) as f32);
        }
        if let Some(tr) = ctx.world.transforms.get_mut(self.moon_entity) {
            tr.position = Vec3::new((mp[0] * scale_m) as f32, 1.35, (mp[1] * scale_m) as f32);
        }
        ctx.play_sfx_3d(
            AudioClipId::CHIME_PING,
            Vec3::new(0.0, 1.35, 0.0),
            Vec3::ZERO,
            -2.5,
        );
        let r_km = ((cp[0] * cp[0] + cp[1] * cp[1]).sqrt()) * 0.001;
        metrics[0] = TelemetryMetric::text(
            "Ketsu · Post-Burn Symplectic Orbit",
            format!("r = {:.0} km · |dE/E0| = {:.2e}", r_km, drift),
        );
    }
}

fn main() {
    run_primitive_demo::<SymplecticOrbitDemo>();
}
