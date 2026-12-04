use super::{Config, Dataset, Loss, Optimization, Options, Parameters, Result, Split, data};
use crate::Error;

struct Problem<'a> {
    base: &'a Config,
    data: &'a Dataset,
    options: &'a Options,
    active: Vec<usize>,
    evaluations: u32,
}
impl Problem<'_> {
    fn config(&self, q: &[f64]) -> Config {
        let mut c = self.base.clone();
        for (&index, &value) in self.active.iter().zip(q) {
            let bounds = self.bounds(index);
            let physical = bounds[0] + value * (bounds[1] - bounds[0]);
            match index {
                0 => c.fluid.muzzle_speed_m_s = physical,
                _ => c.fluid.drag_coefficient = physical,
            }
        }
        c
    }
    fn bounds(&self, index: usize) -> [f64; 2] {
        if index == 0 {
            self.options.speed_bounds_m_s
        } else {
            self.options.drag_bounds
        }
    }
    fn evaluate(&mut self, q: &[f64]) -> Result<Vec<f64>> {
        if self.evaluations >= 2000 {
            return Err(Error("calibration evaluation budget exceeded".into()));
        }
        self.evaluations += 1;
        data::residuals(&self.config(q), self.data, Split::Fit)
    }
    fn objective(&self, r: &[f64]) -> f64 {
        r.iter()
            .map(|v| {
                if self.options.loss == Loss::Huber && v.abs() > self.options.huber_delta {
                    self.options.huber_delta * (v.abs() - 0.5 * self.options.huber_delta)
                } else {
                    0.5 * v * v
                }
            })
            .sum()
    }
    fn jacobian(&mut self, q: &[f64]) -> Result<Vec<Vec<f64>>> {
        let mut columns = Vec::new();
        for j in 0..q.len() {
            let mut lo = q.to_vec();
            let mut hi = q.to_vec();
            lo[j] = (q[j] - 1e-5).max(0.0);
            hi[j] = (q[j] + 1e-5).min(1.0);
            let a = self.evaluate(&lo)?;
            let b = self.evaluate(&hi)?;
            columns.push(
                a.iter()
                    .zip(b)
                    .map(|(a, b)| (b - a) / (hi[j] - lo[j]))
                    .collect(),
            );
        }
        Ok(columns)
    }
}

pub(super) fn fit(
    base: &Config,
    data: &Dataset,
    options: &Options,
) -> Result<(Config, Optimization)> {
    let active = match options.parameters {
        Parameters::Both => vec![0, 1],
        Parameters::Speed => vec![0],
        Parameters::Drag => vec![1],
    };
    let mut p = Problem {
        base,
        data,
        options,
        active,
        evaluations: 0,
    };
    let mut q: Vec<f64> = p
        .active
        .iter()
        .map(|&j| {
            let physical = if j == 0 {
                base.fluid.muzzle_speed_m_s
            } else {
                base.fluid.drag_coefficient
            };
            let [lo, hi] = p.bounds(j);
            ((physical - lo) / (hi - lo)).clamp(0.0, 1.0)
        })
        .collect();
    let mut best: Option<(f64, Vec<f64>)> = p.evaluate(&q).ok().map(|r| (p.objective(&r), r));
    // Deterministic coarse search uses fit shots only. Numerically unresolved candidates are skipped.
    for a in 0..=6 {
        for b in 0..=if q.len() == 2 { 6 } else { 0 } {
            let trial = if q.len() == 2 {
                vec![a as f64 / 6.0, b as f64 / 6.0]
            } else {
                vec![a as f64 / 6.0]
            };
            if let Ok(r) = p.evaluate(&trial) {
                let cost = p.objective(&r);
                if best.as_ref().is_none_or(|(current, _)| cost < *current) {
                    best = Some((cost, r));
                    q = trial;
                }
            }
        }
    }
    let (mut cost, mut residuals) = best.ok_or_else(|| {
        Error("no numerically resolved candidate inside calibration bounds".into())
    })?;
    let mut lambda = 1e-3;
    let mut converged = false;
    let mut termination = "iteration_limit";
    let mut iterations = 0;
    for iteration in 0..options.max_iterations {
        iterations = iteration + 1;
        let columns = p.jacobian(&q)?;
        let n = q.len();
        let mut h = [[0.0; 2]; 2];
        let mut g = [0.0; 2];
        for (row, &r) in residuals.iter().enumerate() {
            let weight = if options.loss == Loss::Huber && r.abs() > options.huber_delta {
                options.huber_delta / r.abs()
            } else {
                1.0
            };
            for j in 0..n {
                g[j] += weight * columns[j][row] * r;
                for k in 0..n {
                    h[j][k] += weight * columns[j][row] * columns[k][row];
                }
            }
        }
        if g[..n].iter().all(|v| v.abs() < 1e-6) {
            converged = true;
            termination = "small_gradient";
            break;
        }
        // A large damping factor alone must not make a stalled point look stationary.
        let projected_gradient = (0..n)
            .map(|j| (q[j] - (q[j] - g[j] / h[j][j].max(1e-12)).clamp(0.0, 1.0)).abs())
            .fold(0.0, f64::max);
        let mut accepted = false;
        for _ in 0..12 {
            let a = h[0][0] + lambda * h[0][0].max(1e-12);
            let step = if n == 1 {
                vec![-g[0] / a]
            } else {
                let d = h[1][1] + lambda * h[1][1].max(1e-12);
                let b = h[0][1];
                let det = a * d - b * b;
                if !det.is_finite() || det <= 0.0 {
                    lambda *= 10.0;
                    continue;
                }
                vec![(-d * g[0] + b * g[1]) / det, (b * g[0] - a * g[1]) / det]
            };
            let trial: Vec<f64> = q
                .iter()
                .zip(&step)
                .map(|(q, d)| (q + d).clamp(0.0, 1.0))
                .collect();
            let movement = trial
                .iter()
                .zip(&q)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max);
            if movement < 1e-10 {
                if projected_gradient < 1e-8 {
                    converged = true;
                    termination = "small_projected_step";
                } else {
                    termination = "damping_stalled";
                }
                break;
            }
            if let Ok(r) = p.evaluate(&trial) {
                let next = p.objective(&r);
                if next < cost {
                    let improvement = cost - next;
                    cost = next;
                    residuals = r;
                    q = trial;
                    lambda = (lambda / 3.0).max(1e-12);
                    accepted = true;
                    if improvement < 1e-10 * (1.0 + cost) && movement < 1e-5 && lambda <= 1.0 {
                        converged = true;
                        termination = "small_objective_change";
                    }
                    break;
                }
            }
            lambda *= 10.0;
        }
        if converged {
            break;
        }
        if !accepted {
            if termination != "damping_stalled" {
                termination = "no_descent";
            }
            break;
        }
    }
    // Rank/conditioning use the unweighted, standardized local Jacobian, not an asserted confidence interval.
    let columns = p.jacobian(&q)?;
    let a = columns[0].iter().map(|v| v * v).sum::<f64>();
    let (condition, correlation) = if columns.len() == 1 {
        ((a > 1e-16).then_some(1.0), None)
    } else {
        let d = columns[1].iter().map(|v| v * v).sum::<f64>();
        let b = columns[0]
            .iter()
            .zip(&columns[1])
            .map(|(a, b)| a * b)
            .sum::<f64>();
        let max = 0.5 * (a + d + (a - d).hypot(2.0 * b));
        let min = (a * d - b * b).max(0.0) / max;
        let condition = (max.is_finite() && min > 1e-16)
            .then(|| (max / min).sqrt())
            .filter(|v| v.is_finite());
        let correlation = (a > 0.0 && d > 0.0).then(|| b / (a * d).sqrt());
        (condition, correlation)
    };
    let identifiable = condition.is_some_and(|v| v <= 1e6);
    let parameter_at_bound = q.iter().any(|v| *v <= 1e-4 || *v >= 1.0 - 1e-4);
    let candidate = p.config(&q);
    candidate.validate()?;
    Ok((
        candidate,
        Optimization {
            converged,
            termination: termination.into(),
            iterations,
            evaluations: p.evaluations,
            objective: cost,
            identifiable,
            jacobian_condition: condition,
            column_correlation: correlation,
            parameter_at_bound,
        },
    ))
}
