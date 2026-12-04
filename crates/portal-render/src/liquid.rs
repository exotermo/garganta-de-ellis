//! Bounded visual PBF solver. No feedback to the calibrated core trajectory or resources.
use portal_core::{
    Config, DomainEvent, Error, Result, Snapshot,
    domain::EventKind,
    liquid_settings::LiquidSettings,
    math::Vec3,
    physics::ballistics::{Ballistics, Body, Wall},
    scene::{self, Surface},
};
use serde::Serialize;
use std::{collections::HashMap, f64::consts::PI};

#[derive(Debug, Clone)]
pub struct Particle {
    pub position: Vec3,
    pub velocity: Vec3,
    pub age_s: f64,
}
#[derive(Debug, Clone, Default, Serialize)]
pub struct LiquidStats {
    pub active_particles: usize,
    pub emitted: u64,
    pub expired: u64,
    pub budget_dropped: u64,
    pub substeps: u64,
    pub neighbor_pairs: u64,
    pub max_density_ratio: f64,
    pub peak_density_ratio: f64,
}
pub struct Fluid {
    pub particles: Vec<Particle>,
    pub stats: LiquidStats,
    pub settings: LiquidSettings,
    pub particle_volume_m3: f64,
    pub spacing_m: f64,
    /// Optional closed test tank; separate from the device scenario.
    pub container: Option<(Vec3, Vec3)>,
}
fn poly6(r2: f64, h: f64) -> f64 {
    if r2 >= h * h {
        0.0
    } else {
        315.0 / (64.0 * PI * h.powi(9)) * (h * h - r2).powi(3)
    }
}
fn spiky(d: Vec3, h: f64) -> Vec3 {
    let r = d.length();
    if r <= 1e-12 || r >= h {
        Vec3::ZERO
    } else {
        d * (-45.0 / (PI * h.powi(6)) * (h - r).powi(2) / r)
    }
}
fn neighborhood(positions: &[Vec3], h: f64) -> Vec<Vec<usize>> {
    let cell = |p: Vec3| {
        (
            (p.x / h).floor() as i64,
            (p.y / h).floor() as i64,
            (p.z / h).floor() as i64,
        )
    };
    let mut grid: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
    for (i, &p) in positions.iter().enumerate() {
        grid.entry(cell(p)).or_default().push(i);
    }
    positions
        .iter()
        .map(|&p| {
            let (x, y, z) = cell(p);
            let mut list = Vec::new();
            // Fixed cell and insertion order: hash-map iteration never determines the result.
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        if let Some(indices) = grid.get(&(x + dx, y + dy, z + dz)) {
                            for &j in indices {
                                if (p - positions[j]).length() < h {
                                    list.push(j);
                                }
                            }
                        }
                    }
                }
            }
            list
        })
        .collect()
}
impl Fluid {
    pub fn new(settings: LiquidSettings, particle_volume_m3: f64) -> Result<Self> {
        settings.validate()?;
        if !particle_volume_m3.is_finite() || !(1e-18..=1.0).contains(&particle_volume_m3) {
            return Err(Error("invalid visual particle volume".into()));
        }
        Ok(Self {
            particles: Vec::new(),
            stats: LiquidStats::default(),
            spacing_m: particle_volume_m3.cbrt(),
            settings,
            particle_volume_m3,
            container: None,
        })
    }
    pub fn radius_m(&self) -> f64 {
        self.spacing_m * 0.48
    }
    pub fn add(&mut self, position: Vec3, velocity: Vec3, age_s: f64) -> Result<()> {
        if !position.is_finite() || !velocity.is_finite() || !age_s.is_finite() || age_s < 0.0 {
            return Err(Error("invalid visual particle".into()));
        }
        if self.particles.len() >= self.settings.max_particles {
            self.stats.budget_dropped += 1;
            return Ok(());
        }
        self.particles.push(Particle {
            position,
            velocity,
            age_s,
        });
        self.stats.emitted += 1;
        self.stats.active_particles = self.particles.len();
        Ok(())
    }
    pub fn max_density_ratio(&self) -> f64 {
        let p: Vec<_> = self.particles.iter().map(|p| p.position).collect();
        let h = self.spacing_m * 2.1;
        neighborhood(&p, h)
            .iter()
            .enumerate()
            .map(|(i, n)| {
                n.iter()
                    .map(|&j| self.particle_volume_m3 * poly6((p[i] - p[j]).dot(p[i] - p[j]), h))
                    .sum::<f64>()
            })
            .fold(0.0, f64::max)
    }
    pub fn step(&mut self, c: &Config, time_s: f64, dt: f64) -> Result<()> {
        if !dt.is_finite() || dt <= 0.0 || dt > 1.0 / 240.0 + 1e-12 || !time_s.is_finite() {
            return Err(Error(
                "visual liquid needs finite steps in (0,1/240]".into(),
            ));
        }
        self.stats.substeps += 1;
        for p in &mut self.particles {
            p.age_s += dt;
        }
        let old_count = self.particles.len();
        self.particles
            .retain(|p| p.age_s <= self.settings.lifetime_s);
        self.stats.expired += (old_count - self.particles.len()) as u64;
        let n = self.particles.len();
        self.stats.active_particles = n;
        if n == 0 {
            return Ok(());
        }
        let model = Ballistics::from_config(c);
        let old: Vec<_> = self.particles.iter().map(|p| p.position).collect();
        let mut positions = Vec::with_capacity(n);
        let mut contacts = vec![None; n];
        let radius = self.radius_m();
        for (i, p) in self.particles.iter_mut().enumerate() {
            let b = Body {
                position: p.position,
                velocity: p.velocity,
            };
            if !model.step_is_resolved(b, dt) {
                return Err(Error("visual particle drag under-resolved".into()));
            }
            p.velocity += model.acceleration_at(b, time_s) * dt;
            let predicted = p.position + p.velocity * dt;
            let (position, normal) = collide(c, p.position, predicted, radius, self.container);
            positions.push(position);
            contacts[i] = normal;
        }
        let h = self.spacing_m * 2.1;
        let volume = self.particle_volume_m3;
        for _ in 0..self.settings.solver_iterations {
            let neighbors = neighborhood(&positions, h);
            let mut lambdas = vec![0.0; n];
            for i in 0..n {
                let mut density = 0.0;
                let mut grad_i = Vec3::ZERO;
                let mut sum = 0.0;
                for &j in &neighbors[i] {
                    let d = positions[i] - positions[j];
                    density += volume * poly6(d.dot(d), h);
                    if i != j {
                        let g = spiky(d, h) * volume;
                        grad_i += g;
                        sum += g.dot(g);
                    }
                }
                // Compression-only constraints preserve free surfaces without pulling isolated drops apart.
                lambdas[i] =
                    -(density - 1.0).max(0.0) / (sum + grad_i.dot(grad_i) + 0.01 / (h * h));
            }
            let mut delta = vec![Vec3::ZERO; n];
            let reference = poly6((0.3 * h).powi(2), h);
            for i in 0..n {
                for &j in &neighbors[i] {
                    if i != j {
                        let d = positions[i] - positions[j];
                        let ratio = poly6(d.dot(d), h) / reference;
                        let pressure = -0.0001 * h * h * ratio.powi(4);
                        delta[i] += spiky(d, h) * (volume * (lambdas[i] + lambdas[j] + pressure));
                        let r = d.length();
                        // Small symmetric attraction in the support: an artistic cohesion, not measured surface tension.
                        if r > self.spacing_m && r < h {
                            delta[i] += d * (-self.settings.cohesion * (1.0 - r / h));
                        }
                    }
                }
            }
            for i in 0..n {
                let length = delta[i].length();
                let limit = 0.2 * self.spacing_m;
                if length > limit {
                    delta[i] = delta[i] * (limit / length);
                }
                let (p, normal) = collide(
                    c,
                    positions[i],
                    positions[i] + delta[i],
                    radius,
                    self.container,
                );
                positions[i] = p;
                if normal.is_some() {
                    contacts[i] = normal;
                }
            }
            self.stats.neighbor_pairs = neighbors.iter().map(|n| n.len() as u64).sum();
        }
        let velocities: Vec<_> = positions
            .iter()
            .zip(&old)
            .map(|(a, b)| (*a - *b) / dt)
            .collect();
        let neighbors = neighborhood(&positions, h);
        for i in 0..n {
            let mut v = velocities[i];
            for &j in &neighbors[i] {
                let d = positions[i] - positions[j];
                v += (velocities[j] - velocities[i])
                    * (self.settings.viscosity * volume * poly6(d.dot(d), h));
            }
            if let Some(normal) = contacts[i] {
                let vn = v.dot(normal);
                if vn < 0.0 {
                    v = v - normal * (1.03 * vn);
                }
                v = normal * v.dot(normal) + (v - normal * v.dot(normal)) * 0.96;
            }
            if !positions[i].is_finite()
                || !v.is_finite()
                || positions[i].length() > 1e7
                || v.length() > 10000.0
            {
                return Err(Error(
                    "unstable visual PBF state; reduce step or visual coefficients".into(),
                ));
            }
            self.particles[i].position = positions[i];
            self.particles[i].velocity = v;
        }
        self.stats.max_density_ratio = self.max_density_ratio();
        self.stats.peak_density_ratio = self
            .stats
            .peak_density_ratio
            .max(self.stats.max_density_ratio);
        Ok(())
    }
}
fn collide(
    c: &Config,
    old: Vec3,
    mut p: Vec3,
    r: f64,
    tank: Option<(Vec3, Vec3)>,
) -> (Vec3, Option<Vec3>) {
    let mut normal = None;
    let movement = p - old;
    let length = movement.length();
    if length > 1e-12
        && let Some(hit) = scene::range(c, old, movement)
        && hit.distance_m <= length + r
    {
        let n = match hit.surface {
            Surface::Ground => Vec3::Y,
            Surface::TargetWall => {
                let n = Wall::from_config(c).normal;
                if n.dot(movement) > 0.0 { -n } else { n }
            }
            Surface::Obstacle { index } => box_normal(hit.position_m, &c.world.obstacles[index]),
            Surface::OutsideWall => unreachable!(),
        };
        p = hit.position_m + n * r;
        normal = Some(n);
    }
    if p.y < c.world.ground_y_m + r {
        p.y = c.world.ground_y_m + r;
        normal = Some(Vec3::Y);
    }
    if c.world.wall_solid {
        let wall = Wall::from_config(c);
        let side = if (c.world.emitter_m - wall.center).dot(wall.normal) >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let n = wall.normal * side;
        let d = (p - wall.center).dot(n);
        if d < r && (old - wall.center).dot(n) >= 0.0 && wall.fits(p, 0.0, 0.0) {
            p += n * (r - d);
            normal = Some(n);
        }
    }
    for b in &c.world.obstacles {
        let min = b.min_m - Vec3::new(r, r, r);
        let max = b.max_m + Vec3::new(r, r, r);
        if p.x > min.x && p.x < max.x && p.y > min.y && p.y < max.y && p.z > min.z && p.z < max.z {
            let n = box_normal(p, b);
            let center = (min + max) * 0.5;
            let half = (max - min) * 0.5;
            let extent = half.x * n.x.abs() + half.y * n.y.abs() + half.z * n.z.abs();
            p += n * (extent - (p - center).dot(n));
            normal = Some(n);
        }
    }
    if let Some((min, max)) = tank {
        for (axis, lo, hi) in [
            (Vec3::new(1.0, 0.0, 0.0), min.x + r, max.x - r),
            (Vec3::Y, min.y + r, max.y - r),
            (Vec3::Z, min.z + r, max.z - r),
        ] {
            let q = p.dot(axis);
            if q < lo {
                p += axis * (lo - q);
                normal = Some(axis);
            } else if q > hi {
                p += axis * (hi - q);
                normal = Some(-axis);
            }
        }
    }
    (p, normal)
}
pub(crate) fn box_normal(p: Vec3, b: &portal_core::scene::SolidBox) -> Vec3 {
    [
        ((p.x - b.min_m.x).abs(), Vec3::new(-1.0, 0.0, 0.0)),
        ((p.x - b.max_m.x).abs(), Vec3::new(1.0, 0.0, 0.0)),
        ((p.y - b.min_m.y).abs(), -Vec3::Y),
        ((p.y - b.max_m.y).abs(), Vec3::Y),
        ((p.z - b.min_m.z).abs(), -Vec3::Z),
        ((p.z - b.max_m.z).abs(), Vec3::Z),
    ]
    .into_iter()
    .min_by(|a, b| a.0.total_cmp(&b.0))
    .unwrap()
    .1
}
struct Emission {
    start: f64,
    next: usize,
    shot: u64,
}
pub struct LiquidEffects {
    pub fluid: Fluid,
    last_time: f64,
    last_tick: u64,
    emissions: Vec<Emission>,
}
impl LiquidEffects {
    pub fn new(c: &Config) -> Self {
        Self {
            fluid: Fluid::new(
                c.render.liquid.clone(),
                c.fluid.shot_ml * 1e-6 / c.render.liquid.particles_per_shot as f64,
            )
            .expect("validated liquid configuration"),
            last_time: 0.0,
            last_tick: 0,
            emissions: Vec::new(),
        }
    }
    pub fn observe(&mut self, c: &Config, s: &Snapshot, events: &[DomainEvent]) -> Result<()> {
        if !c.render.liquid.enabled {
            return Ok(());
        }
        if s.tick < self.last_tick {
            *self = Self::new(c);
        }
        if s.tick == self.last_tick {
            return Ok(());
        }
        if s.tick != self.last_tick + 1 {
            return Err(Error(
                "liquid observe requires every core tick; render frequency may vary".into(),
            ));
        }
        for e in events {
            if matches!(e.kind, EventKind::ShotFired { .. }) {
                self.emissions.push(Emission {
                    start: e.time_s,
                    next: 0,
                    shot: e.sequence,
                });
            }
        }
        let intervals = ((s.time_s - self.last_time) / (1.0 / 480.0) - 1e-9)
            .ceil()
            .max(1.0) as u32;
        let dt = (s.time_s - self.last_time) / intervals as f64;
        for k in 0..intervals {
            let t = self.last_time + k as f64 * dt;
            self.fluid.step(c, t, dt)?;
            let count = c.render.liquid.particles_per_shot;
            let direction = c.world.aim.normalized().unwrap();
            let helper = if direction.y.abs() < 0.9 {
                Vec3::Y
            } else {
                Vec3::Z
            };
            let right = direction.cross(helper).normalized().unwrap();
            let up = right.cross(direction);
            let nozzle = (c.fluid.shot_ml * 1e-6
                / (c.fluid.muzzle_speed_m_s * c.render.liquid.discharge_s * PI))
                .sqrt();
            let model = Ballistics::from_config(c);
            for emission in &mut self.emissions {
                while emission.next < count {
                    let j = emission.next;
                    let birth = emission.start
                        + (j as f64 + 0.5) / count as f64 * c.render.liquid.discharge_s;
                    if birth > t + dt + 1e-12 {
                        break;
                    }
                    let phase = (j as f64 + emission.shot as f64 * 0.73) * 2.399963229728653;
                    let radial = nozzle * ((j as f64 * 0.61803398875).fract()).sqrt();
                    let offset = (right * phase.cos() + up * phase.sin()) * radial;
                    let velocity = direction * c.fluid.muzzle_speed_m_s
                        + offset * (0.4 / c.render.liquid.discharge_s);
                    let body = model.advance_at(
                        Body {
                            position: c.world.emitter_m + offset,
                            velocity,
                        },
                        (t + dt - birth).max(0.0),
                        birth,
                    );
                    let (position, _) = collide(
                        c,
                        c.world.emitter_m + offset,
                        body.position,
                        self.fluid.radius_m(),
                        None,
                    );
                    self.fluid
                        .add(position, body.velocity, (t + dt - birth).max(0.0))?;
                    emission.next += 1;
                }
            }
            self.emissions.retain(|e| e.next < count);
        }
        self.last_time = s.time_s;
        self.last_tick = s.tick;
        Ok(())
    }
}
