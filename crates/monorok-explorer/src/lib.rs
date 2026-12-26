#![forbid(unsafe_code)]
#![allow(dead_code)]
//! Shared interactive 3D Walk / Free-Fly Explorer, `512×512` Mipmapped PBR Texture-Set Generator
//! (`Albedo + Tangent-Space Normal + Metallic/Roughness`), Environmental Controls, and 3D WASAPI
//! Spatial Audio & Footstep Rig for Monorok `v0.21.0` Showcases & Primitive Examples.

use std::f32::consts::TAU;

use monorok::audio::ReverbZone3D;
use monorok::ecs::AudioEmitter;
use monorok::prelude::*;
use monorok::{AudioClipBinding, AudioClipId};

const TEX_DIM: usize = 512;

#[derive(Clone, Copy, Debug)]
pub struct PbrTextureSet {
    pub albedo: u32,
    pub normal: u32,
    pub mr: u32,
}

impl PbrTextureSet {
    #[must_use]
    pub fn apply_to(self, mut mat: RuntimeMaterialDesc, uv_scale: f32) -> RuntimeMaterialDesc {
        mat.albedo_texture = Some(self.albedo);
        mat.normal_texture = Some(self.normal);
        mat.metallic_roughness_texture = Some(self.mr);
        mat.uv_scale = uv_scale;
        mat
    }
}

#[inline]
fn hash_grid(gx: i32, gy: i32, period: i32, seed: u32) -> f32 {
    let wx = gx.rem_euclid(period) as u32;
    let wy = gy.rem_euclid(period) as u32;
    let mut h = seed
        .wrapping_add(wx.wrapping_mul(0x9E37_79B9))
        .wrapping_add(wy.wrapping_mul(0x85EB_CA6B));
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 * (1.0 / 65535.0)
}

/// Seamless tileable 2D value noise in `[0.0, 1.0]` with `cells` periods across `[0, 1)`.
#[inline]
fn tileable_value_noise(u: f32, v: f32, cells: i32, seed: u32) -> f32 {
    let p = cells.max(2);
    let x = u * (p as f32);
    let y = v * (p as f32);
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - (ix as f32);
    let fy = y - (iy as f32);
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);

    let n00 = hash_grid(ix, iy, p, seed);
    let n10 = hash_grid(ix + 1, iy, p, seed);
    let n01 = hash_grid(ix, iy + 1, p, seed);
    let n11 = hash_grid(ix + 1, iy + 1, p, seed);
    let nx0 = n00 + (n10 - n00) * sx;
    let nx1 = n01 + (n11 - n01) * sx;
    nx0 + (nx1 - nx0) * sy
}

#[inline]
fn tileable_fbm(u: f32, v: f32, base_cells: i32, seed: u32) -> f32 {
    0.52 * tileable_value_noise(u, v, base_cells, seed)
        + 0.28 * tileable_value_noise(u, v, base_cells * 2, seed.wrapping_add(101))
        + 0.14 * tileable_value_noise(u, v, base_cells * 4, seed.wrapping_add(211))
        + 0.06 * tileable_value_noise(u, v, base_cells * 8, seed.wrapping_add(307))
}

/// Converts a `[0.0, 1.0]` heightfield into a `512×512` tangent-space normal map (`RGBA8`)
/// and registers `(albedo, normal, mr)` into `gHiResPbrArray`.
fn register_triplet(
    ctx: &mut EngineContext,
    albedo_rgba: Vec<u8>,
    heights: &[f32],
    normal_strength: f32,
    mr_rgba: Vec<u8>,
) -> PbrTextureSet {
    let w = TEX_DIM;
    let mut normal_rgba = vec![0u8; w * w * 4];
    for y in 0..w {
        let ym = (y + w - 1) % w;
        let yp = (y + 1) % w;
        for x in 0..w {
            let xm = (x + w - 1) % w;
            let xp = (x + 1) % w;
            let dh_dx = (heights[y * w + xp] - heights[y * w + xm]) * normal_strength;
            let dh_dy = (heights[yp * w + x] - heights[ym * w + x]) * normal_strength;
            let n = Vec3::new(-dh_dx, -dh_dy, 1.0).normalize_or_zero();
            let o = (y * w + x) * 4;
            normal_rgba[o] = ((n.x * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            normal_rgba[o + 1] = ((n.y * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            normal_rgba[o + 2] = ((n.z * 0.5 + 0.5).clamp(0.2, 1.0) * 255.0) as u8;
            normal_rgba[o + 3] = 255;
        }
    }
    let dim = w as u32;
    PbrTextureSet {
        albedo: ctx
            .assets
            .register_hires_3d_rgba8_texture(dim, dim, albedo_rgba),
        normal: ctx
            .assets
            .register_hires_3d_rgba8_texture(dim, dim, normal_rgba),
        mr: ctx
            .assets
            .register_hires_3d_rgba8_texture(dim, dim, mr_rgba),
    }
}

/// Coursed mortared slate/ashlar stone tiles with glossy wet centers & matte recessed mortar grooves.
pub fn build_coursed_slate_pbr(
    ctx: &mut EngineContext,
    stone_rgb: [u8; 3],
    mortar_rgb: [u8; 3],
    courses_y: u32,
    blocks_x: u32,
    wet_gloss: bool,
    seed: u32,
) -> PbrTextureSet {
    let w = TEX_DIM;
    let mut albedo = vec![0u8; w * w * 4];
    let mut heights = vec![0.0f32; w * w];
    let mut mr = vec![0u8; w * w * 4];
    let cy = courses_y.max(2) as f32;
    let bx = blocks_x.max(2) as f32;

    for y in 0..w {
        let v = (y as f32) / (w as f32);
        let row_f = v * cy;
        let row_i = row_f.floor() as i32;
        let fv = row_f.fract();
        let stagger = if (row_i & 1) != 0 { 0.5 } else { 0.0 };
        for x in 0..w {
            let u = (x as f32) / (w as f32);
            let col_f = u * bx + stagger;
            let col_i = col_f.floor() as i32;
            let fu = col_f.fract();

            let edge_u = fu.min(1.0 - fu) * bx;
            let edge_v = fv.min(1.0 - fv) * cy;
            let mortar_mask = ((edge_u.min(edge_v) - 0.055) / 0.045).clamp(0.0, 1.0);
            let block_tone = 0.84 + 0.30 * hash_grid(col_i, row_i, 64, seed);
            let grain = tileable_fbm(u, v, 16, seed.wrapping_add(37));
            let micro = tileable_value_noise(u, v, 64, seed.wrapping_add(91));

            let h = mortar_mask * (0.65 + 0.25 * grain + 0.10 * micro);
            heights[y * w + x] = h;

            let shade = (block_tone * (0.82 + 0.32 * grain)).clamp(0.55, 1.25);
            let o = (y * w + x) * 4;
            for c in 0..3 {
                let st = (f32::from(stone_rgb[c]) * shade).clamp(0.0, 255.0);
                let mt = f32::from(mortar_rgb[c]) * (0.85 + 0.25 * micro);
                albedo[o + c] = (mt + (st - mt) * mortar_mask).clamp(0.0, 255.0) as u8;
            }
            albedo[o + 3] = 255;

            let puddle = if wet_gloss {
                ((0.58 - grain) * 3.0).clamp(0.0, 1.0) * mortar_mask
            } else {
                0.0
            };
            let rough_byte = if mortar_mask < 0.35 {
                235u8
            } else {
                let base_r = 145.0 - puddle * 120.0 + (micro - 0.5) * 35.0;
                base_r.clamp(14.0, 240.0) as u8
            };
            mr[o] = 255;
            mr[o + 1] = rough_byte;
            mr[o + 2] = 96;
            mr[o + 3] = 255;
        }
    }
    register_triplet(ctx, albedo, &heights, 5.2, mr)
}

/// Fractured volcanic columnar basalt / canyon cliff rock with mineral striations & cooling cracks.
pub fn build_volcanic_rock_pbr(
    ctx: &mut EngineContext,
    rock_rgb: [u8; 3],
    vein_rgb: [u8; 3],
    seed: u32,
) -> PbrTextureSet {
    let w = TEX_DIM;
    let mut albedo = vec![0u8; w * w * 4];
    let mut heights = vec![0.0f32; w * w];
    let mut mr = vec![0u8; w * w * 4];

    for y in 0..w {
        let v = (y as f32) / (w as f32);
        for x in 0..w {
            let u = (x as f32) / (w as f32);
            let f1 = tileable_fbm(u, v, 10, seed);
            let f2 = tileable_fbm(u * 2.0, v * 0.5, 18, seed.wrapping_add(53));
            let ridge = 1.0 - (f1 * 2.0 - 1.0).abs();
            let crack = ((ridge - 0.82) * 5.5).clamp(0.0, 1.0);
            let h = 0.55 * f1 + 0.35 * f2 - 0.40 * crack;
            heights[y * w + x] = h;

            let o = (y * w + x) * 4;
            let shade = 0.72 + 0.52 * f2;
            for c in 0..3 {
                let rk = f32::from(rock_rgb[c]) * shade;
                let vn = f32::from(vein_rgb[c]);
                albedo[o + c] = (rk + (vn - rk) * (crack * 0.75)).clamp(0.0, 255.0) as u8;
            }
            albedo[o + 3] = 255;
            mr[o] = 255;
            mr[o + 1] = (110.0 + (1.0 - f2) * 95.0 + crack * 45.0).clamp(30.0, 245.0) as u8;
            mr[o + 2] = (110.0 + (1.0 - crack) * 40.0) as u8;
            mr[o + 3] = 255;
        }
    }
    register_triplet(ctx, albedo, &heights, 6.0, mr)
}

/// Industrial diamond-plate steel deck or brushed forged metal with crisp normal-mapped relief.
#[allow(dead_code)]
pub fn build_industrial_metal_pbr(
    ctx: &mut EngineContext,
    metal_rgb: [u8; 3],
    diamond_tread: bool,
    seed: u32,
) -> PbrTextureSet {
    let w = TEX_DIM;
    let mut albedo = vec![0u8; w * w * 4];
    let mut heights = vec![0.0f32; w * w];
    let mut mr = vec![0u8; w * w * 4];

    for y in 0..w {
        let v = (y as f32) / (w as f32);
        for x in 0..w {
            let u = (x as f32) / (w as f32);
            let brush = tileable_value_noise(u * 4.0, v * 0.25, 64, seed);
            let wear = tileable_fbm(u, v, 12, seed.wrapping_add(77));

            let tread = if diamond_tread {
                let gx = (u * 16.0).fract() - 0.5;
                let gy = (v * 16.0).fract() - 0.5;
                let cell_parity = (((u * 16.0).floor() as i32) + ((v * 16.0).floor() as i32)) & 1;
                let (du, dv) = if cell_parity == 0 {
                    (gx + gy, gx - gy)
                } else {
                    (gx - gy, gx + gy)
                };
                let lozenge = 1.0 - ((du.abs() * 3.6).powi(2) + (dv.abs() * 1.35).powi(2)).sqrt();
                (lozenge * 3.2).clamp(0.0, 1.0)
            } else {
                0.0
            };

            heights[y * w + x] = tread * 0.75 + brush * 0.15 + wear * 0.10;
            let o = (y * w + x) * 4;
            let bright = 0.80 + 0.24 * brush + 0.22 * tread;
            for c in 0..3 {
                albedo[o + c] = (f32::from(metal_rgb[c]) * bright).clamp(0.0, 255.0) as u8;
            }
            albedo[o + 3] = 255;
            mr[o] = 255;
            mr[o + 1] = (135.0 - tread * 85.0 + (1.0 - wear) * 40.0).clamp(24.0, 220.0) as u8;
            mr[o + 2] = (145.0 + tread * 95.0).clamp(80.0, 255.0) as u8;
            mr[o + 3] = 255;
        }
    }
    register_triplet(
        ctx,
        albedo,
        &heights,
        if diamond_tread { 5.8 } else { 2.8 },
        mr,
    )
}

/// Weathered timber planks with growth-ring wood grain, plank seams, and normal-mapped fibers.
pub fn build_timber_grain_pbr(
    ctx: &mut EngineContext,
    wood_rgb: [u8; 3],
    ring_rgb: [u8; 3],
    seed: u32,
) -> PbrTextureSet {
    let w = TEX_DIM;
    let mut albedo = vec![0u8; w * w * 4];
    let mut heights = vec![0.0f32; w * w];
    let mut mr = vec![0u8; w * w * 4];

    for y in 0..w {
        let v = (y as f32) / (w as f32);
        let plank = (v * 6.0).floor() as i32;
        let pv = (v * 6.0).fract();
        let seam = ((pv.min(1.0 - pv) - 0.025) / 0.025).clamp(0.0, 1.0);
        let plank_tint = 0.88 + 0.24 * hash_grid(plank, 3, 16, seed);
        for x in 0..w {
            let u = (x as f32) / (w as f32);
            let warp = tileable_fbm(u * 0.5, v * 2.0, 8, seed.wrapping_add(19));
            let rings = ((v * 28.0 + warp * 5.5 + plank as f32 * 1.7).sin() * 0.5 + 0.5).powf(1.6);
            let fibers = tileable_value_noise(u * 0.25, v * 4.0, 64, seed.wrapping_add(83));
            heights[y * w + x] = seam * (0.55 + 0.28 * rings + 0.17 * fibers);

            let o = (y * w + x) * 4;
            for c in 0..3 {
                let wd = f32::from(wood_rgb[c]) * plank_tint;
                let rg = f32::from(ring_rgb[c]) * plank_tint;
                let mix_c = (wd + (rg - wd) * rings) * (0.35 + 0.65 * seam);
                albedo[o + c] = mix_c.clamp(0.0, 255.0) as u8;
            }
            albedo[o + 3] = 255;
            mr[o] = 255;
            mr[o + 1] = (140.0 + rings * 55.0 + (1.0 - seam) * 50.0).clamp(45.0, 245.0) as u8;
            mr[o + 2] = 64;
            mr[o + 3] = 255;
        }
    }
    register_triplet(ctx, albedo, &heights, 4.2, mr)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SoundscapePreset {
    TwilightMonolith,
    SacredCathedral,
    AlpineCanyon,
    IndustrialFoundry,
    AcousticLab,
}

/// Synthesizes a seamless `3.0 s` (`144,000` samples @ `48 kHz`) atmospheric loop + 3D emitter loop.
pub fn init_soundscape(
    ctx: &mut EngineContext,
    preset: SoundscapePreset,
    emitter_positions: &[Vec3],
) {
    let sr = 48_000.0_f32;
    let n = 144_000usize; // Exact 3.000 s period -> click-free wrap!
    let mut amb = Vec::with_capacity(n);
    let mut focal = Vec::with_capacity(n);
    let mut lfsr = 0xACE1_2026_u32;
    let mut lp_a = 0.0_f32;
    let mut lp_b = 0.0_f32;

    for i in 0..n {
        let t = (i as f32) / sr;
        lfsr ^= lfsr << 13;
        lfsr ^= lfsr >> 17;
        lfsr ^= lfsr << 5;
        let white = ((lfsr & 0xFFFF) as f32 / 32768.0) - 1.0;
        let swell = 0.72 + 0.28 * (TAU * (t / 3.0)).sin();

        match preset {
            SoundscapePreset::TwilightMonolith => {
                lp_a += 0.018 * (white - lp_a);
                let wind = lp_a * 0.28 * swell;
                let drone = (TAU * 55.0 * t).sin() * 0.10
                    + (TAU * 82.5 * t).sin() * 0.07
                    + (TAU * 165.0 * t).sin() * 0.04 * swell;
                amb.push((wind + drone) * 0.55);

                lp_b += 0.09 * (white - lp_b);
                let crackle = if (lfsr & 0x3FF) == 0 {
                    white * 0.35
                } else {
                    0.0
                };
                let crystal = (TAU * 220.0 * t).sin() * 0.14
                    + (TAU * 330.0 * t).sin() * 0.10
                    + lp_b * 0.16
                    + crackle;
                focal.push(crystal * 0.65);
            }
            SoundscapePreset::SacredCathedral => {
                lp_a += 0.012 * (white - lp_a);
                let organ = (TAU * 65.406 * t).sin() * 0.14
                    + (TAU * 98.0 * t).sin() * 0.11
                    + (TAU * 130.81 * t).sin() * 0.09 * swell
                    + (TAU * 196.0 * t).sin() * 0.06 * swell;
                amb.push((organ + lp_a * 0.08) * 0.50);

                lp_b += 0.06 * (white - lp_b);
                let choir = (TAU * 261.63 * t).sin() * 0.14 * swell
                    + (TAU * 392.0 * t).sin() * 0.10
                    + lp_b * 0.08;
                focal.push(choir * 0.60);
            }
            SoundscapePreset::AlpineCanyon => {
                lp_a += 0.024 * (white - lp_a);
                let breeze = lp_a * 0.32 * swell + (TAU * 73.4 * t).sin() * 0.04;
                amb.push(breeze * 0.52);

                lp_b += 0.14 * (white - lp_b);
                let rapids = lp_b * 0.36 * (0.85 + 0.15 * (TAU * 2.0 * t).sin());
                focal.push(rapids * 0.65);
            }
            SoundscapePreset::IndustrialFoundry => {
                lp_a += 0.030 * (white - lp_a);
                let hum =
                    (TAU * 60.0 * t).sin() * 0.14 + (TAU * 120.0 * t).sin() * 0.08 + lp_a * 0.20;
                amb.push(hum * 0.50);

                lp_b += 0.11 * (white - lp_b);
                let spark = if (lfsr & 0x1FF) == 0 {
                    white * 0.45
                } else {
                    0.0
                };
                let furnace = (TAU * 48.0 * t).sin() * 0.18 + lp_b * 0.26 + spark;
                focal.push(furnace * 0.68);
            }
            SoundscapePreset::AcousticLab => {
                lp_a += 0.015 * (white - lp_a);
                let pad = (TAU * 110.0 * t).sin() * 0.08
                    + (TAU * 165.0 * t).sin() * 0.06 * swell
                    + lp_a * 0.05;
                amb.push(pad * 0.45);
                focal.push(((TAU * 220.0 * t).sin() * 0.12 + (TAU * 330.0 * t).sin() * 0.08) * 0.5);
            }
        }
    }

    let amb_clip = ctx.register_audio_pcm_48k(amb);
    let focal_clip = ctx.register_audio_pcm_48k(focal);
    ctx.play_ambient_loop(amb_clip, -9.5, 0.8);

    ctx.add_reverb_zone(match preset {
        SoundscapePreset::SacredCathedral => ReverbZone3D {
            center: Vec3::new(0.0, 4.0, -4.0),
            half_extents: Vec3::new(14.0, 8.0, 22.0),
            blend_margin_m: 4.0,
            wet_mix: 0.58,
            feedback: 0.86,
            priority: 10,
        },
        SoundscapePreset::IndustrialFoundry => ReverbZone3D {
            center: Vec3::new(0.0, 4.0, -2.0),
            half_extents: Vec3::new(16.0, 7.0, 18.0),
            blend_margin_m: 4.0,
            wet_mix: 0.42,
            feedback: 0.78,
            priority: 10,
        },
        _ => ReverbZone3D {
            center: Vec3::ZERO,
            half_extents: Vec3::new(45.0, 25.0, 45.0),
            blend_margin_m: 10.0,
            wet_mix: 0.30,
            feedback: 0.72,
            priority: 5,
        },
    });

    for &pos in emitter_positions {
        let e = ctx.world.spawn();
        let tick = ctx.world.tick;
        ctx.world
            .transforms
            .insert_tracked(e, Transform::from_position(pos), tick);
        ctx.world
            .velocities
            .insert_tracked(e, Velocity::from_linear(Vec3::ZERO), tick);
        ctx.world.audio_emitters.insert_tracked(
            e,
            AudioEmitter {
                bus_id: 2,
                gain_db: -5.5,
                occluded: false,
                attenuation: 0.085,
            },
            tick,
        );
        ctx.world.insert_custom(e, AudioClipBinding(focal_clip));
    }
}

/// Full Walk-Around + 6-DOF Free-Fly + Any-Angle Mouselook + Environmental Effects + Footsteps Rig.
#[derive(Clone, Debug)]
pub struct FreeWalkExplorer {
    pub home_eye: Vec3,
    pub home_target: Vec3,
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub walk_locked_to_ground: bool,
    pub floor_y: f32,
    pub eye_height: f32,
    pub vertical_vel: f32,
    pub move_speed: f32,
    pub cursor_fps_lock: bool,
    pub show_hud: bool,
    pub base_footstep: AudioClipId,
    step_distance_accum: f32,
    step_side: bool,
    sun_azimuth_rad: f32,
    sun_elevation_rad: f32,
    moved_from_home: bool,
}

impl FreeWalkExplorer {
    #[must_use]
    pub fn new(
        ctx: &EngineContext,
        floor_y: f32,
        eye_height: f32,
        base_footstep: AudioClipId,
    ) -> Self {
        let home_eye = ctx.environment.camera_eye;
        let home_target = ctx.environment.camera_target;
        let fwd = (home_target - home_eye).normalize_or_zero();
        let pitch = fwd.y.clamp(-0.98, 0.98).asin();
        let yaw = fwd.x.atan2(-fwd.z);

        let to_sun = (-ctx.environment.sun_direction).normalize_or_zero();
        let sun_elevation_rad = to_sun.y.clamp(0.08, 0.95).asin();
        let sun_azimuth_rad = to_sun.x.atan2(to_sun.z);

        Self {
            home_eye,
            home_target,
            eye: home_eye,
            yaw,
            pitch,
            walk_locked_to_ground: false,
            floor_y,
            eye_height,
            vertical_vel: 0.0,
            move_speed: 5.6,
            cursor_fps_lock: false,
            show_hud: true,
            base_footstep,
            step_distance_accum: 0.0,
            step_side: false,
            sun_azimuth_rad,
            sun_elevation_rad,
            moved_from_home: false,
        }
    }

    #[must_use]
    pub fn forward_dir(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(sy * cp, sp, -cy * cp).normalize_or_zero()
    }

    pub fn update(&mut self, ctx: &mut EngineContext, dt: f32) {
        if ctx.key_just_pressed(KeyCode::KeyH) {
            self.show_hud = !self.show_hud;
        }
        if ctx.key_just_pressed(KeyCode::Tab) {
            self.cursor_fps_lock = !self.cursor_fps_lock;
            ctx.set_cursor_locked(self.cursor_fps_lock);
        }
        if ctx.key_just_pressed(KeyCode::F12) && self.cursor_fps_lock {
            self.cursor_fps_lock = false;
            ctx.set_cursor_locked(false);
        }

        // [R] Reset to composed hero viewpoint:
        if ctx.key_just_pressed(KeyCode::KeyR) {
            self.eye = self.home_eye;
            let fwd = (self.home_target - self.home_eye).normalize_or_zero();
            self.pitch = fwd.y.clamp(-0.98, 0.98).asin();
            self.yaw = fwd.x.atan2(-fwd.z);
            self.walk_locked_to_ground = false;
            self.moved_from_home = false;
            ctx.environment.camera_eye = self.home_eye;
            ctx.environment.camera_target = self.home_target;
            ctx.play_sfx_2d(AudioClipId::CHIME_PING, -5.0);
        }

        // [V] Toggle Grounded Walk vs 6-DOF Free-Fly:
        if ctx.key_just_pressed(KeyCode::KeyV) {
            self.walk_locked_to_ground = !self.walk_locked_to_ground;
            self.moved_from_home = true;
            ctx.play_sfx_2d(AudioClipId::CHIME_PING, -7.0);
        }

        // [Y] Art Style, [M] Weather, [T] Tonemap, [ / ] Live Sun Sweep, [F] Wavefront Ping:
        if ctx.key_just_pressed(KeyCode::KeyY) {
            ctx.environment.art_style = ctx.environment.art_style.next();
            ctx.play_sfx_2d(AudioClipId::CHIME_PING, -4.5);
        }
        if ctx.key_just_pressed(KeyCode::KeyM) {
            ctx.environment.weather_mode = ctx.environment.weather_mode.next();
            ctx.environment.weather_intensity = match ctx.environment.weather_mode {
                WeatherMode::Clear => 0.0,
                WeatherMode::GoldenHour => 0.65,
                WeatherMode::OvercastFog => 0.60,
                WeatherMode::HeavyRain => 0.75,
                WeatherMode::Thunderstorm => 0.85,
                WeatherMode::SnowBlizzard => 0.78,
            };
            let sfx = match ctx.environment.weather_mode {
                WeatherMode::HeavyRain | WeatherMode::Thunderstorm => AudioClipId::MODAL_WATER,
                WeatherMode::SnowBlizzard => AudioClipId::MODAL_SNOW,
                _ => AudioClipId::CHIME_PING,
            };
            ctx.play_sfx_2d(sfx, -4.0);
            let ahead = self.eye + self.forward_dir() * 4.0;
            ctx.push_surface_stamp(SurfaceInteractionStamp {
                position: Vec3::new(ahead.x, self.floor_y, ahead.z),
                radius_m: 4.5,
                age_sec: 0.2,
                strength: 0.9,
                is_snow_track: ctx.environment.weather_mode == WeatherMode::SnowBlizzard,
                is_sonar_wavefront: false,
            });
        }
        if ctx.key_just_pressed(KeyCode::KeyT) {
            ctx.environment.tonemap_mode = ctx.environment.tonemap_mode.next();
            ctx.play_sfx_2d(AudioClipId::MODAL_GLASS, -6.0);
        }
        if ctx.key_just_pressed(KeyCode::KeyF) {
            let ping_pos = self.eye + self.forward_dir() * 3.5;
            ctx.push_surface_stamp(SurfaceInteractionStamp::sonar_wavefront(
                Vec3::new(ping_pos.x, self.floor_y, ping_pos.z),
                18.0,
                1.0,
            ));
            ctx.play_sfx_3d(AudioClipId::MODAL_GLASS, ping_pos, Vec3::ZERO, -2.5);
        }

        let sun_turn = ctx.axis_1d(KeyCode::BracketLeft, KeyCode::BracketRight);
        if sun_turn.abs() > 0.01 {
            self.sun_azimuth_rad += sun_turn * 1.15 * dt;
            let (sa, ca) = self.sun_azimuth_rad.sin_cos();
            let (se, ce) = self.sun_elevation_rad.sin_cos();
            let to_sun = Vec3::new(sa * ce, se, ca * ce).normalize_or_zero();
            ctx.environment.sun_direction = -to_sun;
        }

        // Mouselook (Right-Mouse Hold OR Tab FPS Lock) + IJKL keyboard look:
        let rmb = ctx.is_mouse_down(MouseButton::Right);
        if !self.cursor_fps_lock {
            ctx.set_cursor_locked(rmb);
        }
        if rmb || self.cursor_fps_lock {
            let (dx, dy) = ctx.mouse_delta();
            if dx.abs() > 0.01 || dy.abs() > 0.01 {
                self.yaw += dx * 0.0028;
                self.pitch = (self.pitch - dy * 0.0028).clamp(-1.48, 1.48);
                self.moved_from_home = true;
            }
        }
        let key_yaw = ctx.axis_1d(KeyCode::KeyJ, KeyCode::KeyL);
        let key_pitch = ctx.axis_1d(KeyCode::KeyK, KeyCode::KeyI);
        if key_yaw.abs() > 0.01 || key_pitch.abs() > 0.01 {
            self.yaw += key_yaw * 1.8 * dt;
            self.pitch = (self.pitch + key_pitch * 1.4 * dt).clamp(-1.48, 1.48);
            self.moved_from_home = true;
        }

        // Scroll-wheel smooth dolly along view ray:
        let scroll = ctx.scroll_delta();
        if scroll.abs() > 0.01 {
            self.eye += self.forward_dir() * (scroll * 1.35);
            self.moved_from_home = true;
        }

        // WASD / Arrows + Q/E vertical + Shift Sprint + Space Jump/Ascend:
        let move_2d = ctx.wasd_or_arrows_2d();
        let fly_vert = ctx.axis_1d(KeyCode::KeyQ, KeyCode::KeyE)
            + if !self.walk_locked_to_ground && ctx.is_key_down(KeyCode::Space) {
                1.0
            } else {
                0.0
            };
        if fly_vert.abs() > 0.01 {
            self.walk_locked_to_ground = false;
        }

        let sprint = if ctx.is_key_down(KeyCode::ShiftLeft) || ctx.is_key_down(KeyCode::ShiftRight)
        {
            2.6
        } else {
            1.0
        };
        let speed = self.move_speed * sprint;

        let (sy, cy) = self.yaw.sin_cos();
        let flat_fwd = Vec3::new(sy, 0.0, -cy);
        let flat_right = Vec3::new(cy, 0.0, sy);
        let fwd_3d = self.forward_dir();

        let mut horiz_step = Vec3::ZERO;
        if move_2d.length_sq() > 1.0e-4 || fly_vert.abs() > 1.0e-4 {
            self.moved_from_home = true;
            if self.walk_locked_to_ground {
                horiz_step = (flat_right * move_2d.x + flat_fwd * (-move_2d.y)) * (speed * dt);
                self.eye += horiz_step;
            } else {
                let fly_delta =
                    (flat_right * move_2d.x + fwd_3d * (-move_2d.y) + Vec3::Y * fly_vert)
                        * (speed * dt);
                horiz_step = Vec3::new(fly_delta.x, 0.0, fly_delta.z);
                self.eye += fly_delta;
                let ground_min = ctx
                    .sample_terrain_height(self.eye.x, self.eye.z)
                    .unwrap_or(self.floor_y)
                    + 0.35;
                if self.eye.y < ground_min {
                    self.eye.y = ground_min;
                }
            }
        }

        if self.walk_locked_to_ground {
            let ground_y = ctx
                .sample_terrain_height(self.eye.x, self.eye.z)
                .unwrap_or(self.floor_y);
            if ctx.key_just_pressed(KeyCode::Space)
                && (self.eye.y - (ground_y + self.eye_height)).abs() < 0.15
            {
                self.vertical_vel = 4.8;
                ctx.play_sfx_3d(
                    self.active_footstep_clip(ctx),
                    Vec3::new(self.eye.x, ground_y, self.eye.z),
                    Vec3::ZERO,
                    -5.0,
                );
            }
            self.vertical_vel -= 12.5 * dt;
            self.eye.y += self.vertical_vel * dt;
            let rest_y = ground_y + self.eye_height;
            if self.eye.y <= rest_y {
                self.eye.y = rest_y;
                self.vertical_vel = 0.0;
            }
        }

        // Physical 3D Footsteps + Rain/Snow Surface Stamps while moving near ground:
        let ground_y = ctx
            .sample_terrain_height(self.eye.x, self.eye.z)
            .unwrap_or(self.floor_y);
        let near_ground = (self.eye.y - ground_y) < (self.eye_height + 1.6);
        let step_len = horiz_step.length();
        if step_len > 1.0e-4 && near_ground {
            self.step_distance_accum += step_len;
            let stride = if sprint > 1.5 { 2.05 } else { 1.55 };
            if self.step_distance_accum >= stride {
                self.step_distance_accum = 0.0;
                self.step_side = !self.step_side;
                let pitch_var = if self.step_side { 0.94 } else { 1.06 };
                let foot_pos = Vec3::new(self.eye.x, ground_y + 0.05, self.eye.z);
                ctx.play_sfx_3d_pitched(
                    self.active_footstep_clip(ctx),
                    foot_pos,
                    Vec3::ZERO,
                    -6.5,
                    pitch_var,
                );
                if matches!(
                    ctx.environment.weather_mode,
                    WeatherMode::HeavyRain | WeatherMode::Thunderstorm | WeatherMode::SnowBlizzard
                ) {
                    ctx.push_surface_stamp(SurfaceInteractionStamp {
                        position: foot_pos,
                        radius_m: 1.6,
                        age_sec: 0.05,
                        strength: 0.75,
                        is_snow_track: ctx.environment.weather_mode == WeatherMode::SnowBlizzard,
                        is_sonar_wavefront: false,
                    });
                }
            }
        }

        if self.moved_from_home {
            let bob = if self.walk_locked_to_ground && step_len > 1.0e-4 {
                (self.step_distance_accum * 4.0).sin() * 0.035
            } else {
                0.0
            };
            ctx.environment.camera_eye = self.eye + Vec3::new(0.0, bob, 0.0);
            ctx.environment.camera_target = ctx.environment.camera_eye + self.forward_dir() * 10.0;
        }
    }

    pub fn draw_hud(&self, ctx: &mut EngineContext, scene_title: &str) {
        if !self.show_hud {
            return;
        }
        let loco = if self.walk_locked_to_ground {
            "WALK"
        } else {
            "FREE-FLY"
        };
        ctx.canvas_2d.rect(
            Rect::new(16.0, 14.0, 1080.0, 48.0),
            Color::rgba8(10, 12, 18, 196),
        );
        ctx.canvas_2d.rect(
            Rect::new(16.0, 14.0, 1080.0, 2.0),
            Color::rgba8(224, 159, 62, 220),
        );
        ctx.canvas_2d.text(
            format!(
                "{} | [WASD/QE] {} ([V] toggle, [Shift] sprint, [R] reset) | [RMB/Tab] LOOK",
                scene_title, loco
            ),
            Vec2::new(28.0, 21.0),
            13.5,
            Color::RAYWHITE,
        );
        ctx.canvas_2d.text(
            format!(
                "[Y] Art: {} | [M] Weather: {} | [T] {} | [[ / ]] Sun | [F] Wave Ping | [H] Hide HUD | [F12] Studio",
                ctx.environment.art_style.label(),
                ctx.environment.weather_mode.label(),
                ctx.environment.tonemap_mode.label(),
            ),
            Vec2::new(28.0, 41.0),
            12.0,
            Color::rgba8(216, 182, 112, 255),
        );
    }

    fn active_footstep_clip(&self, ctx: &EngineContext) -> AudioClipId {
        if ctx.environment.weather_mode == WeatherMode::SnowBlizzard {
            AudioClipId::FOOTSTEP_SNOW
        } else {
            self.base_footstep
        }
    }
}
