//! Local first-order uncertainty propagation (MathML 23). Input covariances are assumptions,
//! not measured confidence intervals. Discontinuous/missing impacts are reported as errors.
use crate::{Error, Result};
pub fn central_jacobian<const N: usize, const M: usize>(
    x: [f64; N],
    epsilon: [f64; N],
    f: impl Fn([f64; N]) -> Result<[f64; M]>,
) -> Result<[[f64; N]; M]> {
    if N == 0
        || M == 0
        || x.iter().any(|v| !v.is_finite())
        || epsilon.iter().any(|v| !v.is_finite() || *v <= 0.0)
    {
        return Err(Error("invalid finite-difference inputs".into()));
    }
    let mut j = [[0.0; N]; M];
    for column in 0..N {
        let mut plus = x;
        let mut minus = x;
        plus[column] += epsilon[column];
        minus[column] -= epsilon[column];
        let a = f(plus)?;
        let b = f(minus)?;
        for row in 0..M {
            let value = (a[row] - b[row]) / (2.0 * epsilon[column]);
            if !value.is_finite() {
                return Err(Error("nonfinite finite-difference derivative".into()));
            }
            j[row][column] = value;
        }
    }
    Ok(j)
}
/// Caller supplies a positive-semidefinite covariance; basic symmetry/finiteness are checked here.
pub fn propagate<const N: usize, const M: usize>(
    j: [[f64; N]; M],
    cov: [[f64; N]; N],
) -> Result<[[f64; M]; M]> {
    if j.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Error("nonfinite Jacobian".into()));
    }
    for (i, row) in cov.iter().enumerate() {
        for (k, value) in row.iter().enumerate() {
            if !value.is_finite() || (value - cov[k][i]).abs() > 1e-12 {
                return Err(Error("covariance must be finite and symmetric".into()));
            }
        }
        if cov[i][i] < 0.0 {
            return Err(Error("negative covariance diagonal".into()));
        }
    }
    let mut result = [[0.0; M]; M];
    for a in 0..M {
        for b in 0..M {
            for (i, row) in cov.iter().enumerate() {
                for (k, &value) in row.iter().enumerate() {
                    result[a][b] += j[a][i] * value * j[b][k];
                }
            }
            if !result[a][b].is_finite() {
                return Err(Error("covariance overflow".into()));
            }
        }
    }
    Ok(result)
}
