//! Real numbers: a float plus, when possible, an exact form (fractions, surds, pi).
use std::f64::consts::PI;

#[derive(Debug, Clone, PartialEq)]
pub enum Err {
    Math,
    Syntax,
    Argument,
    Dimension,
    Variable,
    Timeout,
    Circular,
    Range,
    Memory,
    CantSolve,
    Stack,
}
pub type Res<T> = Result<T, Err>;

/// n/d * sqrt(r) * pi^p, with r squarefree
#[derive(Debug, Clone, PartialEq)]
pub struct Term {
    pub n: i128,
    pub d: i128,
    pub r: u64,
    pub p: i32,
}
#[derive(Debug, Clone)]
pub struct Num {
    pub v: f64,
    pub e: Option<Vec<Term>>,
    /// Made with ÷ or a decimal point: tables and the memory list show it as a decimal
    pub soft: bool,
}
impl PartialEq for Num {
    fn eq(&self, o: &Num) -> bool {
        self.v == o.v && self.e == o.e
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Angle {
    Deg,
    Rad,
    Gra,
}

const LIMIT: i128 = 1_000_000_000_000_000;

pub fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
pub fn term(n: i128, d: i128, r: u64, p: i32) -> Term {
    let g = gcd(n, d).max(1) * if d < 0 { -1 } else { 1 };
    Term { n: n / g, d: d / g, r, p }
}
fn square_free(n: u64) -> (u64, u64) {
    let (mut k, mut r, mut f) = (1, n, 2u64);
    while f * f <= r {
        while r % (f * f) == 0 {
            r /= f * f;
            k *= f;
        }
        f += 1;
    }
    (k, r)
}
fn exact(terms: Vec<Term>) -> Option<Num> {
    let mut out: Vec<Term> = vec![];
    for t in terms {
        if let Some(o) = out.iter_mut().find(|o| o.r == t.r && o.p == t.p) {
            *o = term(o.n * t.d + t.n * o.d, o.d * t.d, t.r, t.p);
        } else {
            out.push(t);
        }
    }
    out.retain(|t| t.n != 0);
    if out.len() > 3 || out.iter().any(|t| t.n.abs() > LIMIT || t.d > LIMIT) {
        return None;
    }
    out.sort_by(|a, b| a.p.cmp(&b.p).then(b.r.cmp(&a.r)));
    let v = out.iter().map(|t| t.n as f64 / t.d as f64 * (t.r as f64).sqrt() * PI.powi(t.p)).sum::<f64>() + 0.0; // an empty sum is -0
    Some(Num { v, e: Some(out), soft: false })
}
/// Remove float noise such as 1.9999999999999996
pub fn tidy(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return v;
    }
    let r: f64 = format!("{v:.13e}").parse().unwrap_or(v);
    if (r - v).abs() <= v.abs() * 2e-15 { r } else { v }
}

impl Num {
    /// Inexact value; out of range is a Math error
    pub fn new(v: f64) -> Res<Num> {
        if !v.is_finite() || v.abs() >= 1e100 {
            return Err(Err::Math);
        }
        if v.abs() < 1e-99 { Ok(Num::int(0)) } else { Ok(Num { v, e: None, soft: false }) }
    }
    pub fn int(n: i64) -> Num {
        Num::ratio(n, 1)
    }
    pub fn ratio(n: i64, d: i64) -> Num {
        exact(vec![term(n as i128, d as i128, 1, 0)]).unwrap_or(Num { v: n as f64 / d as f64, e: None, soft: false })
    }
    pub fn pi() -> Num {
        exact(vec![term(1, 1, 1, 1)]).unwrap()
    }
    /// Exact when the float is an integer
    pub fn from_f(v: f64) -> Res<Num> {
        if v.fract() == 0.0 && v.abs() < 1e15 { Ok(Num::int(v as i64)) } else { Num::new(v) }
    }
    /// Exact when the float is a simple fraction
    pub fn near(v: f64) -> Res<Num> {
        let hit = (2..1000).find(|d| { let n = v * *d as f64; (n - n.round()).abs() < 1e-10 * n.abs().max(1.0) && n.abs() < 1e6 && n.round() != 0.0 });
        match hit {
            Some(d) if v.fract() != 0.0 => Ok(Num::ratio((v * d as f64).round() as i64, d)),
            _ => Num::from_f(v),
        }
    }
    pub fn literal(s: &str) -> Res<Num> {
        let mut parts = s.split('.');
        let (i, f) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        if parts.next().is_some() || i.len() + f.len() == 0 {
            return Err(Err::Syntax);
        }
        let approx = || Num::new(format!("0{i}.{f}0").parse().map_err(|_| Err::Syntax)?);
        if i.len() + f.len() > 15 {
            return approx();
        }
        let n: i128 = format!("0{i}{f}").parse().map_err(|_| Err::Syntax)?;
        exact(vec![term(n, 10i128.pow(f.len() as u32), 1, 0)]).map_or_else(approx, Ok).map(|n| n.soften(!f.is_empty()))
    }
    pub fn is_zero(&self) -> bool {
        self.v == 0.0
    }
    pub fn is_rational(&self) -> bool {
        matches!(&self.e, Some(e) if e.is_empty() || (e.len() == 1 && e[0].r == 1 && e[0].p == 0))
    }
    pub fn neg(&self) -> Num {
        Num { v: if self.v == 0.0 { 0.0 } else { -self.v }, e: self.e.as_ref().map(|e| e.iter().map(|t| Term { n: -t.n, ..t.clone() }).collect()), soft: self.soft }
    }
    pub fn soften(mut self, soft: bool) -> Num {
        self.soft |= soft;
        self
    }
    pub fn abs(&self) -> Num {
        if self.v < 0.0 { self.neg() } else { self.clone() }
    }
    pub fn add(&self, b: &Num) -> Res<Num> {
        self.sum(b).map(|n| n.soften(self.soft || b.soft))
    }
    fn sum(&self, b: &Num) -> Res<Num> {
        if let (Some(x), Some(y)) = (&self.e, &b.e) {
            if let Some(n) = exact(x.iter().chain(y).cloned().collect()) {
                return Ok(n);
            }
        }
        let s = self.v + b.v; // a sum that cancels to rounding noise becomes 0
        Num::new(if s.abs() <= self.v.abs().max(b.v.abs()) * 1e-14 { 0.0 } else { s })
    }
    pub fn sub(&self, b: &Num) -> Res<Num> {
        self.add(&b.neg())
    }
    pub fn mul(&self, b: &Num) -> Res<Num> {
        self.product(b).map(|n| n.soften(self.soft || b.soft))
    }
    fn product(&self, b: &Num) -> Res<Num> {
        if let (Some(x), Some(y)) = (&self.e, &b.e) {
            let mut out = vec![];
            for s in x {
                for t in y {
                    let prod = s.r.saturating_mul(t.r);
                    if prod > 1_000_000_000 {
                        return Num::new(self.v * b.v);
                    }
                    let (k, r) = square_free(prod);
                    match s.n.checked_mul(t.n).and_then(|n| n.checked_mul(k as i128)) {
                        Some(n) => out.push(term(n, s.d * t.d, r, s.p + t.p)),
                        None => return Num::new(self.v * b.v),
                    }
                }
            }
            // keep sums of large terms from overflowing while they are combined
            if out.iter().all(|t| t.n.abs() < LIMIT * 1000 && t.d < LIMIT * 1000) {
                if let Some(n) = exact(out) {
                    return Ok(n);
                }
            }
        }
        Num::new(self.v * b.v)
    }
    pub fn inv(&self) -> Res<Num> {
        self.inverse().map(|n| n.soften(self.soft))
    }
    fn inverse(&self) -> Res<Num> {
        if self.v == 0.0 {
            return Err(Err::Math);
        }
        if let Some(e) = &self.e {
            if let [t] = &e[..] {
                if let Some(n) = exact(vec![term(t.d, t.n * t.r as i128, t.r, -t.p)]) {
                    return Ok(n);
                }
            }
            if let [a, b] = &e[..] {
                if a.p == 0 && b.p == 0 {
                    // rationalise a + b√r
                    if let Some(conj) = exact(vec![a.clone(), Term { n: -b.n, ..b.clone() }]) {
                        let den = self.mul(&conj)?;
                        if den.is_rational() && den.v != 0.0 {
                            return conj.mul(&den.inv()?);
                        }
                    }
                }
            }
        }
        Num::new(1.0 / self.v)
    }
    pub fn div(&self, b: &Num) -> Res<Num> {
        self.mul(&b.inv()?)
    }
    pub fn sqrt(&self) -> Res<Num> {
        if self.v < 0.0 {
            return Err(Err::Math);
        }
        if self.v == 0.0 {
            return Ok(Num::int(0));
        }
        if self.is_rational() {
            let t = &self.e.as_ref().unwrap()[0];
            if let Some(m) = t.n.checked_mul(t.d).filter(|m| *m <= 1_000_000_000_000) {
                let (k, r) = square_free(m as u64);
                if let Some(n) = exact(vec![term(k as i128, t.d, r, 0)]) {
                    return Ok(n);
                }
            }
        }
        Num::new(self.v.sqrt())
    }
    pub fn powi(&self, n: i64) -> Res<Num> {
        let (mut out, mut base, mut k) = (Num::int(1), if n < 0 { self.inv()? } else { self.clone() }, n.unsigned_abs());
        while k > 0 {
            if k & 1 == 1 {
                out = out.mul(&base)?;
            }
            k >>= 1;
            if k > 0 {
                base = base.mul(&base)?;
            }
        }
        Ok(out)
    }
    pub fn pow(&self, b: &Num) -> Res<Num> {
        if self.v == 0.0 {
            return if b.v <= 0.0 { Err(Err::Math) } else { Ok(Num::int(0)) };
        }
        if b.v.fract() == 0.0 && b.v.abs() <= 1000.0 {
            return self.powi(b.v as i64);
        }
        if b.is_rational() {
            let t = &b.e.as_ref().unwrap()[0];
            if t.d == 2 && self.v > 0.0 && t.n.abs() < 100 {
                return self.sqrt()?.powi(t.n as i64);
            }
            if self.v < 0.0 {
                if t.d % 2 == 0 {
                    return Err(Err::Math);
                }
                let m = (-self.v).powf(b.v);
                return Num::from_f(tidy(if t.n % 2 == 0 { m } else { -m }));
            }
        }
        if self.v < 0.0 {
            return Err(Err::Math);
        }
        Num::from_f(tidy(self.v.powf(b.v)))
    }
    /// self is the index: root(3, 8) = 2
    pub fn root_of(&self, a: &Num) -> Res<Num> {
        if self.v == 2.0 { a.sqrt() } else { a.pow(&self.inv()?) }
    }
    pub fn to_int(&self) -> Res<i64> {
        if self.v.fract() != 0.0 || self.v.abs() >= 1e15 { Err(Err::Math) } else { Ok(self.v as i64) }
    }
    pub fn factorial(&self) -> Res<Num> {
        let n = self.to_int()?;
        if !(0..=69).contains(&n) {
            return Err(Err::Math);
        }
        Num::from_f((1..=n).map(|x| x as f64).product())
    }
}

pub fn npr(n: &Num, r: &Num) -> Res<Num> {
    let (n, r) = (n.to_int()?, r.to_int()?);
    if r < 0 || r > n || n >= 10_000_000_000 {
        return Err(Err::Math);
    }
    let mut x = 1.0;
    for i in 0..r {
        x *= (n - i) as f64;
        if x >= 1e100 {
            return Err(Err::Math);
        }
    }
    Num::from_f(x)
}
pub fn ncr(n: &Num, r: &Num) -> Res<Num> {
    let (n, r) = (n.to_int()?, r.to_int()?);
    if r < 0 || r > n || n >= 10_000_000_000 {
        return Err(Err::Math);
    }
    let r = r.min(n - r);
    let mut x = 1.0;
    for i in 1..=r {
        x = x * (n - r + i) as f64 / i as f64;
        if x >= 1e100 {
            return Err(Err::Math);
        }
    }
    Num::from_f(x.round())
}
pub fn num_gcd(a: &Num, b: &Num) -> Res<Num> {
    Ok(Num::int(gcd(a.to_int()? as i128, b.to_int()? as i128) as i64))
}
pub fn num_lcm(a: &Num, b: &Num) -> Res<Num> {
    let (x, y) = (a.to_int()? as i128, b.to_int()? as i128);
    let g = gcd(x, y);
    Num::from_f(if g == 0 { 0.0 } else { (x / g * y).abs() as f64 })
}

/* ---- angles and trigonometry ---- */
impl Angle {
    pub fn half(self) -> f64 {
        match self {
            Angle::Deg => 180.0,
            Angle::Rad => PI,
            Angle::Gra => 200.0,
        }
    }
    pub fn to_rad(self, v: f64) -> f64 {
        v * PI / self.half()
    }
    pub fn of_rad(self, v: f64) -> f64 {
        v * self.half() / PI
    }
}
/// The angle in degrees when it is known exactly
fn degrees_of(a: &Num, u: Angle) -> Option<f64> {
    let e = a.e.as_ref()?;
    if u == Angle::Rad {
        return match &e[..] {
            [] => Some(0.0),
            [t] if t.p == 1 && t.r == 1 => Some(180.0 * t.n as f64 / t.d as f64),
            _ => None,
        };
    }
    a.is_rational().then(|| if u == Angle::Deg { a.v } else { a.v * 0.9 })
}
fn exact_sin(deg: f64) -> Option<Num> {
    let mut d = deg.rem_euclid(360.0);
    let neg = d >= 180.0;
    if neg {
        d -= 180.0;
    }
    if d > 90.0 {
        d = 180.0 - d;
    }
    if d.fract() != 0.0 {
        return None;
    }
    let n = exact(match d as i32 {
        0 => vec![],
        15 => vec![term(1, 4, 6, 0), term(-1, 4, 2, 0)],
        30 => vec![term(1, 2, 1, 0)],
        45 => vec![term(1, 2, 2, 0)],
        60 => vec![term(1, 2, 3, 0)],
        75 => vec![term(1, 4, 6, 0), term(1, 4, 2, 0)],
        90 => vec![term(1, 1, 1, 0)],
        _ => return None,
    })?;
    Some(if neg { n.neg() } else { n })
}
pub fn trig(name: &str, a: &Num, u: Angle) -> Res<Num> {
    if a.v.abs() >= if u == Angle::Rad { 157079632.7 } else { 9e9 } {
        return Err(Err::Math);
    }
    let (deg, r) = (degrees_of(a, u), u.to_rad(a.v));
    let sin = || deg.and_then(exact_sin).map_or_else(|| Num::new(r.sin()), Ok);
    let cos = || deg.and_then(|d| exact_sin(d + 90.0)).map_or_else(|| Num::new(r.cos()), Ok);
    match name {
        "sin" => sin(),
        "cos" => cos(),
        _ => {
            let c = cos()?;
            if c.v.abs() < 1e-15 { Err(Err::Math) } else { sin()?.div(&c) }
        }
    }
}
pub fn atrig(name: &str, a: &Num, u: Angle) -> Res<Num> {
    if name != "tan" && a.v.abs() > 1.0 {
        return Err(Err::Math);
    }
    let v = match name {
        "sin" => a.v.asin(),
        "cos" => a.v.acos(),
        _ => a.v.atan(),
    };
    let d = v.to_degrees();
    let deg = (d / 15.0).round() * 15.0;
    if (d - deg).abs() < 1e-12 {
        if u == Angle::Rad {
            return Num::pi().mul(&Num::ratio(deg as i64, 180));
        }
        if u == Angle::Deg {
            return Ok(Num::int(deg as i64));
        }
    }
    Num::from_f(tidy(u.of_rad(v)))
}
pub fn atan2(y: &Num, x: &Num, u: Angle) -> Res<Num> {
    if x.v == 0.0 {
        return if y.v == 0.0 { Ok(Num::int(0)) } else { atrig("sin", &Num::int(y.v.signum() as i64), u) };
    }
    let base = atrig("tan", &y.div(x)?, u)?;
    if x.v > 0.0 {
        return Ok(base);
    }
    let half = if u == Angle::Rad { Num::pi() } else { Num::int(u.half() as i64) };
    if y.v >= 0.0 { base.add(&half) } else { base.sub(&half) }
}

pub fn prime_factors(v: f64) -> Option<Vec<(u64, u32)>> {
    if v.fract() != 0.0 || !(1.0..1e10).contains(&v) {
        return None;
    }
    let (mut n, mut out, mut f) = (v as u64, vec![], 2u64);
    while f * f <= n {
        let mut k = 0;
        while n % f == 0 {
            n /= f;
            k += 1;
        }
        if k > 0 {
            out.push((f, k));
        }
        f += if f == 2 { 1 } else { 2 };
    }
    if n > 1 || out.is_empty() {
        out.push((n, 1));
    }
    Some(out)
}
