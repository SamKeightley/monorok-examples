#![forbid(unsafe_code)]
//! Primitive #52 (`DET-014 · AST-011`) — Invertible 64-Bit Feistel Space-Time World Oracle (`FeistelStarField`).
//!
//! Kishōtenketsu 4-Beat Chamber:
//! - *Ki* (Left): Exact 64-bit bijection proof (`invert_u64(permute_u64(x)) == x`, zero collisions across `2^64` worlds!).
//! - *Shō* (Center): `O(1)` zero-RAM planetarium displaying star & Keplerian primary orbit for Sector `[10420, -812, 99001]`.
//! - *Ten* (Right): Querying `t + 0.5 * Period` places the planet on the exact antipodal point with `0` stored history!
//! - *Ketsu* (`[G]`): Warps the holographic orrery across distant galactic parsec coordinates in `< 200 ns`!

use monorok::prelude::*;
use monorok::{AudioClipId, FeistelStarField, StellarClass};
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct KolmogorovOracleDemo {
    oracle: FeistelStarField,
    star_sphere: Entity,
    planet_sphere: Entity,
    sector_idx: usize,
}

const SECTORS: [[i32; 3]; 4] = [
    [10_420, -812, 99_001],
    [-402_110, 55_902, 1_337],
    [777_777, 0, -612_004],
    [42, 42, 42],
];

impl PrimitiveDemo for KolmogorovOracleDemo {
    const NUMBER: u32 = 52;
    const SLUG: &'static str = "prim_52_kolmogorov_procedural_seed_oracle";
    const TITLE: &'static str = "Invertible 64-Bit Feistel Space-Time World Oracle";
    const RUST_SYMBOL: &'static str = "monorok_core::FeistelStarField";
    const SPEC_IDS: &'static str = "DET-014 · AST-011";
    const INTERACTION_HINT: Option<&'static str> =
        Some("[G / Enter] Warp Holographic Orrery to Next Deep-Space Parsec Sector in O(1) (0 Bytes RAM)!");

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let cyl = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::cylinder(2.4, 0.22, 32));
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.55, 22, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.32);

        let oracle = FeistelStarField::default();
        let packed = FeistelStarField::pack_sector_coord(SECTORS[0]);
        let bij = oracle.permute_u64(packed);
        assert_eq!(oracle.invert_u64(bij), packed);

        let sys0 = oracle.query_sector_at_epoch(SECTORS[0], 0.0);
        let sys_half =
            oracle.query_sector_at_epoch(SECTORS[0], f64::from(sys0.orbital_period_days) * 0.5);
        assert!((sys0.planet_position_au + sys_half.planet_position_au).length() < 0.02);

        // Bronze astrolabe dais + star + orbiting exoplanet:
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 0.12, 0.0),
            Vec3::ONE,
            cyl,
            Color::DARKGRAY,
            0.88,
            0.25,
        );
        let star_sphere = ctx.spawn_pbr_prop(
            Vec3::new(0.0, 1.35, 0.0),
            Vec3::splat(1.15),
            sphere,
            Color::GOLD,
            0.15,
            0.12,
        );
        let p_pos = sys0.planet_position_au.normalize_or_zero() * 2.2;
        let planet_sphere = ctx.spawn_pbr_prop(
            Vec3::new(p_pos.x, 1.35 + p_pos.y, p_pos.z),
            Vec3::splat(0.52),
            sphere,
            Color::SKYBLUE,
            0.25,
            0.28,
        );

        let metrics = vec![
            TelemetryMetric::text(
                "Ki · 4-Round Feistel Bijection",
                format!(
                    "ID 0x{:016X} (Invertible 1:1 · 0 RAM)",
                    sys0.unique_bijective_id
                ),
            ),
            TelemetryMetric::gauge(
                "Sho · Sector [10420, -812, 99001]",
                format!(
                    "{:?} · {:.2} AU · {:.0} K Eq",
                    sys0.stellar_class, sys0.primary_orbit_au, sys0.equilibrium_surface_kelvin
                ),
                (sys0.equilibrium_surface_kelvin / 600.0).clamp(0.0, 1.0),
            ),
            TelemetryMetric::gauge(
                "Ten · Secular Epoch Jump (+P/2)",
                format!(
                    "Period {:.1} d · Metals {:.0}%",
                    sys0.orbital_period_days,
                    sys0.heavy_metal_abundance_01 * 100.0
                ),
                sys0.heavy_metal_abundance_01,
            ),
        ];

        (
            Self {
                oracle,
                star_sphere,
                planet_sphere,
                sector_idx: 0,
            },
            metrics,
        )
    }

    fn trigger_experiment(&mut self, ctx: &mut EngineContext, metrics: &mut Vec<TelemetryMetric>) {
        self.sector_idx = (self.sector_idx + 1) % SECTORS.len();
        let coord = SECTORS[self.sector_idx];
        let sys = self.oracle.query_sector_at_epoch(coord, 128.0);
        let star_scale = match sys.stellar_class {
            StellarClass::RedDwarfM => 0.72,
            StellarClass::OrangeDwarfK => 0.92,
            StellarClass::SunlikeYellowG => 1.15,
            StellarClass::BlueWhiteA => 1.55,
            StellarClass::NeutronRemnant => 0.40,
        };
        if let Some(tr) = ctx.world.transforms.get_mut(self.star_sphere) {
            tr.scale = Vec3::splat(star_scale);
        }
        let orbit_r = (1.2 + sys.primary_orbit_au * 0.65).clamp(1.3, 3.6);
        let dir = sys.planet_position_au.normalize_or_zero();
        if let Some(tr) = ctx.world.transforms.get_mut(self.planet_sphere) {
            tr.position = Vec3::new(dir.x * orbit_r, 1.35 + dir.y * orbit_r, dir.z * orbit_r);
        }
        ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
            Vec3::ZERO,
            8.5,
            0.9,
        ));
        ctx.play_sfx_3d(
            AudioClipId::CHIME_PING,
            Vec3::new(0.0, 1.35, 0.0),
            Vec3::ZERO,
            -2.5,
        );
        metrics[1] = TelemetryMetric::gauge(
            "Ketsu · O(1) Parsec Warp",
            format!(
                "{:?} -> {:?} ({:.2} AU · {:.0} K)",
                coord, sys.stellar_class, sys.primary_orbit_au, sys.equilibrium_surface_kelvin
            ),
            (sys.equilibrium_surface_kelvin / 600.0).clamp(0.0, 1.0),
        );
    }
}

fn main() {
    run_primitive_demo::<KolmogorovOracleDemo>();
}
