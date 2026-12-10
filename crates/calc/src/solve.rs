use std::collections::HashMap;

use anyhow::{Result, bail};
use num_traits::Zero;

use crate::expr;

fn equation_value(equation: &str, vars: &HashMap<String, f64>) -> Result<f64> {
    let (lhs, rhs) = equation
        .split_once('=')
        .ok_or_else(|| anyhow::anyhow!("equation needs '=': {equation}"))?;
    Ok(expr::eval(lhs, vars)? - expr::eval(rhs, vars)?)
}

/// Numeric roots of `lhs = rhs` in [lo, hi] by sign changes + bisection.
pub fn solve_numeric(equation: &str, var: &str, lo: f64, hi: f64, samples: usize) -> Result<Vec<f64>> {
    if !(lo < hi) {
        bail!("range must satisfy lo < hi");
    }
    if samples < 2 {
        bail!("samples must be >= 2");
    }
    let f = |x: f64| {
        let mut vars = HashMap::new();
        vars.insert(var.to_string(), x);
        equation_value(equation, &vars).ok()
    };
    let step = (hi - lo) / (samples - 1) as f64;
    let mut roots: Vec<f64> = Vec::new();
    let mut prev_x = lo;
    let mut prev = f(lo);
    if let Some(v) = prev {
        if v.abs() < 1e-10 {
            roots.push(lo);
        }
    }
    for i in 1..samples {
        let x = lo + step * i as f64;
        let cur = f(x);
        if let (Some(a), Some(b)) = (prev, cur) {
            if b.abs() < 1e-10 {
                push_root(&mut roots, x);
            } else if a * b < 0.0 {
                let root = bisect(&f, prev_x, x);
                push_root(&mut roots, root);
            }
        }
        prev = cur;
        prev_x = x;
    }
    roots.sort_by(|a, b| a.partial_cmp(b).unwrap());
    roots.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
    Ok(roots)
}

fn push_root(roots: &mut Vec<f64>, x: f64) {
    if roots.iter().all(|r| (r - x).abs() > 1e-7) {
        roots.push(x);
    }
}

fn bisect(f: &impl Fn(f64) -> Option<f64>, mut lo: f64, mut hi: f64) -> f64 {
    let mut flo = f(lo).unwrap_or(0.0);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        let fm = match f(mid) {
            Some(v) => v,
            None => return mid,
        };
        if fm.abs() < 1e-12 || (hi - lo) < 1e-12 {
            return mid;
        }
        if flo * fm <= 0.0 {
            hi = mid;
        } else {
            lo = mid;
            flo = fm;
        }
    }
    0.5 * (lo + hi)
}

/// Solve an affine system. Coefficients are measured numerically, so the equations must be linear.
pub fn solve_linear(equations: &[String], vars: &[String]) -> Result<Vec<f64>> {
    let n = vars.len();
    if n == 0 {
        bail!("no variables");
    }
    if equations.len() != n {
        bail!("need exactly {n} equations for {n} variables");
    }
    let zero: HashMap<String, f64> = vars.iter().map(|v| (v.clone(), 0.0)).collect();
    let mut a = vec![vec![0.0f64; n]; n];
    let mut b = vec![0.0f64; n];

    for (i, eq) in equations.iter().enumerate() {
        let c = equation_value(eq, &zero)?;
        b[i] = -c;
        for (j, var) in vars.iter().enumerate() {
            let mut unit = zero.clone();
            unit.insert(var.clone(), 1.0);
            let c1 = equation_value(eq, &unit)? - c;
            let mut two = zero.clone();
            two.insert(var.clone(), 2.0);
            let c2 = equation_value(eq, &two)? - c;
            if (c2 - 2.0 * c1).abs() > 1e-7 {
                bail!("equation {eq} is not linear in {var}");
            }
            a[i][j] = c1;
        }
    }

    for col in 0..n {
        let mut pivot = col;
        for row in col + 1..n {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        if a[pivot][col].abs() < 1e-12 {
            bail!("singular system");
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        let d = a[col][col];
        for j in col..n {
            a[col][j] /= d;
        }
        b[col] /= d;
        for row in 0..n {
            if row == col {
                continue;
            }
            let factor = a[row][col];
            if factor.is_zero() {
                continue;
            }
            for j in col..n {
                a[row][j] -= factor * a[col][j];
            }
            b[row] -= factor * b[col];
        }
    }
    Ok(b)
}

/// All identifiers used by the equations, excluding functions/constants.
pub fn variables_of(equations: &[String]) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for eq in equations {
        let (lhs, rhs) = eq
            .split_once('=')
            .ok_or_else(|| anyhow::anyhow!("equation needs '=': {eq}"))?;
        for part in [lhs, rhs] {
            for var in expr::variables(part)? {
                if !out.contains(&var) {
                    out.push(var);
                }
            }
        }
    }
    out.sort();
    Ok(out)
}
