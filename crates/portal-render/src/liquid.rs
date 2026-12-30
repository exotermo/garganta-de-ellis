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
    /// Stable identity for the deterministic breakup and splash draws.
    pub id: u64,
    /// Age at which the jet parcel leaves the intact core and becomes spray.
    pub breakup_s: f64,
    /// Part of a spray or splash droplet, outside the intact jet core.
    pub broken: bool,
    /// Local film thickness estimated from the wetting neighbors, in meters.
    pub thickness_m: f64,
    /// Radius of the patch this parcel covers after spreading on impact (Laan et al. 2014);
    /// 0 while it is not wetting a face. Drawn as a sessile cap, see [`Fluid::splat`].
    pub footprint_m: f64,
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
    /// Parcels that left the intact jet core as spray.
    pub broken_up: u64,
    /// Parcels ejected as splash droplets on impact.
    pub splashed: u64,
    /// Wall film taken in by the growing opening it anchors.
    pub absorbed: u64,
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
    /// Sphere that draws a parcel: `(center, radius, cap)`. In flight it is the parcel sphere
    /// of radius `spacing · surface_radius_factor`. A parcel wetting a face is a sessile
    /// spherical cap of base radius `a` (its footprint) and the parcel volume
    /// `V = π h (3a² + h²)/6`, drawn as the part of a sphere of radius `R = (a² + h²)/(2h)`
    /// that stands out of the face; `cap` is then true and the solid clips the rest.
    pub fn splat(&self, p: &Particle) -> (Vec3, f64, bool) {
        let sphere = self.spacing_m * self.settings.surface_radius_factor;
        match p.film {
            Some(f) if p.footprint_m > sphere => {
                let a = p.footprint_m;
                let h = cap_height(self.particle_volume_m3, a);
                let big = (a * a + h * h) / (2.0 * h);
                let base = p.position - f.normal * (p.position.dot(f.normal) - f.plane_m);
                (base + f.normal * (h - big), big, true)
            }
            _ => (p.position, sphere, false),
        }
    }
    pub fn add(&mut self, position: Vec3, velocity: Vec3, age_s: f64) -> Result<()> {
        self.add_jet(position, velocity, age_s, f64::INFINITY)
    }
    /// Adds a jet parcel that breaks up into spray at age `breakup_s`.
    pub fn add_jet(
        &mut self,
        position: Vec3,
        velocity: Vec3,
        age_s: f64,
        breakup_s: f64,
    ) -> Result<()> {
        if breakup_s.is_nan() || breakup_s < 0.0 {
            return Err(Error("invalid visual breakup time".into()));
        }
        if !position.is_finite() || !velocity.is_finite() || !age_s.is_finite() || age_s < 0.0 {
            return Err(Error("invalid visual particle".into()));
        }
        if self.particles.len() >= self.settings.max_particles {
            // A new parcel replaces the oldest settled film; with none, it is dropped.
            let oldest = self
                .particles
                .iter()
                .enumerate()
                .filter(|(_, p)| p.settled)
                .max_by(|a, b| a.1.age_s.total_cmp(&b.1.age_s))
                .map(|(i, _)| i);
            self.stats.budget_dropped += 1;
            match oldest {
                Some(i) => {
                    self.particles.remove(i);
                }
                None => return Ok(()),
            }
        }
        self.particles.push(Particle {
            position,
            velocity,
            age_s,
            film: None,
            settled: false,
            id: self.stats.emitted,
            breakup_s,
            broken: false,
            thickness_m: self.spacing_m,
            footprint_m: 0.0,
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
        let rheology = Rheology::from_config(c);
        let spread = rheology.spray_half_angle().tan();
        let mut incoming = vec![Vec3::ZERO; n];
        let clear = Clearance::new(c, self.container);
        let detach = 3.0 * self.spacing_m;
        for (i, p) in self.particles.iter_mut().enumerate() {
            if let Some(f) = p.film {
                let normal_speed = p.velocity.dot(f.normal) + film.gravity.dot(f.normal) * dt;
                p.velocity = film.velocity(f.normal, p.velocity, dt, p.thickness_m)
                    + f.normal * normal_speed;
                let (position, f) = on_face(c, f, p.position + p.velocity * dt, radius, detach);
                p.film = f;
                if f.is_none() {
                    p.footprint_m = 0.0;
                }
                positions.push(position);
                continue;
            }
            if !p.broken && p.age_s >= p.breakup_s {
                // Aerodynamic breakup: the parcel leaves the core with a lateral velocity
                // inside the spray cone (Reitz and Bracco 1982).
                p.broken = true;
                p.breakup_s = f64::INFINITY;
                self.stats.broken_up += 1;
                let speed = p.velocity.length();
                if let Some(axis) = p.velocity.normalized() {
                    let helper = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::Z };
                    let a = axis.cross(helper).normalized().unwrap();
                    let b = axis.cross(a);
                    // Parcels break up in groups that fly on as one droplet.
                    let drop = p.id / DROPLET_PARCELS;
                    let phi = 2.0 * PI * draw(drop, 1);
                    let lateral = speed * spread * draw(drop, 2).sqrt();
                    p.velocity += (a * phi.cos() + b * phi.sin()) * lateral;
                }
            }
            let b = Body {
                position: p.position,
                velocity: p.velocity,
            };
            if !model.step_is_resolved(b, dt) {
                return Err(Error("visual particle drag under-resolved".into()));
            }
            p.velocity += model.acceleration_at(b, time_s) * dt;
            incoming[i] = p.velocity;
            let predicted = p.position + p.velocity * dt;
            if clear.of(p.position, (predicted - p.position).length() + radius) {
                positions.push(predicted);
                continue;
            }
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
                    let (p, f) = on_face(c, f, positions[i] + delta[i], radius, detach);
                    positions[i] = p;
                    self.particles[i].film = f;
                    if f.is_none() {
                        self.particles[i].footprint_m = 0.0;
                    }
                    continue;
                }
                if clear.of(positions[i], delta[i].length() + radius) {
                    positions[i] += delta[i];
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
        // Settled film particles also get lists every few steps, for their local thickness;
        // in between they keep the last value.
        let refresh = self.stats.substeps.is_multiple_of(THICKNESS_EVERY);
        let listed: Vec<bool> = self
            .particles
            .iter()
            .map(|p| !p.settled || refresh && p.film.is_some())
            .collect();
        self.neighbors.build(&positions, h, &listed);
        let neighbors = &self.neighbors;
        let diameter = (6.0 * volume / PI).cbrt();
        for i in 0..n {
            let mut v = velocities[i];
            for &j in neighbors.of(i) {
                let d = positions[i] - positions[j];
                v += (velocities[j] - velocities[i])
                    * (self.settings.viscosity * volume * poly6(d.dot(d), h));
            }
            if let Some(f) = self.particles[i].film {
                // On the face itself the liquid cannot move into it; a lifted layer can.
                let gap = positions[i].dot(f.normal) - f.plane_m - radius;
                if gap < 1e-9 && v.dot(f.normal) < 0.0 || !awake[i] {
                    v = v - f.normal * v.dot(f.normal);
                }
            } else if let Some((normal, surface)) = contacts[i] {
                let impact = incoming[i];
                let normal_speed = (-impact.dot(normal)).max(0.0);
                let share = rheology.splash_share(normal_speed, diameter);
                let id = self.particles[i].id / DROPLET_PARCELS;
                if let (true, Some(_)) = (adhesion, surface)
                    && draw(id, 3) < share
                {
                    // Splash (Mundo et al. 1995): a deterministic share of the parcels is
                    // ejected as droplets close to the surface; the rest wets it.
                    let tangential = impact - normal * impact.dot(normal);
                    let base = tangential.normalized().unwrap_or_else(|| {
                        let helper = if normal.y.abs() < 0.9 {
                            Vec3::Y
                        } else {
                            Vec3::Z
                        };
                        normal.cross(helper).normalized().unwrap()
                    });
                    let side = normal.cross(base);
                    let azimuth = (draw(id, 4) - 0.5) * 1.5 * PI;
                    let along = base * azimuth.cos() + side * azimuth.sin();
                    let elevation = (10.0 + 30.0 * draw(id, 5)).to_radians();
                    let speed = normal_speed * (0.2 + 0.3 * draw(id, 6));
                    v = (along * elevation.cos() + normal * elevation.sin()) * speed
                        + tangential * 0.3;
                    self.particles[i].broken = true;
                    self.stats.splashed += 1;
                } else if let (true, Some(surface)) = (adhesion, surface) {
                    // Wetting: the normal momentum is absorbed and the tangential part relaxes
                    // through `FilmFlow` from the next step on.
                    v = v - normal * v.dot(normal);
                    self.particles[i].broken = false;
                    // The droplet spreads to β d (Laan et al. 2014), shared by its parcels.
                    let drop = (DROPLET_PARCELS as f64).cbrt() * diameter;
                    let patch = rheology.spread_factor(normal_speed, drop) * drop * 0.5
                        / (DROPLET_PARCELS as f64).sqrt();
                    self.particles[i].footprint_m = patch.max(radius);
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
        self.stats.max_density_ratio = densities
            .iter()
            .zip(&awake)
            .filter(|(_, a)| **a)
            .map(|(d, _)| *d)
            .fold(0.0, f64::max);
        // Local thickness: wetting volume within the support over the support disc.
        let disc = PI * h * h;
        for i in (0..n).filter(|&i| listed[i]) {
            if let Some(f) = self.particles[i].film {
                let count = self
                    .neighbors
                    .of(i)
                    .iter()
                    .filter(|&&j| {
                        self.particles[j]
                            .film
                            .is_some_and(|g| g.surface == f.surface && g.normal == f.normal)
                    })
                    .count();
                self.particles[i].thickness_m = count as f64 * volume / disc;
            }
        }
        for i in (0..n).filter(|&i| listed[i]) {
            let p = &self.particles[i];
            self.particles[i].settled = p.film.is_some_and(|f| {
                densities[i] <= SETTLED_DENSITY
                    && (p.velocity - film.drainage_at(f.normal, p.thickness_m)).length()
                        < SETTLED_M_S
            });
        }
        // Compressed liquid wakes the settled film it presses on.
        let pressing: Vec<usize> = (0..n)
            .filter(|&i| listed[i] && !self.particles[i].settled && densities[i] > SETTLED_DENSITY)
            .collect();
        for i in pressing {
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
/// Parcels per spray or splash droplet: they share their breakup and splash draws.
pub const DROPLET_PARCELS: u64 = 6;
/// Substeps between thickness updates of settled film particles (30 ms at 240 Hz).
const THICKNESS_EVERY: u64 = 8;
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
/// Conservative test that a sphere around a point touches no solid, so the ray cast of
/// [`collide`] can be skipped. It never skips a real contact.
struct Clearance<'a> {
    c: &'a Config,
    wall: Option<Wall>,
    tank: bool,
}
impl<'a> Clearance<'a> {
    fn new(c: &'a Config, tank: Option<(Vec3, Vec3)>) -> Self {
        Self {
            c,
            wall: c.world.wall_solid.then(|| Wall::from_config(c)),
            tank: tank.is_some(),
        }
    }
    fn of(&self, p: Vec3, reach: f64) -> bool {
        let margin = reach * 1.01 + 1e-6;
        !self.tank
            && p.y - self.c.world.ground_y_m > margin
            && self
                .wall
                .as_ref()
                .is_none_or(|w| (p - w.center).dot(w.normal).abs() > margin)
            && self.c.world.obstacles.iter().all(|b| {
                let dx = (b.min_m.x - p.x).max(0.0).max(p.x - b.max_m.x);
                let dy = (b.min_m.y - p.y).max(0.0).max(p.y - b.max_m.y);
                let dz = (b.min_m.z - p.z).max(0.0).max(p.z - b.max_m.z);
                dx * dx + dy * dy + dz * dz > margin * margin
            })
    }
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
/// Herschel–Bulkley liquid `τ = τ_y + K γ̇ⁿ` (`τ_y = 0` is the plain power law), with the
/// dimensionless groups used for the jet breakup and splash criteria. Visual model with
/// uncalibrated rheology.
#[derive(Debug, Clone, Copy)]
pub struct Rheology {
    pub density: f64,
    pub consistency: f64,
    pub flow_index: f64,
    pub yield_stress: f64,
    pub surface_tension: f64,
    pub air_density: f64,
}
/// Splash threshold of the Mundo number `K = We^½ Re^¼` (Mundo et al. 1995).
pub const SPLASH_K: f64 = 57.7;
/// Reitz core-length constant `C` in `L = C d √(ρ_l/ρ_g)`; reported between 7 and 16.
pub const CORE_LENGTH_C: f64 = 10.0;
/// Reitz–Bracco nozzle constant `A = 3 + 0.28 L/d` for an `L/d = 4` nozzle.
pub const SPRAY_A: f64 = 4.12;
impl Rheology {
    pub fn from_config(c: &Config) -> Self {
        Self {
            density: c.fluid.density_kg_m3,
            consistency: c.fluid.consistency_pa_sn,
            flow_index: c.fluid.flow_index,
            yield_stress: c.fluid.yield_stress_pa,
            surface_tension: c.fluid.surface_tension_n_m,
            air_density: c.environment.density_kg_m3(c.earth.air_density_kg_m3),
        }
    }
    /// Apparent viscosity `μ = τ_y/γ̇ + K γ̇^{n−1}` in Pa s.
    pub fn viscosity(&self, rate: f64) -> f64 {
        let rate = rate.max(1e-9);
        self.yield_stress / rate + self.consistency * rate.powf(self.flow_index - 1.0)
    }
    /// Ohnesorge number `μ/√(ρσd)` at the shear rate `rate`.
    pub fn ohnesorge(&self, d: f64, rate: f64) -> f64 {
        self.viscosity(rate) / (self.density * self.surface_tension * d).sqrt()
    }
    /// Mundo number `K = We^½ Re^¼` of an impact at normal speed `v` of a parcel of
    /// diameter `d`, with the viscosity at the impact shear rate `v/d`.
    pub fn splash_number(&self, v: f64, d: f64) -> f64 {
        if v <= 0.0 {
            return 0.0;
        }
        let mu = self.viscosity(v / d);
        let we = self.density * v * v * d / self.surface_tension;
        let re = self.density * v * d / mu;
        we.sqrt() * re.powf(0.25)
    }
    /// Maximum spreading factor `β = D_max/d = Re^{1/5} √P/(A + √P)`, `P = We Re^{−2/5}`,
    /// `A = 1.24` (Laan et al. 2014), with the viscosity at the impact shear rate `v/d`.
    pub fn spread_factor(&self, v: f64, d: f64) -> f64 {
        if v <= 0.0 {
            return 1.0;
        }
        let mu = self.viscosity(v / d);
        let re = self.density * v * d / mu;
        let we = self.density * v * v * d / self.surface_tension;
        let p = we * re.powf(-0.4);
        (re.powf(0.2) * p.sqrt() / (1.24 + p.sqrt())).max(1.0)
    }
    /// Share of parcels splashed by an impact at normal speed `v`. Mundo's fit is for
    /// drops of low viscosity; with `Oh ≥ 1` viscosity dominates and the drop only deposits.
    pub fn splash_share(&self, v: f64, d: f64) -> f64 {
        if v <= 0.0 || self.ohnesorge(d, v / d) >= 1.0 {
            0.0
        } else {
            splash_fraction(self.splash_number(v, d))
        }
    }
    /// Intact core length of a jet of speed `v` and diameter `d`, or `None` when the gas
    /// Weber number stays below the Pilch–Erdman critical value `12(1 + 1.077 Oh^1.6)`.
    pub fn breakup_length(&self, v: f64, d: f64) -> Option<f64> {
        let we_gas = self.air_density * v * v * d / self.surface_tension;
        let oh = self.ohnesorge(d, v / d);
        let critical = 12.0 * (1.0 + 1.077 * oh.powf(1.6));
        (we_gas > critical).then(|| CORE_LENGTH_C * d * (self.density / self.air_density).sqrt())
    }
    /// Spray half angle, `tan(θ/2) = (4π/A) √(ρ_g/ρ_l) √3/6` (Reitz and Bracco 1982).
    pub fn spray_half_angle(&self) -> f64 {
        (4.0 * PI / SPRAY_A * (self.air_density / self.density).sqrt() * 3f64.sqrt() / 6.0).atan()
    }
}
/// Largest share of impacting parcels ejected as splash; a visual choice inside the 0.2–0.8
/// range reported for drops, kept low because the yield-stress gel and the film it lands on
/// damp the splash.
pub const SPLASH_MAX_FRACTION: f64 = 0.35;
/// Height `h` of a spherical cap of volume `v` and base radius `a`: the real root of
/// `π h (3a² + h²)/6 = v`, by Newton from the thin-cap value `2v/(πa²)`.
pub fn cap_height(v: f64, a: f64) -> f64 {
    let mut h = 2.0 * v / (PI * a * a);
    for _ in 0..8 {
        let f = PI * h * (3.0 * a * a + h * h) / 6.0 - v;
        h -= f / (PI * (a * a + h * h) / 2.0);
    }
    h
}
/// Share of impacting parcels ejected as splash: none up to `K_c`, rising toward the maximum.
pub fn splash_fraction(k: f64) -> f64 {
    if k <= SPLASH_K {
        0.0
    } else {
        SPLASH_MAX_FRACTION * (1.0 - SPLASH_K / k)
    }
}
/// Deterministic uniform draw in [0, 1) from a parcel identity and a salt (SplitMix64).
fn draw(id: u64, salt: u64) -> f64 {
    let mut z = id
        .wrapping_mul(0x9e37_79b9_7f4a_7c15)
        .wrapping_add(salt.wrapping_mul(0xbf58_476d_1ce4_e5b9));
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}
/// Thin-film drainage of the Herschel–Bulkley liquid on a face. With the wall stress
/// `τ_w = ρ g_t δ` below `τ_y` the film holds. Otherwise the sheared layer is
/// `δ_s = δ(1 − ξ)`, `ξ = τ_y/τ_w`, under a plug moving at
/// `u_p = n/(n+1) (ρ g_t/K)^{1/n} δ_s^{(n+1)/n}`, and the mean velocity is
/// `u = u_p (1 − (1 − ξ) n/(2n+1))`; for `τ_y = 0` this is the power-law Nusselt film.
/// Tangential velocity relaxes to it with `τ_v = ρ δ²/μ`, `μ` the apparent viscosity at
/// `γ̇ = max(|v_t − u|, |u|)/δ`.
pub struct FilmFlow {
    gravity: Vec3,
    rheology: Rheology,
    thickness: f64,
}
impl FilmFlow {
    pub fn from_config(c: &Config, thickness_m: f64) -> Self {
        Self {
            gravity: Vec3::new(0.0, -c.earth.gravity_m_s2, 0.0),
            rheology: Rheology::from_config(c),
            thickness: thickness_m,
        }
    }
    /// Mean drainage velocity on a face with outward `normal`, at the default thickness.
    pub fn drainage(&self, normal: Vec3) -> Vec3 {
        self.drainage_at(normal, self.thickness)
    }
    /// Mean drainage velocity of a film of thickness `delta`.
    pub fn drainage_at(&self, normal: Vec3, delta: f64) -> Vec3 {
        let g_t = self.gravity - normal * self.gravity.dot(normal);
        let g = g_t.length();
        if g < 1e-12 {
            return Vec3::ZERO;
        }
        let r = &self.rheology;
        let wall_stress = r.density * g * delta;
        if wall_stress <= r.yield_stress {
            return Vec3::ZERO;
        }
        let xi = r.yield_stress / wall_stress;
        let n = r.flow_index;
        let sheared = delta * (1.0 - xi);
        let plug = n / (n + 1.0)
            * (r.density * g / r.consistency).powf(1.0 / n)
            * sheared.powf((n + 1.0) / n);
        let u = plug * (1.0 - (1.0 - xi) * n / (2.0 * n + 1.0));
        g_t * (u / g)
    }
    /// Velocity after `dt` on the face: no normal part, tangential part relaxed exactly
    /// (exponential) toward the drainage velocity of a film of thickness `delta`.
    pub fn velocity(&self, normal: Vec3, v: Vec3, dt: f64, delta: f64) -> Vec3 {
        let target = self.drainage_at(normal, delta);
        let tangential = v - normal * v.dot(normal);
        let rate = (tangential - target).length().max(target.length()) / delta;
        let viscosity = self.rheology.viscosity(rate);
        let tau = self.rheology.density * delta * delta / viscosity;
        target + (tangential - target) * (-dt / tau).exp()
    }
}
/// Keep a wetting particle on or above its face plane. Liquid stacked more than `detach`
/// above the face, or past the face edge, leaves the film and falls freely; reaching the
/// ground moves it to a ground film.
fn on_face(c: &Config, f: Film, p: Vec3, r: f64, detach: f64) -> (Vec3, Option<Film>) {
    let gap = p.dot(f.normal) - f.plane_m - r;
    let mut p = p + f.normal * (-gap).max(0.0);
    if gap > detach {
        return (p, None);
    }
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
pub(crate) use portal_core::scene::box_normal;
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
            let core = Rheology::from_config(c)
                .breakup_length(c.fluid.muzzle_speed_m_s, 2.0 * nozzle)
                .map_or(f64::INFINITY, |l| l / c.fluid.muzzle_speed_m_s);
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
                    // A ragged breakup front: ±25 % around the Reitz core length.
                    let id = self.fluid.stats.emitted;
                    let breakup_s = core * (0.75 + 0.5 * draw(id, 7));
                    self.fluid.add_jet(
                        position,
                        body.velocity,
                        (t + dt - birth).max(0.0),
                        breakup_s,
                    )?;
                    emission.next += 1;
                }
            }
            self.emissions.retain(|e| e.next < count);
        }
        self.absorb_into_opening(c, s);
        self.last_time = s.time_s;
        self.last_tick = s.tick;
        Ok(())
    }
    /// Project rule: the open mouth replaces the face it grows on (wall, ground or a box
    /// face), so the film there loses its support and is taken in by the opening (the mark
    /// anchors the field). The opening
    /// is the ellipse of semi-axes `(W/2·σ, H/2)·√aperture` around the opening center, with
    /// the slit width `σ` of the rift (family 40).
    fn absorb_into_opening(&mut self, c: &Config, s: &Snapshot) {
        // Every open portal (0.12.0: several may be open at once).
        for view in &s.portals {
            if view.aperture <= 0.0 {
                continue;
            }
            let impact = view.impact;
            let mouth = impact.mouth();
            let scale = view.aperture.sqrt();
            // A box face is told apart from the others of the same box by its plane.
            let reach = 3.0 * self.fluid.spacing_m;
            // While the rift is still a slit, only the visible slit takes the film in.
            let slit = crate::rift::slit_width(&c.render.rift, view.aperture);
            let (a, b) = (
                c.portal.width_m * 0.5 * scale * slit,
                c.portal.height_m * 0.5 * scale,
            );
            let before = self.fluid.particles.len();
            if let Some(drape) = impact.drape {
                // Molded mark (family 57): the film goes wherever the mark wets the terrain.
                self.fluid.particles.retain(|p| {
                    !p.film
                        .is_some_and(|f| drape.covers(c, p.position, f.normal, view.aperture))
                });
                self.fluid.stats.absorbed += (before - self.fluid.particles.len()) as u64;
                continue;
            }
            self.fluid.particles.retain(|p| {
                let q = p.position - impact.opening_center_m;
                if !p.film.is_some_and(|f| f.surface == impact.surface)
                    || q.dot(mouth.normal).abs() > reach
                {
                    return true;
                }
                (q.dot(mouth.right) / a).powi(2) + (q.dot(mouth.up) / b).powi(2) > 1.0
            });
            self.fluid.stats.absorbed += (before - self.fluid.particles.len()) as u64;
        }
        self.fluid.stats.active_particles = self.fluid.particles.len();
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
