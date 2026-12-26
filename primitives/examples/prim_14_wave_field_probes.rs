#![forbid(unsafe_code)]
//! Primitive #14 (`REN-H10 · AUD-011`) — Single-TLAS Unified Wave-Physics RT Probes (`GpuWaveProbeQuery`).

use monorok::prelude::*;
use monorok_primitive_examples::{run_primitive_demo, PrimitiveDemo, TelemetryMetric};

struct WaveFieldProbesDemo;

fn ray_aabb_hit(
    origin: Vec3,
    dir: Vec3,
    max_d: f32,
    min_b: Vec3,
    max_b: Vec3,
) -> Option<(f32, Vec3)> {
    let mut tmin = 0.0_f32;
    let mut tmax = max_d;
    let mut hit_n = Vec3::Y;
    for axis in 0..3 {
        let (o, d, b0, b1, n_neg, n_pos) = match axis {
            0 => (origin.x, dir.x, min_b.x, max_b.x, Vec3::NEG_X, Vec3::X),
            1 => (origin.y, dir.y, min_b.y, max_b.y, Vec3::NEG_Y, Vec3::Y),
            _ => (origin.z, dir.z, min_b.z, max_b.z, Vec3::NEG_Z, Vec3::Z),
        };
        if d.abs() < 1.0e-6 {
            if o < b0 || o > b1 {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let (mut t1, mut t2, mut n1) = ((b0 - o) * inv, (b1 - o) * inv, n_neg);
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
                n1 = n_pos;
            }
            if t1 > tmin {
                tmin = t1;
                hit_n = n1;
            }
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    (tmin > 1.0e-4).then_some((tmin, hit_n))
}

impl PrimitiveDemo for WaveFieldProbesDemo {
    const NUMBER: u32 = 14;
    const SLUG: &'static str = "prim_14_wave_field_probes";
    const TITLE: &'static str = "Single-TLAS Unified Wave-Physics RT Probes";
    const RUST_SYMBOL: &'static str = "monorok_core::GpuWaveProbeQuery";
    const SPEC_IDS: &'static str = "REN-H10 · AUD-011";

    fn setup_demo(ctx: &mut EngineContext) -> (Self, Vec<TelemetryMetric>) {
        let floor = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::plane(18.0, 14.0, 2, 2));
        let box_mesh = ctx.assets.register_mesh(RuntimeMeshAsset::unit_cube());
        let sphere = ctx
            .assets
            .register_mesh(RuntimeMeshAsset::uv_sphere(0.35, 18, 28));
        let _ = ctx.spawn_pbr_prop(Vec3::ZERO, Vec3::ONE, floor, Color::SLATE, 0.1, 0.5);

        // Enclosed concrete vault around x = -2.5 vs open sunlit courtyard at x = +2.5:
        let slabs = [
            (Vec3::new(-4.5, 1.5, 0.0), Vec3::new(0.25, 1.5, 2.2)),
            (Vec3::new(-0.5, 1.5, 0.0), Vec3::new(0.25, 1.5, 2.2)),
            (Vec3::new(-2.5, 1.5, -2.2), Vec3::new(2.2, 1.5, 0.25)),
            (Vec3::new(-2.5, 3.1, 0.0), Vec3::new(2.25, 0.2, 2.25)),
        ];
        for (c, ext) in slabs {
            let _ = ctx.spawn_pbr_prop(c, ext * 2.0, box_mesh, Color::DARKGRAY, 0.1, 0.72);
        }
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(-2.5, 1.2, 0.0),
            Vec3::ONE,
            sphere,
            Color::SKYBLUE,
            0.4,
            0.3,
        );
        let _ = ctx.spawn_pbr_prop(
            Vec3::new(2.5, 1.2, 0.0),
            Vec3::ONE,
            sphere,
            Color::GOLD,
            0.85,
            0.2,
        );

        let trace_scene = |o: Vec3, d: Vec3, max_d: f32| -> Option<(f32, Vec3)> {
            let mut best: Option<(f32, Vec3)> = None;
            for (c, ext) in slabs {
                if let Some((t, n)) = ray_aabb_hit(o, d, max_d, c - ext, c + ext) {
                    if best.is_none_or(|(bt, _)| t < bt) {
                        best = Some((t, n));
                    }
                }
            }
            best
        };

        let to_sun = Vec3::new(0.35, 0.85, 0.38).normalize_or_zero();
        let vault_q = GpuWaveProbeQuery::unified(
            Vec3::new(-2.5, 1.2, 0.0),
            Vec3::NEG_Z,
            6.0,
            to_sun,
            85_000.0,
            12_000.0,
            0.08,
            0.55,
            30.0,
        );
        let open_q = GpuWaveProbeQuery::unified(
            Vec3::new(2.5, 1.2, 0.0),
            Vec3::NEG_Z,
            6.0,
            to_sun,
            85_000.0,
            12_000.0,
            0.08,
            0.55,
            30.0,
        );

        let vault_res = evaluate_wave_probe_cpu(&vault_q, trace_scene);
        let open_res = evaluate_wave_probe_cpu(&open_q, trace_scene);

        assert!(open_res.total_lux() > vault_res.total_lux());
        assert!(vault_res.estimated_rt60_sec() > open_res.estimated_rt60_sec());

        let metrics = vec![
            TelemetryMetric::text(
                "Photometric Stealth Lux",
                format!(
                    "Vault {:.0} lux vs Courtyard {:.0} lux",
                    vault_res.total_lux(),
                    open_res.total_lux()
                ),
            ),
            TelemetryMetric::text(
                "Sabine Reverberation RT60",
                format!(
                    "Vault {:.2} s vs Courtyard {:.2} s",
                    vault_res.estimated_rt60_sec(),
                    open_res.estimated_rt60_sec()
                ),
            ),
            TelemetryMetric::text(
                "Active Radar Nearest Wall",
                format!(
                    "{:.2} m in vault bore-sight",
                    vault_res.reflection_and_radar[3]
                ),
            ),
            TelemetryMetric::gauge(
                "Single-TLAS Readback Size",
                "64 B / probe (< 4 KiB / 64)",
                1.0,
            ),
        ];

        (Self, metrics)
    }
}

fn main() {
    run_primitive_demo::<WaveFieldProbesDemo>();
}
