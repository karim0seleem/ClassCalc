//! Statistics, distributions, equation and inequality solvers.
use crate::engine::{cx, Val};
use crate::num::*;

/* ---------- distributions ---------- */
fn erf(x: f64) -> f64 {
    let a = x.abs();
    let pi = std::f64::consts::PI;
    if a < 2.5 {
        let (mut t, mut s) = (a, a);
        for n in 1..80 {
            t *= -a * a / n as f64;
            s += t / (2 * n + 1) as f64;
        }
        return x.signum() * 2.0 / pi.sqrt() * s;
    }
    let f = (1..=80).rev().fold(a, |f, n| a + n as f64 / 2.0 / f);
    x.signum() * (1.0 - (-a * a).exp() / pi.sqrt() / f)
}
pub fn normal_cdf(t: f64) -> f64 {
    (1.0 + erf(t / std::f64::consts::SQRT_2)) / 2.0
}
/* ---------- statistics ---------- */
pub const REGRESSIONS: [&str; 7] = ["y=a+bx", "y=a+bx+cx²", "y=a+b·ln(x)", "y=a·ℯ^(bx)", "y=a·b^x", "y=a·x^b", "y=a+b/x"];
#[derive(Debug, Clone)]
pub struct Stats {
    /// 0 = one variable, 1..=7 = REGRESSIONS
    pub kind: usize,
    pub values: Vec<(String, f64)>,
    pub reg: Vec<(String, f64)>,
}
fn lin_solve(mut m: Vec<Vec<f64>>) -> Res<Vec<f64>> {
    let n = m.len();
    for c in 0..n {
        let p = (c..n).max_by(|a, b| m[*a][c].abs().total_cmp(&m[*b][c].abs())).unwrap();
        if m[p][c].abs() < 1e-12 {
            return Err(Err::Math);
        }
        m.swap(c, p);
        for r in 0..n {
            if r != c {
                let f = m[r][c] / m[c][c];
                for k in c..=n {
                    m[r][k] -= f * m[c][k];
                }
            }
        }
    }
    Ok((0..n).map(|i| tidy(m[i][n] / m[i][i])).collect())
}
impl Stats {
    /// rows are (x, y, frequency); y is ignored for one-variable data
    pub fn new(kind: usize, rows: &[(f64, f64, f64)]) -> Res<Stats> {
        let sum = |g: &dyn Fn(f64, f64) -> f64| -> f64 { rows.iter().map(|r| r.2 * g(r.0, r.1)).sum() };
        let n = sum(&|_, _| 1.0);
        if rows.is_empty() || n <= 0.0 || rows.iter().any(|r| r.2 < 0.0) {
            return Err(Err::Math);
        }
        let mut v: Vec<(String, f64)> = vec![];
        let mut put = |k: &str, x: f64| v.push((k.to_string(), x));
        for name in if kind == 0 { &["x"][..] } else { &["x", "y"][..] } {
            let g = |x: f64, y: f64| if *name == "x" { x } else { y };
            let s = sum(&g);
            let mean = s / n;
            let ss = sum(&|x, y| (g(x, y) - mean).powi(2));
            put(&format!("{name}̄"), mean);
            put(&format!("Σ{name}"), s);
            put(&format!("Σ{name}²"), sum(&|x, y| g(x, y).powi(2)));
            put(&format!("σ²{name}"), ss / n);
            put(&format!("σ{name}"), (ss / n).sqrt());
            if n > 1.0 {
                put(&format!("s²{name}"), ss / (n - 1.0));
                put(&format!("s{name}"), (ss / (n - 1.0)).sqrt());
            }
            if *name == "x" {
                put("n", n);
            }
            let used = || rows.iter().filter(|r| r.2 > 0.0).map(|r| g(r.0, r.1));
            put(&format!("min({name})"), used().fold(f64::INFINITY, f64::min));
            if kind == 0 {
                let mut sorted: Vec<_> = rows.iter().filter(|r| r.2 > 0.0).collect();
                sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
                let at = |pos: f64| {
                    let mut c = 0.0;
                    sorted.iter().find(|r| { c += r.2; c > pos }).map_or(sorted[sorted.len() - 1].0, |r| r.0)
                };
                let med = |from: f64, count: f64| (at(from + ((count - 1.0) / 2.0).floor()) + at(from + ((count - 1.0) / 2.0).ceil())) / 2.0;
                let half = (n / 2.0).floor();
                put("Q1", if half > 0.0 { med(0.0, half) } else { med(0.0, n) });
                put("Med", med(0.0, n));
                put("Q3", if half > 0.0 { med(n - half, half) } else { med(0.0, n) });
            }
            put(&format!("max({name})"), used().fold(f64::NEG_INFINITY, f64::max));
        }
        if kind == 0 {
            return Ok(Stats { kind, values: v, reg: vec![] });
        }
        let mut put = |k: &str, x: f64| v.push((k.to_string(), x));
        put("Σxy", sum(&|x, y| x * y));
        put("Σx³", sum(&|x, _| x.powi(3)));
        put("Σx²y", sum(&|x, y| x * x * y));
        put("Σx⁴", sum(&|x, _| x.powi(4)));
        // the least and greatest values come last
        v.sort_by_key(|x| x.0.starts_with('m'));
        let reg = if kind == 2 {
            let s = |k: i32, y: bool| sum(&|a, b| a.powi(k) * if y { b } else { 1.0 });
            let c = lin_solve((0..3).map(|i| vec![s(i, false), s(i + 1, false), s(i + 2, false), s(i, true)]).collect())?;
            vec![("a", c[0]), ("b", c[1]), ("c", c[2])]
        } else {
            let tx = |x: f64| match kind { 3 | 6 => x.ln(), 7 => 1.0 / x, _ => x };
            let ty = |y: f64| if (4..=6).contains(&kind) { y.ln() } else { y };
            if rows.iter().any(|r| !tx(r.0).is_finite() || !ty(r.1).is_finite()) {
                return Err(Err::Math);
            }
            let (mx, my) = (sum(&|x, _| tx(x)) / n, sum(&|_, y| ty(y)) / n);
            let (sxx, syy) = (sum(&|x, _| (tx(x) - mx).powi(2)), sum(&|_, y| (ty(y) - my).powi(2)));
            let sxy = sum(&|x, y| (tx(x) - mx) * (ty(y) - my));
            if sxx == 0.0 {
                return Err(Err::Math);
            }
            let (mut b, mut a) = (sxy / sxx, my - sxy / sxx * mx);
            if (4..=6).contains(&kind) {
                a = a.exp();
            }
            if kind == 5 {
                b = b.exp();
            }
            let mut out = vec![("a", tidy(a)), ("b", tidy(b))];
            if syy > 0.0 {
                out.push(("r", tidy(sxy / (sxx * syy).sqrt())));
            }
            out
        };
        Ok(Stats { kind, values: v, reg: reg.into_iter().map(|(k, v)| (k.to_string(), v)).collect() })
    }
    pub fn value(&self, k: &str) -> Res<f64> {
        self.values.iter().chain(&self.reg).find(|x| x.0 == k).map(|x| x.1).ok_or(Err::Math)
    }
    /// "x", "x2", "y" regression estimates; "t" standardised variate
    pub fn estimate(&self, k: &str, v: f64) -> Res<f64> {
        let r = if k == "t" {
            (v - self.value("x̄")?) / self.value("σx")?
        } else {
            let (a, b) = (self.value("a")?, self.value("b")?);
            let c = self.value("c").unwrap_or(0.0);
            match (k, self.kind) {
                ("y", 1) => a + b * v,
                ("y", 2) => a + b * v + c * v * v,
                ("y", 3) => a + b * v.ln(),
                ("y", 4) => a * (b * v).exp(),
                ("y", 5) => a * b.powf(v),
                ("y", 6) => a * v.powf(b),
                ("y", 7) => a + b / v,
                (_, 1) => (v - a) / b,
                (_, 2) => {
                    let d = (b * b - 4.0 * c * (a - v)).sqrt();
                    (-b + if k == "x2" { -d } else { d }) / (2.0 * c)
                }
                (_, 3) => ((v - a) / b).exp(),
                (_, 4) => (v / a).ln() / b,
                (_, 5) => (v / a).ln() / b.ln(),
                (_, 6) => (v / a).powf(1.0 / b),
                _ => b / (v - a),
            }
        };
        if r.is_finite() { Ok(tidy(r)) } else { Err(Err::Math) }
    }
}

/* ---------- equations ---------- */
pub enum Linear {
    Unique(Vec<Num>),
    NoSolution,
    Infinite,
}
/// Gaussian elimination on exact numbers; each row is the coefficients then the constant
pub fn simultaneous(rows: &[Vec<Num>]) -> Res<Linear> {
    let n = rows.len();
    let mut m = rows.to_vec();
    let mut rank = 0;
    for c in 0..n {
        let Some(p) = (rank..n).find(|r| m[*r][c].v.abs() > 1e-12) else { continue };
        m.swap(rank, p);
        for r in 0..n {
            if r != rank {
                let f = m[r][c].div(&m[rank][c])?;
                for k in 0..=n {
                    m[r][k] = m[r][k].sub(&f.mul(&m[rank][k])?)?;
                }
            }
        }
        rank += 1;
    }
    if rank < n {
        return Ok(if m[rank..].iter().any(|r| r[n].v.abs() > 1e-9) { Linear::NoSolution } else { Linear::Infinite });
    }
    Ok(Linear::Unique((0..n).map(|i| m[i][n].div(&m[i][i])).collect::<Res<_>>()?))
}
type Z = (f64, f64);
fn zmul(x: Z, y: Z) -> Z {
    (x.0 * y.0 - x.1 * y.1, x.0 * y.1 + x.1 * y.0)
}
fn zdiv(x: Z, y: Z) -> Z {
    let d = (y.0 * y.0 + y.1 * y.1).max(1e-300);
    ((x.0 * y.0 + x.1 * y.1) / d, (x.1 * y.0 - x.0 * y.1) / d)
}
/// All complex roots (Durand-Kerner), highest-degree coefficient first
fn poly_roots(coef: &[f64]) -> Res<Vec<Z>> {
    if coef[0] == 0.0 {
        return Err(Err::Math);
    }
    let a: Vec<f64> = coef.iter().map(|c| c / coef[0]).collect();
    let p = |z: Z| a.iter().fold((0.0, 0.0), |s, c| { let t = zmul(s, z); (t.0 + c, t.1) });
    let radius = 1.0 + a[1..].iter().fold(0.0f64, |m, c| m.max(c.abs()));
    let mut seed = (1.0, 0.0);
    let mut z: Vec<Z> = (1..a.len()).map(|_| { seed = zmul(seed, (0.4, 0.9)); (seed.0 * radius / 2.0, seed.1 * radius / 2.0) }).collect();
    for _ in 0..800 {
        for i in 0..z.len() {
            let den = (0..z.len()).filter(|j| *j != i).fold((1.0, 0.0), |d, j| zmul(d, (z[i].0 - z[j].0, z[i].1 - z[j].1)));
            let d = zdiv(p(z[i]), den);
            z[i] = (z[i].0 - d.0, z[i].1 - d.1);
        }
    }
    let mut z: Vec<Z> = z.into_iter().map(|(x, y)| {
        // repeated or short-decimal roots: snap when the rounded value satisfies the polynomial
        for digits in 0..5 {
            let k = 10f64.powi(digits);
            let r = ((x * k).round() / k, (y * k).round() / k);
            let e = p(r);
            if (r.0 - x).abs() < 1e-4 && (r.1 - y).abs() < 1e-4 && e.0.hypot(e.1) < 1e-10 * radius {
                return (r.0 + 0.0, r.1 + 0.0);
            }
        }
        (tidy(x), if y.abs() < 1e-7 * radius { 0.0 } else { tidy(y) })
    }).collect();
    z.sort_by(|u, v| (u.1 != 0.0).cmp(&(v.1 != 0.0)).then(v.0.total_cmp(&u.0)).then(v.1.total_cmp(&u.1)));
    Ok(z)
}
pub struct Poly {
    pub degree: usize,
    pub roots: Vec<Val>,
    /// quadratics only: (x, y, is_minimum)
    pub vertex: Option<(Num, Num, bool)>,
}
pub fn polynomial(c: &[Num]) -> Res<Poly> {
    if c[0].is_zero() {
        return Err(Err::Math);
    }
    if let [a, b, c] = c {
        let four_a = Num::int(4).mul(a)?;
        let d = b.mul(b)?.sub(&four_a.mul(c)?)?;
        let den = Num::int(2).mul(a)?;
        let centre = b.neg().div(&den)?;
        let off = d.abs().sqrt()?.div(&den.abs())?;
        let roots = if d.v < 0.0 {
            vec![cx(centre.clone(), off.clone()), cx(centre.clone(), off.neg())]
        } else if d.is_zero() {
            vec![Val::R(centre.clone())]
        } else {
            vec![Val::R(centre.add(&off)?), Val::R(centre.sub(&off)?)]
        };
        let y = c.sub(&b.mul(b)?.div(&four_a)?)?;
        return Ok(Poly { degree: 2, roots, vertex: Some((centre, y, a.v > 0.0)) });
    }
    Ok(Poly { degree: c.len() - 1, roots: exact_roots(c)?, vertex: None })
}
/// Roots of degree 3 and 4. Rational ones are divided out, so that the rest can have square roots.
fn exact_roots(c: &[Num]) -> Res<Vec<Val>> {
    let same = |a: &Val, b: &Val| {
        let p = |v: &Val| match v { Val::C(re, im) => (re.v, im.v), Val::R(n) => (n.v, 0.0), _ => (0.0, 0.0) };
        let ((a, b), (c, d)) = (p(a), p(b));
        (a - c).hypot(b - d) < 1e-9 * (1.0 + a.hypot(b))
    };
    let mut roots: Vec<Val> = vec![];
    for (x, y) in poly_roots(&c.iter().map(|n| n.v).collect::<Vec<_>>())? {
        let r = cx(Num::from_f(x)?, Num::from_f(y)?);
        if !roots.iter().any(|o| same(o, &r)) {
            roots.push(r);
        }
    }
    if c.len() == 4 {
        // the calculator starts with the outermost root that stands apart, then the other two from the greater
        let x: Vec<f64> = roots.iter().filter_map(|r| if let Val::R(n) = r { Some(n.v) } else { None }).collect();
        if let [high, middle, low] = x[..] {
            let skew = high + low - 2.0 * middle;
            let centred = skew.abs() < 1e-9 * (high - low);
            if c[3].v == 0.0 {
                let zero = x.iter().position(|v| *v == 0.0).unwrap_or(2);
                roots[zero..].rotate_left(1);
            } else if if centred { c[1].v != 0.0 } else { skew < 0.0 } {
                roots.rotate_right(1);
            }
        }
    }
    let mut rest = c.to_vec();
    let rational: Vec<Num> = roots.iter().filter_map(|r| if let Val::R(n) = r { Some(n.clone()) } else { None }).filter(Num::is_rational).collect();
    for r in rational {
        while rest.len() > 3 {
            let mut q = vec![rest[0].clone()];
            for k in &rest[1..] {
                let next = q[q.len() - 1].mul(&r)?.add(k)?;
                q.push(next);
            }
            if !q.pop().is_some_and(|e| e.is_zero()) {
                break;
            }
            rest = q;
        }
    }
    if rest.len() == 3 {
        for exact in polynomial(&rest)?.roots {
            if let Some(o) = roots.iter_mut().find(|o| same(o, &exact)) {
                *o = exact;
            }
        }
    }
    Ok(roots)
}
type Range = (Option<Num>, Option<Num>);
/// Solution of polynomial `op` 0 as closed or open intervals; a single point has equal ends
pub fn inequality(coef: &[Num], op: &str) -> Res<Vec<Range>> {
    let exact = polynomial(coef)?.roots;
    let end = |x: f64| -> Res<Option<Num>> {
        if x.is_infinite() {
            return Ok(None);
        }
        let near = exact.iter().find_map(|r| if let Val::R(n) = r { Some(n).filter(|n| (n.v - x).abs() < 1e-9 * (1.0 + x.abs())) } else { None });
        near.cloned().map_or_else(|| Num::from_f(x), Ok).map(Some)
    };
    let coef: Vec<f64> = coef.iter().map(|n| n.v).collect();
    ranges(&coef, op)?.into_iter().map(|(a, b)| Ok((end(a)?, end(b)?))).collect()
}
fn ranges(coef: &[f64], op: &str) -> Res<Vec<(f64, f64)>> {
    let mut roots: Vec<f64> = poly_roots(coef)?.into_iter().filter(|r| r.1 == 0.0).map(|r| r.0).collect();
    roots.sort_by(f64::total_cmp);
    roots.dedup();
    let f = |x: f64| coef.iter().fold(0.0, |s, k| s * x + k);
    let want = |y: f64| if op == ">" || op == "≥" { y > 0.0 } else { y < 0.0 };
    let strict = op == ">" || op == "<";
    let mut pts = vec![f64::NEG_INFINITY];
    pts.extend(&roots);
    pts.push(f64::INFINITY);
    let mut out: Vec<(f64, f64)> = vec![];
    for w in pts.windows(2) {
        let (lo, hi) = (w[0], w[1]);
        if !strict && lo.is_finite() && out.last().map_or(true, |l| l.1 != lo) {
            out.push((lo, lo)); // the root itself; extended below if the next interval also holds
        }
        let mid = match (lo.is_finite(), hi.is_finite()) {
            (true, true) => (lo + hi) / 2.0,
            (true, false) => lo + 1.0,
            (false, true) => hi - 1.0,
            _ => 0.0,
        };
        if want(f(mid)) {
            match out.last_mut() {
                Some(l) if !strict && l.1 == lo => l.1 = hi,
                _ => out.push((lo, hi)),
            }
        }
    }
    Ok(out)
}
