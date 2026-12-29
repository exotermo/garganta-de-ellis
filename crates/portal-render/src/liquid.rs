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
use std::f64::consts::PI;

#[derive(Debug, Clone)]
pub struct Particle {
    pub position: Vec3,
    pub velocity: Vec3,
    pub age_s: f64,
    /// Face the particle wets, if any; see [`Film`].
    pub film: Option<Film>,
    /// A wetting particle that is uncompressed and only drains with its film. It moves with
    /// the drainage and is a fixed boundary for arriving liquid, skipping the pressure solve.
    pub settled: bool,
}
/// A particle that wets a solid face stays on the face plane (`normal·x = plane_m + r`) and
/// drains along it like a thin power-law film. It leaves the face only past the face edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Film {
    pub normal: Vec3,
    pub plane_m: f64,
    pub surface: Surface,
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
    neighbors: Neighbors,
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
/// Neighbor lists in one flat buffer, rebuilt in place without per-particle allocation.
/// Cells are spatially hashed into a counting-sorted table; each candidate's real cell is
/// compared, so hash collisions never add or repeat a neighbor. For every particle the
/// order is cell (dx, dy, dz) then particle index, exactly as with one list per cell.
#[derive(Default)]
struct Neighbors {
    cells: Vec<(i64, i64, i64)>,
    starts: Vec<usize>,
    sorted: Vec<usize>,
    offsets: Vec<usize>,
    list: Vec<usize>,
}
impl Neighbors {
    fn bucket(cell: (i64, i64, i64), size: usize) -> usize {
        let hash = (cell.0.wrapping_mul(73_856_093))
            ^ (cell.1.wrapping_mul(19_349_663))
            ^ (cell.2.wrapping_mul(83_492_791));
        // `size` is a power of two, so the mask is the Euclidean remainder.
        (hash as u64 & (size as u64 - 1)) as usize
    }
    /// Lists are filled only for `awake` particles; the others get empty lists but are still
    /// found as neighbors of awake ones.
    fn build(&mut self, positions: &[Vec3], h: f64, awake: &[bool]) {
        let n = positions.len();
        let size = (2 * n).max(1).next_power_of_two();
        self.cells.clear();
        self.cells.extend(positions.iter().map(|p| {
            (
                (p.x / h).floor() as i64,
                (p.y / h).floor() as i64,
                (p.z / h).floor() as i64,
            )
        }));
        self.starts.clear();
        self.starts.resize(size + 1, 0);
        for &cell in &self.cells {
            self.starts[Self::bucket(cell, size) + 1] += 1;
        }
        for b in 0..size {
            self.starts[b + 1] += self.starts[b];
        }
        self.sorted.clear();
        self.sorted.resize(n, 0);
        let mut fill = self.starts.clone();
        for (i, &cell) in self.cells.iter().enumerate() {
            let b = Self::bucket(cell, size);
            self.sorted[fill[b]] = i;
            fill[b] += 1;
        }
        self.offsets.clear();
        self.list.clear();
        self.offsets.push(0);
        for (i, &p) in positions.iter().enumerate() {
            if !awake[i] {
                self.offsets.push(self.list.len());
                continue;
            }
            let (x, y, z) = self.cells[i];
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        let cell = (x + dx, y + dy, z + dz);
                        let b = Self::bucket(cell, size);
                        for &j in &self.sorted[self.starts[b]..self.starts[b + 1]] {
                            if self.cells[j] == cell && (p - positions[j]).length() < h {
                                self.list.push(j);
                            }
                        }
                    }
                }
            }
            self.offsets.push(self.list.len());
        }
    }
    fn of(&self, i: usize) -> &[usize] {
        &self.list[self.offsets[i]..self.offsets[i + 1]]
    }
    fn pairs(&self) -> u64 {
        self.list.len() as u64
    }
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
            neighbors: Neighbors::default(),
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
            film: None,
            settled: false,
        });
        self.stats.emitted += 1;
        self.stats.active_particles = self.particles.len();
        Ok(())
    }
    pub fn max_density_ratio(&self) -> f64 {
        let p: Vec<_> = self.particles.iter().map(|p| p.position).collect();
        let h = self.spacing_m * 2.1;
        let mut neighbors = Neighbors::default();
        neighbors.build(&p, h, &vec![true; p.len()]);
        densities(&p, &neighbors, h, self.particle_volume_m3)
            .into_iter()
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
        // The closed demo tank pools liquid in volume; wetting films are for the device scene.
        let adhesion = self.settings.adhesion && self.container.is_none();
        let film = FilmFlow::from_config(c, self.spacing_m);
        for (i, p) in self.particles.iter_mut().enumerate() {
            if let Some(f) = p.film {
                p.velocity = film.velocity(f.normal, p.velocity, dt);
                let (position, f) = on_face(c, f, p.position + p.velocity * dt, radius);
                p.film = f;
                positions.push(position);
                continue;
            }
            let b = Body {
                position: p.position,
                velocity: p.velocity,
            };
            if !model.step_is_resolved(b, dt) {
                return Err(Error("visual particle drag under-resolved".into()));
            }
            p.velocity += model.acceleration_at(b, time_s) * dt;
            let predicted = p.position + p.velocity * dt;
            let (position, contact) = collide(c, p.position, predicted, radius, self.container);
            positions.push(position);
            contacts[i] = contact;
        }
        let awake: Vec<bool> = self.particles.iter().map(|p| !p.settled).collect();
        let h = self.spacing_m * 2.1;
        let volume = self.particle_volume_m3;
        // Neighbors are found once per step and kept through the iterations (Macklin and
        // Müller 2013); a correction moves a particle by at most 0.2 spacing.
        self.neighbors.build(&positions, h, &awake);
        for _ in 0..self.settings.solver_iterations {
            let neighbors = &self.neighbors;
            let mut lambdas = vec![0.0; n];
            for i in 0..n {
                let mut density = 0.0;
                let mut grad_i = Vec3::ZERO;
                let mut sum = 0.0;
                for &j in neighbors.of(i) {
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
                for &j in neighbors.of(i) {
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
            for i in (0..n).filter(|&i| awake[i]) {
                let length = delta[i].length();
                // A film spreads in two dimensions only, so it may take larger in-plane steps.
                let limit = if self.particles[i].film.is_some() {
                    0.5
                } else {
                    0.2
                } * self.spacing_m;
                if length > limit {
                    delta[i] = delta[i] * (limit / length);
                }
                if let Some(f) = self.particles[i].film {
                    // A wetting particle spreads in its face plane; it never needs a ray cast.
                    let (p, f) = on_face(c, f, positions[i] + delta[i], radius);
                    positions[i] = p;
                    self.particles[i].film = f;
                    continue;
                }
                let (p, contact) = collide(
                    c,
                    positions[i],
                    positions[i] + delta[i],
                    radius,
                    self.container,
                );
                positions[i] = p;
                if contact.is_some() {
                    contacts[i] = contact;
                }
            }
            self.stats.neighbor_pairs = neighbors.pairs();
        }
        let velocities: Vec<_> = positions
            .iter()
            .zip(&old)
            .map(|(a, b)| (*a - *b) / dt)
            .collect();
        self.neighbors.build(&positions, h, &awake);
        let neighbors = &self.neighbors;
        for i in 0..n {
            let mut v = velocities[i];
            for &j in neighbors.of(i) {
                let d = positions[i] - positions[j];
                v += (velocities[j] - velocities[i])
                    * (self.settings.viscosity * volume * poly6(d.dot(d), h));
            }
            if let Some(f) = self.particles[i].film {
                v = v - f.normal * v.dot(f.normal);
            } else if let Some((normal, surface)) = contacts[i] {
                if let (true, Some(surface)) = (adhesion, surface) {
                    // Wetting: the normal momentum is absorbed and the tangential part relaxes
                    // through `FilmFlow` from the next step on.
                    v = v - normal * v.dot(normal);
                    self.particles[i].film = Some(Film {
                        normal,
                        plane_m: positions[i].dot(normal) - radius,
                        surface,
                    });
                } else {
                    let vn = v.dot(normal);
                    if vn < 0.0 {
                        v = v - normal * (1.03 * vn);
                    }
                    v = normal * v.dot(normal) + (v - normal * v.dot(normal)) * 0.96;
                }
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
        // Same positions and support as `max_density_ratio`, reusing the final lists; with
        // settled film particles it is the maximum over the awake ones.
        let densities = densities(&positions, &self.neighbors, h, volume);
        self.stats.max_density_ratio = densities.iter().copied().fold(0.0, f64::max);
        for i in (0..n).filter(|&i| awake[i]) {
            let p = &self.particles[i];
            self.particles[i].settled = p.film.is_some_and(|f| {
                densities[i] <= SETTLED_DENSITY
                    && (p.velocity - film.drainage(f.normal)).length() < SETTLED_M_S
            });
        }
        // Compressed liquid wakes the settled film it presses on.
        for i in (0..n).filter(|&i| awake[i] && densities[i] > SETTLED_DENSITY) {
            for &j in self.neighbors.of(i) {
                self.particles[j].settled = false;
            }
        }
        self.stats.peak_density_ratio = self
            .stats
            .peak_density_ratio
            .max(self.stats.max_density_ratio);
        Ok(())
    }
}
/// Speed relative to the film drainage below which a wetting particle is settled.
const SETTLED_M_S: f64 = 0.02;
/// Density ratio tolerated in a settled film: the usual few-percent PBF compression error.
const SETTLED_DENSITY: f64 = 1.02;
fn densities(positions: &[Vec3], neighbors: &Neighbors, h: f64, volume: f64) -> Vec<f64> {
    (0..positions.len())
        .map(|i| {
            let p = positions[i];
            neighbors
                .of(i)
                .iter()
                .map(|&j| volume * poly6((p - positions[j]).dot(p - positions[j]), h))
                .sum::<f64>()
        })
        .collect()
}
fn collide(
    c: &Config,
    old: Vec3,
    mut p: Vec3,
    r: f64,
    tank: Option<(Vec3, Vec3)>,
) -> (Vec3, Option<(Vec3, Option<Surface>)>) {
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
        normal = Some((n, Some(hit.surface)));
    }
    if p.y < c.world.ground_y_m + r {
        p.y = c.world.ground_y_m + r;
        normal = Some((Vec3::Y, Some(Surface::Ground)));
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
            normal = Some((n, Some(Surface::TargetWall)));
        }
    }
    for (index, b) in c.world.obstacles.iter().enumerate() {
        let min = b.min_m - Vec3::new(r, r, r);
        let max = b.max_m + Vec3::new(r, r, r);
        if p.x > min.x && p.x < max.x && p.y > min.y && p.y < max.y && p.z > min.z && p.z < max.z {
            let n = box_normal(p, b);
            let center = (min + max) * 0.5;
            let half = (max - min) * 0.5;
            let extent = half.x * n.x.abs() + half.y * n.y.abs() + half.z * n.z.abs();
            p += n * (extent - (p - center).dot(n));
            normal = Some((n, Some(Surface::Obstacle { index })));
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
                normal = Some((axis, None));
            } else if q > hi {
                p += axis * (hi - q);
                normal = Some((-axis, None));
            }
        }
    }
    (p, normal)
}
/// Thin-film drainage of the power-law liquid `τ = K γ̇ⁿ` on a face (Nusselt film).
/// Mean velocity `u = n/(2n+1) (ρ g_t / K)^{1/n} δ^{(n+1)/n}` for a film of thickness δ,
/// here one particle spacing; tangential velocity relaxes to it with `τ_v = ρ δ² / μ_eff`,
/// `μ_eff = K γ̇^{n-1}`, `γ̇ = |v_t| / δ`. Visual model with uncalibrated rheology.
pub struct FilmFlow {
    gravity: Vec3,
    density: f64,
    consistency: f64,
    flow_index: f64,
    thickness: f64,
}
impl FilmFlow {
    pub fn from_config(c: &Config, thickness_m: f64) -> Self {
        Self {
            gravity: Vec3::new(0.0, -c.earth.gravity_m_s2, 0.0),
            density: c.fluid.density_kg_m3,
            consistency: c.fluid.consistency_pa_sn,
            flow_index: c.fluid.flow_index,
            thickness: thickness_m,
        }
    }
    /// Mean drainage velocity on a face with outward `normal`.
    pub fn drainage(&self, normal: Vec3) -> Vec3 {
        let g_t = self.gravity - normal * self.gravity.dot(normal);
        let g = g_t.length();
        if g < 1e-12 {
            return Vec3::ZERO;
        }
        let n = self.flow_index;
        let u = n / (2.0 * n + 1.0)
            * (self.density * g / self.consistency).powf(1.0 / n)
            * self.thickness.powf((n + 1.0) / n);
        g_t * (u / g)
    }
    /// Velocity after `dt` on the face: no normal part, tangential part relaxed exactly
    /// (exponential) toward the drainage velocity.
    pub fn velocity(&self, normal: Vec3, v: Vec3, dt: f64) -> Vec3 {
        let target = self.drainage(normal);
        let tangential = v - normal * v.dot(normal);
        let rate = (tangential - target).length().max(target.length()) / self.thickness;
        let viscosity = self.consistency * rate.max(1e-9).powf(self.flow_index - 1.0);
        let tau = self.density * self.thickness * self.thickness / viscosity;
        target + (tangential - target) * (-dt / tau).exp()
    }
}
/// Keep a wetting particle on its face plane. Past the face edge the film ends and the
/// particle falls freely; reaching the ground moves it to a ground film.
fn on_face(c: &Config, f: Film, p: Vec3, r: f64) -> (Vec3, Option<Film>) {
    let mut p = p + f.normal * (f.plane_m + r - p.dot(f.normal));
    let inside = match f.surface {
        Surface::Ground => true,
        Surface::TargetWall => Wall::from_config(c).fits(p, 0.0, 0.0),
        Surface::Obstacle { index } => {
            let b = &c.world.obstacles[index];
            [
                (f.normal.x, p.x, b.min_m.x, b.max_m.x),
                (f.normal.y, p.y, b.min_m.y, b.max_m.y),
                (f.normal.z, p.z, b.min_m.z, b.max_m.z),
            ]
            .iter()
            .all(|&(n, q, lo, hi)| n != 0.0 || (q >= lo - r && q <= hi + r))
        }
        Surface::OutsideWall => false,
    };
    if !inside {
        return (p, None);
    }
    if f.surface != Surface::Ground && p.y < c.world.ground_y_m + r {
        p.y = c.world.ground_y_m + r;
        return (
            p,
            Some(Film {
                normal: Vec3::Y,
                plane_m: c.world.ground_y_m,
                surface: Surface::Ground,
            }),
        );
    }
    (p, Some(f))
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
        let intervals = ((s.time_s - self.last_time) / (1.0 / 240.0) - 1e-9)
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
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    /// The previous per-cell `HashMap` lists, kept as the reference for order and content.
    fn reference(positions: &[Vec3], h: f64) -> Vec<Vec<usize>> {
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
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        for dz in -1..=1 {
                            for &j in grid.get(&(x + dx, y + dy, z + dz)).into_iter().flatten() {
                                if (p - positions[j]).length() < h {
                                    list.push(j);
                                }
                            }
                        }
                    }
                }
                list
            })
            .collect()
    }
    #[test]
    fn flat_neighbors_match_the_per_cell_lists_in_content_and_order() {
        let h = 0.01;
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        // Dense blob, sparse spray and negative coordinates in one set.
        let positions: Vec<_> = (0..700)
            .map(|i| {
                let scale = if i % 3 == 0 { 0.3 } else { 0.03 };
                Vec3::new(next() - 0.5, next() - 0.2, next() - 0.5) * scale
            })
            .collect();
        let mut flat = Neighbors::default();
        for count in [0, 1, 37, 700] {
            flat.build(&positions[..count], h, &vec![true; count]);
            let expected = reference(&positions[..count], h);
            for (i, list) in expected.iter().enumerate() {
                assert_eq!(flat.of(i), list.as_slice(), "particle {i} of {count}");
            }
        }
    }
}
