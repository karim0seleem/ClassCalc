//! Parser and evaluator. An expression is a list of nodes: plain tokens, or
//! templates (fraction, root, integral, ...) holding nested lists.
use crate::data;
use crate::num::*;
use crate::solvers::{normal_cdf, Stats};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Frac,
    Mixed,
    Sqrt,
    Cbrt,
    Root,
    Pow,
    LogB,
    Pow10,
    EPow,
    Abs,
    Int,
    Deriv,
    Sum,
}
impl Kind {
    pub fn slots(self) -> usize {
        match self {
            Kind::Mixed | Kind::Int | Kind::Sum => 3,
            Kind::Frac | Kind::Root | Kind::LogB | Kind::Deriv => 2,
            _ => 1,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    T(String),
    F(Kind, Vec<Vec<Node>>),
}
pub fn tok(s: &str) -> Node {
    Node::T(s.to_string())
}
impl Node {
    pub fn is(&self, s: &str) -> bool {
        matches!(self, Node::T(t) if t == s)
    }
    pub fn text(&self) -> &str {
        if let Node::T(t) = self { t } else { "" }
    }
    pub fn is_digit(&self) -> bool {
        let t = self.text();
        t.len() == 1 && t.as_bytes()[0].is_ascii_digit()
    }
}
pub const VARS: [&str; 9] = ["A", "B", "C", "D", "E", "F", "M", "x", "y"];

#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    R(Num),
    C(Num, Num),
    M(Vec<Vec<Num>>),
    V(Vec<Num>),
}
use Val::*;

pub type CellFn<'a> = &'a dyn Fn(&str) -> Res<Num>;
#[derive(Clone)]
pub struct Env<'a> {
    pub angle: Angle,
    pub vars: HashMap<String, Val>,
    pub ans: Val,
    pub pre_ans: Val,
    pub complex: bool,
    /// one-line notation: integrals stay decimal
    pub line: bool,
    pub mats: HashMap<String, Vec<Vec<Num>>>,
    pub vcts: HashMap<String, Vec<Num>>,
    pub stats: Option<&'a Stats>,
    pub cell: Option<CellFn<'a>>,
    /// display rounding used by Rnd(
    pub fix: Option<usize>,
    pub sci: Option<usize>,
    /// set by Pol/Rec and by ÷R, shown instead of the plain result
    pub pair: Option<[(&'static str, Num); 2]>,
    pub remainder: Option<(i64, i64)>,
    pub steps: u64,
    pub depth: u32,
}
impl Default for Env<'_> {
    fn default() -> Self {
        Env { angle: Angle::Deg, vars: HashMap::new(), ans: R(Num::int(0)), pre_ans: R(Num::int(0)), complex: false, line: false, mats: HashMap::new(), vcts: HashMap::new(),
            stats: None, cell: None, fix: None, sci: None, pair: None, remainder: None, steps: 0, depth: 0 }
    }
}

/* ---------- arithmetic on values ---------- */
fn zero() -> Num {
    Num::int(0)
}
pub fn cx(re: Num, im: Num) -> Val {
    if im.is_zero() { R(re) } else { C(re, im) }
}
impl Val {
    pub fn real(self) -> Res<Num> {
        match self {
            R(n) => Ok(n),
            C(..) => Err(Err::Math),
            _ => Err(Err::Argument),
        }
    }
    pub fn parts(self) -> Res<(Num, Num)> {
        match self {
            R(n) => Ok((n, zero())),
            C(a, b) => Ok((a, b)),
            _ => Err(Err::Argument),
        }
    }
    pub fn is_list(&self) -> bool {
        matches!(self, M(_) | V(_))
    }
}
fn dot(a: &[Num], b: &[Num]) -> Res<Num> {
    if a.len() != b.len() {
        return Err(Err::Dimension);
    }
    a.iter().zip(b).try_fold(zero(), |s, (x, y)| s.add(&x.mul(y)?))
}
fn mat_mul(a: &[Vec<Num>], b: &[Vec<Num>]) -> Res<Vec<Vec<Num>>> {
    if a[0].len() != b.len() {
        return Err(Err::Dimension);
    }
    a.iter().map(|row| (0..b[0].len()).map(|j| dot(row, &b.iter().map(|r| r[j].clone()).collect::<Vec<_>>())).collect()).collect()
}
fn minor(a: &[Vec<Num>], r: usize, c: usize) -> Vec<Vec<Num>> {
    a.iter().enumerate().filter(|(i, _)| *i != r).map(|(_, row)| row.iter().enumerate().filter(|(j, _)| *j != c).map(|(_, x)| x.clone()).collect()).collect()
}
pub fn det(a: &[Vec<Num>]) -> Res<Num> {
    if a.len() != a[0].len() {
        return Err(Err::Dimension);
    }
    if a.len() == 1 {
        return Ok(a[0][0].clone());
    }
    let mut s = zero();
    for j in 0..a.len() {
        let t = a[0][j].mul(&det(&minor(a, 0, j))?)?;
        s = if j % 2 == 1 { s.sub(&t)? } else { s.add(&t)? };
    }
    Ok(s)
}
fn mat_inv(a: &[Vec<Num>]) -> Res<Vec<Vec<Num>>> {
    let d = det(a)?;
    if d.is_zero() {
        return Err(Err::Math);
    }
    if a.len() == 1 {
        return Ok(vec![vec![d.inv()?]]);
    }
    (0..a.len()).map(|i| (0..a.len()).map(|j| {
        let c = det(&minor(a, j, i))?.div(&d)?;
        Ok(if (i + j) % 2 == 1 { c.neg() } else { c })
    }).collect()).collect()
}
fn plus(a: Val, b: Val, minus: bool) -> Res<Val> {
    let f = |x: &Num, y: &Num| if minus { x.sub(y) } else { x.add(y) };
    match (a, b) {
        (M(a), M(b)) if a.len() == b.len() && a[0].len() == b[0].len() => Ok(M(a.iter().zip(&b).map(|(r, s)| r.iter().zip(s).map(|(x, y)| f(x, y)).collect()).collect::<Res<_>>()?)),
        (V(a), V(b)) if a.len() == b.len() => Ok(V(a.iter().zip(&b).map(|(x, y)| f(x, y)).collect::<Res<_>>()?)),
        (a, b) if a.is_list() != b.is_list() => Err(Err::Math),
        (a, b) if a.is_list() || b.is_list() => Err(Err::Dimension),
        (a, b) => {
            let ((a, b), (c, d)) = (a.parts()?, b.parts()?);
            Ok(cx(f(&a, &c)?, f(&b, &d)?))
        }
    }
}
fn times(a: Val, b: Val) -> Res<Val> {
    match (a, b) {
        (M(a), M(b)) => Ok(M(mat_mul(&a, &b)?)),
        (V(a), V(b)) => {
            if a.len() != b.len() {
                return Err(Err::Dimension);
            }
            let g = |v: &Vec<Num>, i: usize| v.get(i).cloned().unwrap_or_else(zero);
            let c = |i: usize, j: usize| g(&a, i).mul(&g(&b, j))?.sub(&g(&a, j).mul(&g(&b, i))?);
            Ok(V(vec![c(1, 2)?, c(2, 0)?, c(0, 1)?]))
        }
        (M(_), V(_)) | (V(_), M(_)) => Err(Err::Argument),
        (M(m), s) | (s, M(m)) => {
            let s = s.real()?;
            Ok(M(m.iter().map(|r| r.iter().map(|x| x.mul(&s)).collect()).collect::<Res<_>>()?))
        }
        (V(v), s) | (s, V(v)) => {
            let s = s.real()?;
            Ok(V(v.iter().map(|x| x.mul(&s)).collect::<Res<_>>()?))
        }
        (a, b) => {
            let ((a, b), (c, d)) = (a.parts()?, b.parts()?);
            Ok(cx(a.mul(&c)?.sub(&b.mul(&d)?)?, a.mul(&d)?.add(&b.mul(&c)?)?))
        }
    }
}
fn reciprocal(a: Val) -> Res<Val> {
    match a {
        R(n) => Ok(R(n.inv()?)),
        M(m) => Ok(M(mat_inv(&m)?)),
        V(_) => Err(Err::Argument),
        C(a, b) => {
            let d = a.mul(&a)?.add(&b.mul(&b)?)?;
            Ok(cx(a.div(&d)?, b.div(&d)?.neg()))
        }
    }
}
fn power(a: Val, b: Num, complex: bool) -> Res<Val> {
    match a {
        R(a) if complex && a.v < 0.0 && b.v == 0.5 => Ok(cx(zero(), a.neg().sqrt()?)),
        R(a) => Ok(R(a.pow(&b)?)),
        V(_) => Err(Err::Argument),
        a => {
            let n = b.to_int()?;
            if n.abs() > 100 {
                return Err(Err::Math);
            }
            let mut out = if let M(m) = &a {
                if m.len() != m[0].len() {
                    return Err(Err::Dimension);
                }
                M(identity(m.len()))
            } else {
                R(Num::int(1))
            };
            let base = if n < 0 { reciprocal(a)? } else { a };
            for _ in 0..n.abs() {
                out = times(out, base.clone())?;
            }
            Ok(out)
        }
    }
}
fn identity(n: usize) -> Vec<Vec<Num>> {
    (0..n).map(|i| (0..n).map(|j| Num::int((i == j) as i64)).collect()).collect()
}
pub fn absolute(a: Val) -> Res<Val> {
    Ok(match a {
        R(n) => R(n.abs()),
        C(a, b) => R(a.mul(&a)?.add(&b.mul(&b)?)?.sqrt()?),
        V(v) => R(dot(&v, &v)?.sqrt()?),
        M(m) => M(m.iter().map(|r| r.iter().map(Num::abs).collect()).collect()),
    })
}
pub fn argument(a: Val, u: Angle) -> Res<Num> {
    let (x, y) = a.parts()?;
    atan2(&y, &x, u)
}
fn sqrt_val(v: Val, complex: bool) -> Res<Val> {
    let v = v.real()?;
    if v.v < 0.0 && complex { Ok(cx(zero(), v.neg().sqrt()?)) } else { Ok(R(v.sqrt()?)) }
}

/* ---------- numerical methods ---------- */
/// Evaluate nodes at x = v
pub fn at_x(nodes: &[Node], env: &mut Env, v: f64) -> Res<f64> {
    let old = env.vars.insert("x".into(), R(Num::new(v)?));
    let r = evaluate(nodes, env).and_then(Val::real);
    match old {
        Some(o) => env.vars.insert("x".into(), o),
        None => env.vars.remove("x"),
    };
    Ok(r?.v)
}
/// Adaptive Gauss-Kronrod (7, 15)
pub fn integrate(f: &mut dyn FnMut(f64) -> Res<f64>, a: f64, b: f64) -> Res<f64> {
    const X: [f64; 7] = [0.991455371120813, 0.949107912342759, 0.864864423359769, 0.741531185599394, 0.586087235467691, 0.405845151377397, 0.207784955007898];
    const WK: [f64; 8] = [0.022935322010529, 0.063092092629979, 0.104790010322250, 0.140653259715525, 0.169004726639267, 0.190350578064785, 0.204432940075298, 0.209482141084728];
    const WG: [f64; 4] = [0.129484966168870, 0.279705391489277, 0.381830050505119, 0.417959183673469];
    let (mut todo, mut total, mut calls) = (vec![(a, b, 0)], 0.0, 0);
    while let Some((a, b, depth)) = todo.pop() {
        let (c, h) = ((a + b) / 2.0, (b - a) / 2.0);
        let fc = f(c)?;
        let (mut k, mut g) = (fc * WK[7], fc * WG[3]);
        for i in 0..7 {
            let s = f(c - h * X[i])? + f(c + h * X[i])?;
            k += WK[i] * s;
            if i % 2 == 1 {
                g += WG[i / 2] * s;
            }
        }
        calls += 1;
        if calls > 3000 {
            return Err(Err::Timeout);
        }
        if depth > 30 || ((k - g) * h).abs() <= 1e-11 * (k * h).abs().max(1.0) {
            total += k * h;
        } else {
            todo.push((a, c, depth + 1));
            todo.push((c, b, depth + 1));
        }
    }
    Ok(total)
}
/// Richardson-extrapolated central difference
pub fn derivative(f: &mut dyn FnMut(f64) -> Res<f64>, x: f64) -> Res<f64> {
    let (mut h, mut best, mut err) = ((x.abs() * 1e-3).max(1e-2), 0.0, f64::INFINITY);
    let mut t: Vec<Vec<f64>> = vec![];
    for i in 0..10 {
        let mut row = vec![(f(x + h)? - f(x - h)?) / (2.0 * h)];
        for j in 1..=i {
            let v = row[j - 1] + (row[j - 1] - t[i - 1][j - 1]) / (4f64.powi(j as i32) - 1.0);
            if (v - row[j - 1]).abs() < err {
                err = (v - row[j - 1]).abs();
                best = v;
            }
            row.push(v);
        }
        t.push(row);
        h /= 2.0;
    }
    Ok(format!("{best:.9e}").parse().unwrap_or(best))
}
/// Root of left - right near the guess, what is left of left - right there, and whether the search has ended.
/// What comes only from the last digit of the numbers counts as nothing.
pub fn solve(left: &[Node], right: Option<&[Node]>, env: &mut Env, guess: f64) -> Res<(f64, f64, bool)> {
    for side in [Some(left), right].into_iter().flatten() {
        if let Err(e @ (Err::Syntax | Err::Variable | Err::Argument)) = at_x(side, env, guess) {
            return Err(e);
        }
    }
    let (x, d, done) = root(left, right, env, guess)?;
    let l = at_x(left, env, x).unwrap_or(0.0).abs();
    let r = right.map_or(0.0, |r| at_x(r, env, x).unwrap_or(0.0)).abs();
    let h = 1e-6 * x.abs().max(1e-6);
    let mut f = |x: f64| Some(at_x(left, env, x).ok()? - right.map_or(Some(0.0), |r| at_x(r, env, x).ok())?);
    let slope = f(x + h).zip(f(x - h)).map_or(0.0, |(a, b)| ((a - b) / (2.0 * h)).abs());
    Ok((x, if done && d.abs() <= 1e-13 * (l.max(r) + slope * x.abs()) { 0.0 } else { d }, done))
}
/// The shortest number next to x that solves the equation as well as x does
fn neat(f: &mut dyn FnMut(f64) -> f64, x: f64) -> (f64, f64) {
    let y = f(x);
    for digits in 0..13 {
        let r: f64 = format!("{x:.digits$e}").parse().unwrap_or(x);
        if (r - x).abs() <= 1e-6 * x.abs() {
            let d = f(r);
            if d.abs() <= y.abs() {
                return (r, d);
            }
        }
    }
    (x, y)
}
/// Newton first, then a bracket search
fn root(left: &[Node], right: Option<&[Node]>, env: &mut Env, guess: f64) -> Res<(f64, f64, bool)> {
    let mut f = |x: f64| -> f64 {
        let l = at_x(left, env, x);
        let r = right.map_or(Ok(0.0), |r| at_x(r, env, x));
        if let (Ok(l), Ok(r)) = (l, r) { l - r } else { f64::NAN }
    };
    let mut x = guess;
    let first = f(guess).abs();
    let mut near = None;
    for i in 0..=40 {
        let y = f(x);
        if y == 0.0 {
            let (x, d) = neat(&mut f, x);
            return Ok((x, d, true));
        }
        if i == 40 {
            // closer all the time, but still not there
            if y.abs() < 1e-6 * first {
                near = Some((x, y));
            }
            break;
        }
        let h = 1e-7 * if x == 0.0 { 1.0 } else { x.abs() };
        let d = (f(x + h) - f(x - h)) / (2.0 * h);
        if !y.is_finite() || !d.is_finite() || d == 0.0 {
            break;
        }
        let nx = x - y / d;
        if (nx - x).abs() <= 1e-13 * x.abs() {
            let (x, d) = neat(&mut f, nx);
            if d.abs() <= 1e-9 * x.abs().max(1.0) {
                return Ok((x, d, true));
            }
            break;
        }
        x = nx;
    }
    let mut step = 0.01;
    while step < 1e10 {
        let s = step / 1.3;
        for (mut lo, mut hi) in [(guess + s, guess + step), (guess - step, guess - s), (guess, guess + step), (guess - step, guess)] {
            let mut fl = f(lo);
            if !(fl * f(hi) <= 0.0) {
                continue;
            }
            for _ in 0..200 {
                let m = (lo + hi) / 2.0;
                let fm = f(m);
                if fl * fm <= 0.0 {
                    hi = m;
                } else {
                    lo = m;
                    fl = fm;
                }
            }
            let r = (lo + hi) / 2.0;
            let fr = f(r);
            if fr.abs() < 1e-6 {
                let (x, d) = neat(&mut f, r);
                return Ok((x, d, true));
            }
        }
        step *= 1.3;
    }
    near.map(|(x, y)| (x, y, false)).ok_or(Err::CantSolve)
}

/* ---------- parser ---------- */
struct P<'n, 'e, 'a> {
    n: &'n [Node],
    i: usize,
    env: &'e mut Env<'a>,
}
pub fn evaluate(nodes: &[Node], env: &mut Env) -> Res<Val> {
    env.steps += 1;
    if env.steps > 3_000_000 {
        return Err(Err::Timeout);
    }
    let mut p = P { n: nodes, i: 0, env };
    let v = p.expr()?;
    if p.i != nodes.len() { Err(Err::Syntax) } else { Ok(v) }
}
fn unit_mark(t: &str) -> Option<Angle> {
    match t {
        "°" | "º" => Some(Angle::Deg),
        "ʳ" => Some(Angle::Rad),
        "ᵍ" => Some(Angle::Gra),
        _ => None,
    }
}
impl P<'_, '_, '_> {
    fn t(&self) -> &str {
        self.n.get(self.i).map_or("", |n| n.text())
    }
    fn eat(&mut self, s: &str) -> bool {
        let hit = self.t() == s && self.i < self.n.len();
        self.i += hit as usize;
        hit
    }
    fn digit(&self) -> bool {
        self.n.get(self.i).is_some_and(|n| n.is_digit())
    }
    fn number_next(&self) -> bool {
        self.digit() || self.t() == "."
    }
    fn close(&mut self) -> Res<()> {
        if self.eat(")") || self.i >= self.n.len() { Ok(()) } else { Err(Err::Syntax) }
    }
    fn starts_value(&self) -> bool {
        match self.n.get(self.i) {
            None => false,
            Some(Node::F(k, _)) => *k != Kind::Pow,
            Some(Node::T(t)) => self.number_next() || t.ends_with('(') || VARS.contains(&t.as_str()) || ["π", "e", "i", "Ans", "PreAns", "Ran#"].contains(&t.as_str())
                || ["const:", "Mat", "Vct", "stat:"].iter().any(|p| t.starts_with(p)),
        }
    }
    /// Every nested bracket, function and template passes through here, so this is where depth is limited
    fn expr(&mut self) -> Res<Val> {
        if self.env.depth >= 40 {
            return Err(Err::Stack);
        }
        self.env.depth += 1;
        let v = self.sum();
        self.env.depth -= 1;
        v
    }
    fn sum(&mut self) -> Res<Val> {
        let mut v = self.term()?;
        loop {
            if self.eat("+") {
                v = plus(v, self.term()?, false)?;
            } else if self.eat("−") {
                v = plus(v, self.term()?, true)?;
            } else {
                return Ok(v);
            }
        }
    }
    fn term(&mut self) -> Res<Val> {
        let mut v = self.permutation()?;
        loop {
            if self.eat("×") {
                v = times(v, self.permutation()?)?;
            } else if self.eat("÷") {
                let d = self.permutation()?;
                v = divide(v, d)?;
                if let R(n) = v {
                    v = R(n.soften(true));
                }
            } else if self.eat("÷R") {
                let (a, b) = (v.real()?.to_int()?, self.permutation()?.real()?.to_int()?);
                v = if a > 0 && b > 0 {
                    self.env.remainder = Some((a / b, a % b));
                    R(Num::int(a / b))
                } else {
                    R(Num::int(a).div(&Num::int(b))?)
                };
            } else if self.eat("•") {
                match (v, self.permutation()?) {
                    (V(a), V(b)) => v = R(dot(&a, &b)?),
                    _ => return Err(Err::Argument),
                }
            } else {
                return Ok(v);
            }
        }
    }
    fn permutation(&mut self) -> Res<Val> {
        let mut v = self.implicit()?;
        loop {
            if self.eat("nPr") {
                v = R(npr(&v.real()?, &self.implicit()?.real()?)?);
            } else if self.eat("nCr") {
                v = R(ncr(&v.real()?, &self.implicit()?.real()?)?);
            } else if self.eat("∠") {
                if !self.env.complex {
                    return Err(Err::Syntax);
                }
                let (r, th) = (v.real()?, self.implicit()?.real()?);
                v = cx(r.mul(&trig("cos", &th, self.env.angle)?)?, r.mul(&trig("sin", &th, self.env.angle)?)?);
            } else {
                return Ok(v);
            }
        }
    }
    /// Omitted × binds tighter than ÷, so 1÷2π is 1÷(2π)
    fn implicit(&mut self) -> Res<Val> {
        let mut v = self.unary()?;
        while self.starts_value() {
            v = times(v, self.unary()?)?;
        }
        Ok(v)
    }
    fn unary(&mut self) -> Res<Val> {
        if self.eat("neg") || self.eat("−") {
            return times(R(Num::int(-1)), self.unary()?);
        }
        if self.eat("+") {
            return self.unary();
        }
        self.postfix()
    }
    fn postfix(&mut self) -> Res<Val> {
        let mut v = self.primary()?;
        loop {
            let t = match self.n.get(self.i) {
                None => return Ok(v),
                Some(Node::F(Kind::Pow, s)) => {
                    self.i += 1;
                    let b = self.sub(&s[0])?.real()?;
                    v = power(v, b, self.env.complex)?;
                    continue;
                }
                Some(Node::F(..)) => return Ok(v),
                Some(Node::T(t)) => t.clone(),
            };
            v = match t.as_str() {
                "²" => power(v, Num::int(2), false)?,
                "³" => power(v, Num::int(3), false)?,
                "⁻¹" => reciprocal(v)?,
                "!" => R(v.real()?.factorial()?),
                "%" => R(v.real()?.div(&Num::int(100))?),
                "°" | "º" | "ʳ" | "ᵍ" => {
                    self.i += 1;
                    let (from, to, v0) = (unit_mark(&t).unwrap(), self.env.angle, v.real()?);
                    if t == "°" && self.number_next() {
                        // sexagesimal d°m°s°
                        let (mut total, mut k) = (v0, 60);
                        while k <= 3600 && self.number_next() {
                            let part = self.number()?.div(&Num::int(k))?;
                            if !self.eat("°") {
                                return Err(Err::Syntax);
                            }
                            total = total.add(&part)?;
                            k *= 60;
                        }
                        v = R(total);
                    } else if from != to {
                        v = R(if from == Angle::Deg && to == Angle::Rad { v0.mul(&Num::pi())?.div(&Num::int(180))? } else { Num::from_f(tidy(to.of_rad(from.to_rad(v0.v))))? });
                    } else {
                        v = R(v0);
                    }
                    continue;
                }
                "▸r∠θ" | "▸a+bi" => v,
                _ if t.starts_with("conv:") => {
                    let c = &data::conversions()[t[5..].parse::<usize>().map_err(|_| Err::Syntax)?];
                    let v = v.real()?;
                    // factors with a short decimal keep fractions exact
                    match Num::literal(&c.factor.to_string()) {
                        Ok(k) if c.offset == 0.0 && c.factor.to_string().len() < 9 => R(v.mul(&k)?),
                        _ => R(Num::from_f(tidy(v.v * c.factor + c.offset))?),
                    }
                }
                _ if t.starts_with("sym:") => {
                    let e = data::ENG.iter().find(|x| x.0 == &t[4..]).ok_or(Err::Syntax)?.1;
                    R(v.real()?.mul(&Num::int(10).powi(e as i64)?)?)
                }
                _ if t.starts_with("est:") => R(Num::from_f(self.env.stats.ok_or(Err::Syntax)?.estimate(&t[4..], v.real()?.v)?)?),
                _ => return Ok(v),
            };
            self.i += 1;
        }
    }
    fn number(&mut self) -> Res<Num> {
        let mut s = String::new();
        while self.number_next() {
            s += self.t();
            self.i += 1;
        }
        let v = Num::literal(&s)?;
        if !self.eat("E") {
            return Ok(v);
        }
        let neg = self.eat("neg") || self.eat("−");
        if !neg {
            self.eat("+");
        }
        let mut e = String::new();
        while self.digit() {
            e += self.t();
            self.i += 1;
        }
        let e: i64 = e.parse().map_err(|_| Err::Syntax)?;
        if e > 99 {
            return if neg { Ok(zero()) } else { Err(Err::Math) };
        }
        // 10^e has no exact form past 10^15; go through the decimal text to avoid rounding noise
        let x = v.mul(&Num::int(10).powi(if neg { -e } else { e })?)?;
        if x.e.is_some() { Ok(x) } else { Num::new(format!("{}e{}{e}", v.v, if neg { "-" } else { "" }).parse().unwrap_or(x.v)) }
    }
    fn args(&mut self, min: usize, max: usize) -> Res<Vec<Val>> {
        let mut out = vec![self.expr()?];
        while self.eat(",") {
            out.push(self.expr()?);
        }
        self.close()?;
        if out.len() < min || out.len() > max { Err(Err::Syntax) } else { Ok(out) }
    }
    fn one(&mut self) -> Res<Val> {
        Ok(self.args(1, 1)?.remove(0))
    }
    fn two(&mut self) -> Res<(Num, Num)> {
        let mut a = self.args(2, 2)?;
        let b = a.pop().unwrap().real()?;
        Ok((a.pop().unwrap().real()?, b))
    }
    fn cell_ref(&mut self) -> Res<String> {
        self.eat("$");
        let mut s = self.t().to_string();
        if !["A", "B", "C", "D", "E"].contains(&s.as_str()) {
            return Err(Err::Syntax);
        }
        self.i += 1;
        self.eat("$");
        while self.digit() {
            s += self.t();
            self.i += 1;
        }
        if s.len() < 2 { Err(Err::Syntax) } else { Ok(s) }
    }
    fn primary(&mut self) -> Res<Val> {
        let t = match self.n.get(self.i) {
            None => return Err(Err::Syntax),
            Some(Node::F(k, s)) => {
                self.i += 1;
                return self.template(*k, s);
            }
            Some(Node::T(t)) => t.clone(),
        };
        if self.number_next() {
            return Ok(R(self.number()?));
        }
        if let Some(cell) = self.env.cell {
            let next = self.n.get(self.i + 1);
            if t == "$" || (["A", "B", "C", "D", "E"].contains(&t.as_str()) && next.is_some_and(|n| n.is_digit() || n.is("$"))) {
                let r = self.cell_ref()?;
                return Ok(R(cell(&r)?));
            }
        }
        self.i += 1;
        if VARS.contains(&t.as_str()) {
            return Ok(self.env.vars.get(&t).cloned().unwrap_or(R(zero())));
        }
        match t.as_str() {
            "(" => {
                let v = self.expr()?;
                self.close()?;
                Ok(v)
            }
            "π" => Ok(R(Num::pi())),
            "e" => Ok(R(Num::new(std::f64::consts::E)?)),
            "i" if self.env.complex => Ok(C(zero(), Num::int(1))),
            "Ans" => Ok(self.env.ans.clone()),
            "PreAns" => Ok(self.env.pre_ans.clone()),
            "Ran#" => Ok(R(Num::ratio((random() * 1000.0) as i64, 1000))),
            _ if t.starts_with("const:") => Ok(R(Num::from_f(data::CONSTANTS[t[6..].parse::<usize>().map_err(|_| Err::Syntax)?].2)?)),
            _ if t.starts_with("Mat") => Ok(M(self.env.mats.get(&t[3..]).ok_or(Err::Dimension)?.clone())),
            _ if t.starts_with("Vct") => Ok(V(self.env.vcts.get(&t[3..]).ok_or(Err::Dimension)?.clone())),
            _ if t.starts_with("stat:") => Ok(R(Num::from_f(self.env.stats.ok_or(Err::Syntax)?.value(&t[5..])?)?)),
            _ if t.ends_with('(') => self.call(&t[..t.len() - 1]),
            _ => Err(Err::Syntax),
        }
    }
    fn call(&mut self, name: &str) -> Res<Val> {
        let u = self.env.angle;
        let f = |v: f64| Ok(R(Num::from_f(v)?));
        if let (Some(cell), "Sum" | "Mean" | "Min" | "Max") = (self.env.cell, name) {
            let a = self.cell_ref()?;
            if !self.eat(":") {
                return Err(Err::Syntax);
            }
            let b = self.cell_ref()?;
            self.close()?;
            let row = |s: &str| s[1..].parse::<u32>().unwrap_or(0);
            let (ca, cb) = (a.as_bytes()[0].min(b.as_bytes()[0]), a.as_bytes()[0].max(b.as_bytes()[0]));
            let (ra, rb) = (row(&a).min(row(&b)), row(&a).max(row(&b)).min(99));
            let mut vals = vec![];
            for c in ca..=cb {
                for r in ra..=rb {
                    vals.push(cell(&format!("{}{r}", c as char))?);
                }
            }
            let pick = |min: bool| vals.iter().skip(1).fold(vals[0].clone(), |m, v| if (v.v < m.v) == min && v.v != m.v { v.clone() } else { m });
            return Ok(R(match name {
                "Min" => pick(true),
                "Max" => pick(false),
                _ => {
                    let s = vals.iter().try_fold(zero(), |s, v| s.add(v))?;
                    if name == "Mean" { s.div(&Num::int(vals.len() as i64))? } else { s }
                }
            }));
        }
        match name {
            "sin" | "cos" | "tan" => Ok(R(trig(name, &self.one()?.real()?, u)?)),
            "sin⁻¹" | "cos⁻¹" | "tan⁻¹" => Ok(R(atrig(&name[..3], &self.one()?.real()?, u)?)),
            "sinh" => f(self.one()?.real()?.v.sinh()),
            "cosh" => f(self.one()?.real()?.v.cosh()),
            "tanh" => f(self.one()?.real()?.v.tanh()),
            "sinh⁻¹" => f(self.one()?.real()?.v.asinh()),
            "cosh⁻¹" => f(self.one()?.real()?.v.acosh()),
            "tanh⁻¹" => f(self.one()?.real()?.v.atanh()),
            "ln" => {
                let x = self.one()?.real()?.v;
                if x <= 0.0 { Err(Err::Math) } else { f(tidy(x.ln())) }
            }
            "log" => {
                let a = self.args(1, 2)?.into_iter().map(Val::real).collect::<Res<Vec<_>>>()?;
                if a.len() == 2 { log_base(a[0].v, a[1].v) } else { log_base(10.0, a[0].v) }
            }
            "Abs" => absolute(self.one()?),
            "Rnd" => {
                let v = self.one()?.real()?.v;
                let s = match (self.env.fix, self.env.sci) {
                    (Some(n), _) => format!("{v:.n$}"),
                    (_, Some(n)) => format!("{v:.*e}", n - 1),
                    _ => format!("{v:.9e}"),
                };
                let (neg, s) = (s.starts_with('-'), s.trim_start_matches('-').to_string());
                let n = match s.contains('e') {
                    true => { let x: f64 = s.parse().unwrap_or(v.abs()); if (1e-6..1e9).contains(&x) { Num::literal(&x.to_string())? } else { Num::from_f(x)? } }
                    _ => Num::literal(&s)?,
                };
                Ok(R(if neg { n.neg() } else { n }))
            }
            "Int" => f(self.one()?.real()?.v.trunc()),
            "Intg" => f(self.one()?.real()?.v.floor()),
            "RanInt#" => {
                let (a, b) = self.two()?;
                let (a, b) = (a.to_int()?, b.to_int()?);
                if a >= b { Err(Err::Math) } else { Ok(R(Num::int(a + (random() * (b - a + 1) as f64) as i64))) }
            }
            "GCD" => {
                let (a, b) = self.two()?;
                Ok(R(num_gcd(&a, &b)?))
            }
            "LCM" => {
                let (a, b) = self.two()?;
                Ok(R(num_lcm(&a, &b)?))
            }
            "Pol" | "Rec" => {
                let (a, b) = self.two()?;
                let (p, q) = if name == "Pol" {
                    (a.mul(&a)?.add(&b.mul(&b)?)?.sqrt()?, atan2(&b, &a, u)?)
                } else {
                    (a.mul(&trig("cos", &b, u)?)?, a.mul(&trig("sin", &b, u)?)?)
                };
                self.env.vars.insert("x".into(), R(p.clone()));
                self.env.vars.insert("y".into(), R(q.clone()));
                let names = if name == "Pol" { ["r", "θ"] } else { ["x", "y"] };
                self.env.pair = Some([(names[0], p.clone()), (names[1], q)]);
                Ok(R(p))
            }
            "Arg" => {
                let z = self.one()?;
                Ok(R(argument(z, u)?))
            }
            "Conjg" => {
                let (a, b) = self.one()?.parts()?;
                Ok(cx(a, b.neg()))
            }
            "ReP" => Ok(R(self.one()?.parts()?.0)),
            "ImP" => Ok(R(self.one()?.parts()?.1)),
            "Det" => match self.one()? {
                M(m) => Ok(R(det(&m)?)),
                _ => Err(Err::Argument),
            },
            "Trn" => match self.one()? {
                M(m) => Ok(M((0..m[0].len()).map(|j| m.iter().map(|r| r[j].clone()).collect()).collect())),
                _ => Err(Err::Argument),
            },
            "Identity" => {
                let n = self.one()?.real()?.to_int()?;
                if (1..=4).contains(&n) { Ok(M(identity(n as usize))) } else { Err(Err::Dimension) }
            }
            "UnitV" => match self.one()? {
                V(v) => {
                    let n = dot(&v, &v)?.sqrt()?;
                    Ok(V(v.iter().map(|x| x.div(&n)).collect::<Res<_>>()?))
                }
                _ => Err(Err::Argument),
            },
            "Angle" => {
                let mut a = self.args(2, 2)?;
                match (a.remove(0), a.remove(0)) {
                    (V(a), V(b)) => {
                        let n = (dot(&a, &a)?.v * dot(&b, &b)?.v).sqrt();
                        if n == 0.0 {
                            return Err(Err::Math);
                        }
                        Ok(R(atrig("cos", &Num::from_f(tidy(dot(&a, &b)?.v / n).clamp(-1.0, 1.0))?, u)?))
                    }
                    _ => Err(Err::Argument),
                }
            }
            "P" | "Q" | "R" => {
                let c = normal_cdf(self.one()?.real()?.v);
                f(match name {
                    "P" => c,
                    "Q" => (c - 0.5).abs(),
                    _ => 1.0 - c,
                })
            }
            _ => Err(Err::Syntax),
        }
    }
    fn sub(&mut self, s: &[Node]) -> Res<Val> {
        if s.is_empty() { Err(Err::Syntax) } else { evaluate(s, self.env) }
    }
    fn template(&mut self, k: Kind, s: &[Vec<Node>]) -> Res<Val> {
        let f = |v: f64| Ok(R(Num::from_f(v)?));
        match k {
            Kind::Frac => {
                let a = self.sub(&s[0])?;
                let b = self.sub(&s[1])?;
                divide(a, b)
            }
            Kind::Mixed => {
                let w = self.sub(&s[0])?.real()?;
                let q = self.sub(&s[1])?.real()?.div(&self.sub(&s[2])?.real()?)?;
                Ok(R(if w.v < 0.0 { w.sub(&q)? } else { w.add(&q)? }))
            }
            Kind::Sqrt => {
                let v = self.sub(&s[0])?;
                sqrt_val(v, self.env.complex)
            }
            Kind::Cbrt => Ok(R(Num::int(3).root_of(&self.sub(&s[0])?.real()?)?)),
            Kind::Root => {
                let n = self.sub(&s[0])?.real()?;
                Ok(R(n.root_of(&self.sub(&s[1])?.real()?)?))
            }
            Kind::LogB => {
                let b = self.sub(&s[0])?.real()?.v;
                log_base(b, self.sub(&s[1])?.real()?.v)
            }
            Kind::Pow10 => Ok(R(Num::int(10).pow(&self.sub(&s[0])?.real()?)?)),
            Kind::EPow => f(self.sub(&s[0])?.real()?.v.exp()),
            Kind::Abs => absolute(self.sub(&s[0])?),
            Kind::Int => {
                let (a, b) = (self.sub(&s[1])?.real()?.v, self.sub(&s[2])?.real()?.v);
                let env = &mut *self.env;
                let v = tidy(integrate(&mut |x| at_x(&s[0], env, x), a, b)?);
                Ok(R(if env.line { Num::from_f(v)? } else { Num::near(v)? }))
            }
            Kind::Deriv => {
                let x = self.sub(&s[1])?.real()?.v;
                let env = &mut *self.env;
                let v = derivative(&mut |x| at_x(&s[0], env, x), x)?;
                // short decimals become fractions
                let short = (v * 1e5).round() / 1e5;
                Ok(R(if !env.line && short != 0.0 && (v - short).abs() < 1e-10 * v.abs() { Num::literal(&short.abs().to_string()).map(|n| if v < 0.0 { n.neg() } else { n })? } else { Num::from_f(v)? }))
            }
            Kind::Sum => {
                let (a, b) = (self.sub(&s[1])?.real()?.to_int()?, self.sub(&s[2])?.real()?.to_int()?);
                if a > b || b - a > 100_000 {
                    return Err(Err::Math);
                }
                let old = self.env.vars.get("x").cloned();
                let mut run = || -> Res<Num> {
                    let mut total = zero();
                    for k in a..=b {
                        self.env.vars.insert("x".into(), R(Num::int(k)));
                        total = total.add(&self.sub(&s[0])?.real()?)?;
                    }
                    Ok(total)
                };
                let r = run();
                self.env.vars.insert("x".into(), old.unwrap_or(R(zero())));
                Ok(R(r?))
            }
            Kind::Pow => Err(Err::Syntax),
        }
    }
}
fn divide(a: Val, b: Val) -> Res<Val> {
    if b.is_list() { Err(Err::Argument) } else { times(a, reciprocal(b)?) }
}
fn log_base(b: f64, x: f64) -> Res<Val> {
    if x <= 0.0 || b <= 0.0 || b == 1.0 {
        return Err(Err::Math);
    }
    let v = if b == 10.0 { x.log10() } else if b == 2.0 { x.log2() } else { x.ln() / b.ln() };
    // exact powers such as log₃81 come out as whole numbers
    let r = v.round();
    Ok(R(Num::from_f(if (v - r).abs() < 1e-12 && (b.powf(r) - x).abs() <= x * 1e-14 { r } else { tidy(v) })?))
}
/// Small xorshift generator seeded from the clock
fn random() -> f64 {
    use std::cell::Cell;
    thread_local!(static S: Cell<u64> = Cell::new(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1));
    S.with(|s| {
        let mut x = s.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        s.set(x);
        (x >> 11) as f64 / (1u64 << 53) as f64
    })
}

/* ---------- Base-N: signed integers ---------- */
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Base {
    Dec,
    Hex,
    Bin,
    Oct,
}
impl Base {
    pub fn radix(self) -> u32 {
        match self {
            Base::Dec => 10,
            Base::Hex => 16,
            Base::Bin => 2,
            Base::Oct => 8,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Base::Dec => "[Dec]",
            Base::Hex => "[Hex]",
            Base::Bin => "[Bin]",
            Base::Oct => "[Oct]",
        }
    }
    pub fn check(self, v: i64) -> Res<i64> {
        let m = 1i64 << 31;
        if v >= m || v < -m { Err(Err::Math) } else { Ok(v) }
    }
    fn wrap(self, v: i64) -> i64 {
        let m = 1i64 << 32;
        let v = v.rem_euclid(m);
        if v >= m / 2 { v - m } else { v }
    }
    pub fn format(self, v: i64) -> String {
        let u = v.rem_euclid(1i64 << 32);
        match self {
            Base::Dec => v.to_string(),
            Base::Hex => format!("{u:08X}"),
            Base::Oct => format!("{u:011o}"),
            Base::Bin => format!("{u:032b}").as_bytes().chunks(16).map(|h| h.chunks(4).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n"),
        }
    }
}
pub fn evaluate_base(n: &[Node], base: Base, ans: i64) -> Res<i64> {
    let mut p = B { n, i: 0, base, ans };
    let v = p.or()?;
    if p.i != n.len() { Err(Err::Syntax) } else { Ok(v) }
}
struct B<'n> {
    n: &'n [Node],
    i: usize,
    base: Base,
    ans: i64,
}
impl B<'_> {
    fn eat(&mut self, s: &str) -> bool {
        let hit = self.n.get(self.i).is_some_and(|n| n.is(s));
        self.i += hit as usize;
        hit
    }
    fn or(&mut self) -> Res<i64> {
        let mut v = self.and()?;
        loop {
            v = if self.eat("or") { v | self.and()? } else if self.eat("xor") { v ^ self.and()? } else if self.eat("xnor") { !(v ^ self.and()?) } else { return Ok(v) };
        }
    }
    fn and(&mut self) -> Res<i64> {
        let mut v = self.sum()?;
        while self.eat("and") {
            v &= self.sum()?;
        }
        Ok(v)
    }
    fn sum(&mut self) -> Res<i64> {
        let mut v = self.prod()?;
        loop {
            v = if self.eat("+") { v + self.prod()? } else if self.eat("−") { v - self.prod()? } else { return Ok(v) };
            self.base.check(v)?;
        }
    }
    fn prod(&mut self) -> Res<i64> {
        let mut v = self.unary()?;
        loop {
            v = if self.eat("×") { v * self.unary()? } else if self.eat("÷") {
                let d = self.unary()?;
                v.checked_div(d).ok_or(Err::Math)?
            } else {
                return Ok(v);
            };
            self.base.check(v)?;
        }
    }
    fn unary(&mut self) -> Res<i64> {
        if self.eat("neg") || self.eat("−") {
            let v = -self.unary()?;
            return self.base.check(v);
        }
        self.primary()
    }
    fn paren(&mut self) -> Res<i64> {
        let v = self.or()?;
        if self.eat(")") || self.i >= self.n.len() { Ok(v) } else { Err(Err::Syntax) }
    }
    fn primary(&mut self) -> Res<i64> {
        if self.eat("(") {
            return self.paren();
        }
        if self.eat("Not(") {
            return Ok(!self.paren()?);
        }
        if self.eat("Neg(") {
            return Ok(self.base.wrap(-self.paren()?));
        }
        if self.eat("Ans") {
            return Ok(self.ans);
        }
        let mut radix = self.base;
        for (t, b) in [("base:d", Base::Dec), ("base:h", Base::Hex), ("base:b", Base::Bin), ("base:o", Base::Oct)] {
            if self.eat(t) {
                radix = b;
                break;
            }
        }
        let mut s = String::new();
        while let Some(n) = self.n.get(self.i).filter(|n| n.is_digit() || n.text().starts_with("hex:")) {
            s.push(n.text().chars().last().unwrap());
            self.i += 1;
        }
        if s.is_empty() || s.chars().any(|c| !c.is_digit(radix.radix())) {
            return Err(Err::Syntax);
        }
        let mut v = i64::from_str_radix(&s, radix.radix()).map_err(|_| Err::Math)?;
        if radix != Base::Dec {
            if v >= 1i64 << 32 {
                return Err(Err::Math);
            }
            v = radix.wrap(v);
        }
        self.base.check(v)
    }
}
