//! CPU reference for screen-space liquid: depth, thickness, bilateral filtering,
//! reconstructed normals, dielectric reflection/refraction and Beer–Lambert absorption.
use crate::{Frame, liquid::Fluid};
use portal_core::{
    Config,
    math::Vec3,
    scene::{self, Surface},
};
use std::f64::consts::PI;

#[derive(Clone, Copy)]
pub struct Camera {
    pub position: Vec3,
    pub forward: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub focal: f64,
    pub width: u32,
    pub height: u32,
}
impl Camera {
    pub fn new(c: &Config, width: u32, height: u32) -> Self {
        let s = &c.render.liquid;
        let forward = (s.camera_target_m - s.camera_position_m)
            .normalized()
            .unwrap();
        let helper = if forward.y.abs() < 0.95 {
            Vec3::Y
        } else {
            Vec3::Z
        };
        let right = helper.cross(forward).normalized().unwrap();
        let up = forward.cross(right);
        Self {
            position: s.camera_position_m,
            forward,
            right,
            up,
            focal: height as f64 * 0.5 / (s.fov_y_degrees.to_radians() * 0.5).tan(),
            width,
            height,
        }
    }
    pub fn project(&self, p: Vec3) -> Option<(f64, f64, f64)> {
        let d = p - self.position;
        let z = d.dot(self.forward);
        if z <= 0.02 {
            return None;
        }
        Some((
            self.width as f64 * 0.5 + d.dot(self.right) * self.focal / z,
            self.height as f64 * 0.5 - d.dot(self.up) * self.focal / z,
            z,
        ))
    }
    fn ray(&self, x: f64, y: f64) -> Vec3 {
        (self.forward
            + self.right * ((x - self.width as f64 * 0.5) / self.focal)
            + self.up * ((self.height as f64 * 0.5 - y) / self.focal))
            .normalized()
            .unwrap()
    }
    fn point(&self, x: f64, y: f64, z: f64) -> Vec3 {
        self.position
            + self.forward * z
            + self.right * ((x - self.width as f64 * 0.5) * z / self.focal)
            + self.up * ((self.height as f64 * 0.5 - y) * z / self.focal)
    }
}
pub fn fresnel(cosine: f64, ior: f64) -> f64 {
    let c = cosine.clamp(0.0, 1.0);
    let t = (1.0 - (1.0 - c * c) / (ior * ior)).max(0.0).sqrt();
    let rs = (c - ior * t) / (c + ior * t).max(1e-12);
    let rp = (ior * c - t) / (ior * c + t).max(1e-12);
    0.5 * (rs * rs + rp * rp)
}
pub fn transmittance(absorption: f64, length: f64) -> f64 {
    (-absorption.max(0.0) * length.max(0.0)).exp()
}
fn sky(d: Vec3, roughness: f64) -> Vec3 {
    let t = (d.y * 0.5 + 0.5).clamp(0.0, 1.0);
    let mut color = Vec3::new(0.13, 0.17, 0.22).lerp(Vec3::new(0.45, 0.62, 0.80), t);
    for (dir, power, tint) in [
        (Vec3::new(-0.6, 0.8, -0.4), 4.5, Vec3::new(0.8, 0.92, 1.0)),
        (Vec3::new(0.7, 0.4, 0.2), 3.0, Vec3::new(1.0, 0.85, 0.65)),
    ] {
        color += tint
            * (power
                * d.dot(dir.normalized().unwrap())
                    .max(0.0)
                    .powf(100.0 * (1.0 - roughness) + 5.0));
    }
    color
}
fn encode(x: f64) -> u8 {
    let x = x.max(0.0) / (1.0 + x.max(0.0));
    let srgb = if x <= 0.0031308 {
        12.92 * x
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    };
    (srgb.clamp(0.0, 1.0) * 255.0).round() as u8
}
fn components(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x * b.x, a.y * b.y, a.z * b.z)
}
fn smooth(depth: &mut Vec<f64>, width: usize, height: usize, passes: u32, sigma: f64) {
    for _ in 0..passes {
        let mut out = depth.clone();
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                if !depth[i].is_finite() {
                    continue;
                }
                let mut sum = 0.0;
                let mut weight = 0.0;
                for dy in -4_i32..=4 {
                    for dx in -4_i32..=4 {
                        let xx = x as i32 + dx;
                        let yy = y as i32 + dy;
                        if xx < 0 || yy < 0 || xx >= width as i32 || yy >= height as i32 {
                            continue;
                        }
                        let value = depth[yy as usize * width + xx as usize];
                        if !value.is_finite() {
                            continue;
                        }
                        let dz = (value - depth[i]) / sigma;
                        let w = (-((dx * dx + dy * dy) as f64) / 18.0 - dz * dz * 0.5).exp();
                        sum += w * value;
                        weight += w;
                    }
                }
                out[i] = sum / weight;
            }
        }
        *depth = out;
    }
}
pub struct SurfaceFrame {
    pub frame: Frame,
    pub fluid_pixels: usize,
    pub nearest_depth: Vec<f64>,
}
pub fn render(
    c: &Config,
    fluid: &Fluid,
    width: u32,
    height: u32,
    particles_only: bool,
) -> SurfaceFrame {
    let camera = Camera::new(c, width, height);
    let w = width as usize;
    let h = height as usize;
    let len = w * h;
    let mut background = vec![Vec3::ZERO; len];
    let mut solid_depth = vec![f64::INFINITY; len];
    let light = Vec3::new(-0.4, 0.85, -0.3).normalized().unwrap();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let d = camera.ray(x as f64 + 0.5, y as f64 + 0.5);
            let mut color = sky(d, 0.7) * 0.55;
            if let Some(hit) = scene::range(c, camera.position, d) {
                solid_depth[i] = (hit.position_m - camera.position).dot(camera.forward);
                color = match hit.surface {
                    Surface::Ground => {
                        let p = hit.position_m;
                        let checker =
                            ((p.x * 5.0).floor() as i64 + (p.z * 5.0).floor() as i64).rem_euclid(2);
                        let base = if checker == 0 {
                            Vec3::new(0.24, 0.30, 0.34)
                        } else {
                            Vec3::new(0.10, 0.14, 0.17)
                        };
                        let contrast =
                            (1.0 - hit.distance_m / camera.focal * 5.0 / 0.4).clamp(0.0, 1.0);
                        base.lerp(Vec3::new(0.17, 0.22, 0.255), 1.0 - contrast)
                            * (0.3 + 0.7 * light.y)
                    }
                    Surface::TargetWall => {
                        let p = hit.position_m;
                        let line = ((p.x * 4.0).fract().abs() < 0.025)
                            || ((p.y * 4.0).fract().abs() < 0.025);
                        if line {
                            Vec3::new(0.28, 0.32, 0.35)
                        } else {
                            Vec3::new(0.11, 0.15, 0.18)
                        }
                    }
                    Surface::Obstacle { index } => {
                        let normal =
                            crate::liquid::box_normal(hit.position_m, &c.world.obstacles[index]);
                        Vec3::new(0.37, 0.19, 0.075) * (0.22 + 0.78 * normal.dot(light).max(0.0))
                    }
                    Surface::OutsideWall => unreachable!(),
                };
                let fog = (-hit.distance_m / c.environment.visibility_m.max(0.01)).exp();
                color = color * fog + sky(d, 1.0) * 0.4 * (1.0 - fog);
            }
            background[i] = color;
        }
    }
    // Approximate soft contact shadows projected onto the ground; no claim of caustics.
    let mut shadow = vec![0.0_f64; len];
    for p in &fluid.particles {
        let height = (p.position.y - c.world.ground_y_m).max(0.0);
        let floor = p.position - light * (height / light.y);
        if let Some((cx, cy, z)) = camera.project(floor) {
            let radius = (fluid.spacing_m * 0.9 + height * 0.025) * camera.focal / z;
            let r = radius.clamp(1.0, 40.0);
            for y in ((cy - r) as i32).max(0)..=((cy + r) as i32).min(h as i32 - 1) {
                for x in ((cx - r) as i32).max(0)..=((cx + r) as i32).min(w as i32 - 1) {
                    let i = y as usize * w + x as usize;
                    let d =
                        ((x as f64 + 0.5 - cx) / r).powi(2) + ((y as f64 + 0.5 - cy) / r).powi(2);
                    if d < 1.0 && (solid_depth[i] - z).abs() < fluid.spacing_m + height * 0.1 {
                        shadow[i] += 0.12 * (1.0 - d).powi(2) / (1.0 + height * 4.0);
                    }
                }
            }
        }
    }
    for (color, shadow) in background.iter_mut().zip(shadow) {
        *color = *color * (1.0 - 0.65 * shadow.min(1.0));
    }
    let mut depth = vec![f64::INFINITY; len];
    let mut thickness = vec![0.0_f64; len];
    for particle in &fluid.particles {
        // A wetting parcel is a sessile cap: the solid clips its sphere to the parcel volume.
        let (center, radius, cap) = fluid.splat(particle);
        let mass_weight = if cap {
            1.0
        } else {
            fluid.particle_volume_m3 / (4.0 / 3.0 * PI * radius.powi(3))
        };
        let Some((cx, cy, z)) = camera.project(center) else {
            continue;
        };
        if z <= radius + 0.02 {
            continue;
        }
        let r = (radius * camera.focal / z).max(0.8);
        for y in ((cy - r) as i32).max(0)..=((cy + r) as i32).min(h as i32 - 1) {
            for x in ((cx - r) as i32).max(0)..=((cx + r) as i32).min(w as i32 - 1) {
                let d = ((x as f64 + 0.5 - cx) / r).powi(2) + ((y as f64 + 0.5 - cy) / r).powi(2);
                if d >= 1.0 {
                    continue;
                }
                let nz = (1.0 - d).sqrt();
                let front = z - radius * nz;
                let i = y as usize * w + x as usize;
                if front >= solid_depth[i] {
                    continue;
                }
                depth[i] = depth[i].min(front);
                thickness[i] +=
                    (2.0 * radius * nz).min((solid_depth[i] - front).max(0.0)) * mass_weight;
            }
        }
    }
    if !particles_only {
        smooth(
            &mut depth,
            w,
            h,
            c.render.liquid.smoothing_passes,
            fluid.spacing_m * 1.2,
        );
    }
    let mut frame = Frame::new(width, height);
    let mut count = 0;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut color = background[i];
            if depth[i].is_finite() && depth[i] < solid_depth[i] {
                count += 1;
                let z = depth[i];
                let p = camera.point(x as f64 + 0.5, y as f64 + 0.5, z);
                let sample = |xx: usize, yy: usize| {
                    let q = depth[yy * w + xx];
                    if q.is_finite() && (q - z).abs() < fluid.spacing_m * 3.0 {
                        camera.point(xx as f64 + 0.5, yy as f64 + 0.5, q)
                    } else {
                        camera.point(xx as f64 + 0.5, yy as f64 + 0.5, z)
                    }
                };
                let dx = sample((x + 1).min(w - 1), y) - sample(x.saturating_sub(1), y);
                let dy = sample(x, y.saturating_sub(1)) - sample(x, (y + 1).min(h - 1));
                let view = (camera.position - p).normalized().unwrap();
                let mut normal = dy.cross(dx).normalized().unwrap_or(-camera.forward);
                if normal.dot(view) < 0.0 {
                    normal = -normal;
                }
                if particles_only {
                    color =
                        Vec3::new(0.07, 0.42, 0.50) * (0.25 + normal.dot(light).max(0.0) * 0.75);
                } else {
                    let n_dot_v = normal.dot(view).clamp(0.0, 1.0);
                    let ior = c.render.liquid.index_of_refraction;
                    let reflection = normal * (2.0 * n_dot_v) - view;
                    let eta = 1.0 / ior;
                    let transmitted = -view * eta
                        + normal
                            * (eta * n_dot_v
                                - (1.0 - eta * eta * (1.0 - n_dot_v * n_dot_v))
                                    .max(0.0)
                                    .sqrt());
                    let optical_length =
                        thickness[i].max(0.0) / normal.dot(transmitted).abs().max(0.2);
                    let exit = p + transmitted * optical_length;
                    let mut refracted = background[i];
                    if let Some((xx, yy, _)) = camera.project(exit) {
                        let xx = xx.floor().clamp(0.0, (w - 1) as f64) as usize;
                        let yy = yy.floor().clamp(0.0, (h - 1) as f64) as usize;
                        let j = yy * w + xx;
                        if solid_depth[j] >= z {
                            refracted = background[j];
                        }
                    }
                    let absorption = c.render.liquid.absorption_m_inv;
                    let tr = Vec3::new(
                        transmittance(absorption.x, optical_length),
                        transmittance(absorption.y, optical_length),
                        transmittance(absorption.z, optical_length),
                    );
                    let f = fresnel(n_dot_v, ior);
                    let scattered =
                        components(Vec3::new(1.0, 1.0, 1.0) - tr, Vec3::new(0.035, 0.20, 0.16));
                    color = (components(refracted, tr) + scattered) * (1.0 - f)
                        + sky(reflection, c.render.liquid.roughness) * f;
                    // GGX direct-light lobe, with Schlick–Smith masking.
                    let half = (light + view).normalized().unwrap();
                    let nl = normal.dot(light).max(0.0);
                    let nh = normal.dot(half).max(0.0);
                    let rough = c.render.liquid.roughness;
                    let alpha2 = rough.powi(4);
                    let distribution = alpha2 / (PI * (nh * nh * (alpha2 - 1.0) + 1.0).powi(2));
                    let k = (rough + 1.0).powi(2) / 8.0;
                    let mask = |v: f64| v / (v * (1.0 - k) + k);
                    let spec = distribution
                        * mask(nl)
                        * mask(n_dot_v)
                        * fresnel(view.dot(half).max(0.0), ior)
                        / (4.0 * n_dot_v.max(1e-4));
                    color += Vec3::new(4.0, 3.8, 3.4) * spec;
                }
            }
            frame.pixel(
                x as i32,
                y as i32,
                [encode(color.x), encode(color.y), encode(color.z)],
            );
        }
    }
    SurfaceFrame {
        frame,
        fluid_pixels: count,
        nearest_depth: depth,
    }
}
