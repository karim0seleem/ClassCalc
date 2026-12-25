//! The expression editor, and results as a small "rich text" tree that the
//! window draws in natural textbook form.
use crate::data;
use crate::engine::*;
use crate::num::*;

/// What to draw on the LCD
#[derive(Debug, Clone, PartialEq)]
pub enum Rich {
    Text(String),
    Row(Vec<Rich>),
    Frac(Box<Rich>, Box<Rich>),
    /// index, body
    Root(Option<Box<Rich>>, Box<Rich>),
    Sup(Box<Rich>),
    Sub(Box<Rich>),
    Small(Box<Rich>),
    /// symbol, upper, lower
    Big(&'static str, Box<Rich>, Box<Rich>),
    Bars(Box<Rich>),
    Matrix(Vec<Vec<Rich>>),
    Cursor { overwrite: bool },
    Empty,
}
use Rich::*;
pub fn text(s: impl Into<String>) -> Rich {
    Text(s.into())
}
fn b(r: Rich) -> Box<Rich> {
    Box::new(r)
}
impl Rich {
    /// Plain text, used by tests and accessibility
    pub fn plain(&self) -> String {
        match self {
            Text(s) => s.clone(),
            Row(v) => v.iter().map(Rich::plain).collect(),
            Frac(a, b) => format!("{}/{}", a.plain(), b.plain()),
            Root(i, x) => format!("{}√{}", i.as_ref().map_or(String::new(), |i| i.plain()), x.plain()),
            Sup(x) => format!("^{}", x.plain()),
            Sub(x) => format!("_{}", x.plain()),
            Small(x) => x.plain(),
            Big(s, hi, lo) => format!("{s}[{},{}]", lo.plain(), hi.plain()),
            Bars(x) => format!("|{}|", x.plain()),
            Matrix(m) => format!("[{}]", m.iter().map(|r| r.iter().map(Rich::plain).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";")),
            Cursor { .. } | Empty => String::new(),
        }
    }
}

/* ---------- editor ---------- */
/// Position: the (node, slot) pairs leading to a list, and an index in that list
pub type Path = Vec<(usize, usize)>;
#[derive(Debug, Clone, Default)]
pub struct Editor {
    pub root: Vec<Node>,
    pub path: Path,
    pub i: usize,
    pub overwrite: bool,
    /// the cursor is not drawn
    pub idle: bool,
    undo: Option<(Vec<Node>, Path, usize)>,
}
impl Editor {
    pub fn with(nodes: &[Node]) -> Editor {
        Editor { root: nodes.to_vec(), i: nodes.len(), ..Default::default() }
    }
    pub fn clear(&mut self) {
        self.remember();
        let undo = self.undo.take();
        *self = Editor { undo, ..Default::default() };
    }
    pub fn is_empty(&self) -> bool {
        self.root.is_empty()
    }
    fn remember(&mut self) {
        self.undo = Some((self.root.clone(), self.path.clone(), self.i));
    }
    /// Swap with the state before the last edit (pressing it twice redoes)
    pub fn undo(&mut self) {
        if let Some((r, p, i)) = self.undo.take() {
            self.remember();
            (self.root, self.path, self.i) = (r, p, i);
        }
    }
    fn list(&mut self) -> &mut Vec<Node> {
        let mut l = &mut self.root;
        for (n, s) in &self.path {
            match &mut l[*n] {
                Node::F(_, slots) => l = &mut slots[*s],
                Node::T(_) => unreachable!("cursor path points at a plain token"),
            }
        }
        l
    }
    pub fn insert(&mut self, t: &str) {
        self.remember();
        let i = self.i;
        let over = self.overwrite;
        let l = self.list();
        if over && i < l.len() {
            l[i] = tok(t);
        } else {
            l.insert(i, tok(t));
        }
        // the cursor waits where the base goes
        self.i += !(["²", "³", "⁻¹"].contains(&t) && no_base(&self.list()[..], i)) as usize;
    }
    /// Insert a template. `take` moves the number or bracket before the cursor into the first slot.
    pub fn template(&mut self, k: Kind, take: bool) {
        self.remember();
        let mut slots = vec![vec![]; k.slots()];
        let mut j = self.i;
        let end = self.i;
        let l = self.list();
        if take && j > 0 {
            if l[j - 1].is(")") {
                let mut depth = 0;
                while j > 0 {
                    j -= 1;
                    if l[j].is(")") {
                        depth += 1;
                    } else if l[j].text().ends_with('(') {
                        depth -= 1;
                    }
                    if depth == 0 {
                        break;
                    }
                }
            } else if matches!(&l[j - 1], Node::F(k, _) if *k != Kind::Pow) {
                j -= 1;
            } else {
                while j > 0 && (l[j - 1].is_digit() || l[j - 1].is(".") || VARS.contains(&l[j - 1].text()) || ["π", "e", "i", "Ans"].contains(&l[j - 1].text())) {
                    j -= 1;
                }
            }
            slots[0] = l.drain(j..end).collect();
        }
        let slot = (take && !slots[0].is_empty()) as usize;
        l.insert(j, Node::F(k, slots));
        if k == Kind::Pow && no_base(l, j) {
            return; // the cursor waits where the base goes
        }
        self.path.push((j, slot));
        self.i = 0;
    }
    /// Every cursor position in reading order
    fn positions(&self) -> Vec<(Path, usize)> {
        fn walk(l: &[Node], path: &mut Path, out: &mut Vec<(Path, usize)>) {
            for i in 0..=l.len() {
                out.push((path.clone(), i));
                if let Some(Node::F(k, slots)) = l.get(i) {
                    for s in slot_order(*k) {
                        path.push((i, *s));
                        walk(&slots[*s], path, out);
                        path.pop();
                    }
                }
            }
        }
        let mut out = vec![];
        walk(&self.root, &mut vec![], &mut out);
        out
    }
    pub fn step(&mut self, forward: bool) {
        let p = self.positions();
        let k = p.iter().position(|(q, i)| *q == self.path && *i == self.i).unwrap_or(0);
        let k = (k + if forward { 1 } else { p.len() - 1 }) % p.len();
        (self.path, self.i) = p[k].clone();
    }
    /// A closing bracket or comma in one-line notation, where templates look like functions.
    /// Returns true when it only moves the cursor.
    pub fn close(&mut self, t: &str) -> bool {
        let (path, start) = (self.path.clone(), self.i);
        loop {
            let i = self.i;
            let open = self.list()[..i].iter().fold(0, |d, n| if n.is(")") { d - 1 } else { d + n.text().ends_with('(') as i32 });
            let up = self.path.last().copied();
            let Some((n, slot)) = up.filter(|_| open <= 0) else {
                (self.path, self.i) = (path, start);
                return false;
            };
            self.path.pop();
            let (k, slots) = match &self.list()[n] { Node::F(k, s) => (*k, s.len()), _ => return false };
            self.i = n + 1;
            if matches!(k, Kind::Frac | Kind::Mixed) {
                continue;
            }
            if t == "," && slot + 1 < slots {
                self.path.push((n, slot + 1));
                self.i = 0;
            } else if t == "," {
                (self.path, self.i) = (path, start);
                return false;
            }
            return true;
        }
    }
    /// Is there anything after the cursor here?
    pub fn followed(&mut self) -> bool {
        let i = self.i;
        i < self.list().len()
    }
    /// In one-line notation a fraction ends at the next sign, and a second ⌟ makes it a mixed one
    pub fn line_sign(&mut self, a: &str) -> bool {
        while let Some((n, slot)) = self.path.last().copied() {
            let i = self.i;
            if self.list()[..i].iter().any(|n| n.text().ends_with('(')) {
                return false;
            }
            let path = self.path.clone();
            self.path.pop();
            let Node::F(k, s) = &mut self.list()[n] else { return false };
            if a == "frac" {
                if *k == Kind::Frac && slot == 1 && i == s[1].len() {
                    self.path = path[..path.len() - 1].to_vec();
                    self.remember();
                    if let Node::F(k, s) = &mut self.list()[n] {
                        *k = Kind::Mixed;
                        s.push(vec![]);
                    }
                    (self.path, self.i) = (path, 0);
                    self.path.last_mut().unwrap().1 = 2;
                    return true;
                }
                self.path = path;
                return false;
            }
            if !matches!(k, Kind::Frac | Kind::Mixed) || slot == 0 || s[slot].is_empty() {
                self.path = path;
                return false;
            }
            self.i = n + 1;
        }
        false
    }
    pub fn go(&mut self, end: bool) {
        self.path.clear();
        self.i = if end { self.root.len() } else { 0 };
    }
    fn node_at(&self, path: &[(usize, usize)], n: usize) -> &Node {
        let mut l = &self.root;
        for (n, s) in path {
            if let Node::F(_, slots) = &l[*n] {
                l = &slots[*s];
            }
        }
        &l[n]
    }
    /// Up/down inside fractions and between the limits of ∫ and Σ
    pub fn vertical(&mut self, down: bool) -> bool {
        for depth in (0..self.path.len()).rev() {
            let (n, slot) = self.path[depth];
            let Node::F(k, slots) = self.node_at(&self.path[..depth], n) else { continue };
            let order: &[usize] = match k {
                Kind::Frac => &[0, 1],
                Kind::Mixed => &[1, 2],
                Kind::Int | Kind::Sum => {
                    // up goes to the upper limit and down to the lower one
                    let to = if down { 1 } else { 2 };
                    if slot == to {
                        continue;
                    }
                    self.i = slots[to].len();
                    self.path.truncate(depth);
                    self.path.push((n, to));
                    return true;
                }
                _ => continue,
            };
            let Some(k) = order.iter().position(|x| *x == slot) else { continue };
            let to = if down { order.get(k + 1) } else { k.checked_sub(1).map(|k| &order[k]) };
            if let Some(&to) = to {
                self.i = self.i.min(slots[to].len());
                self.path.truncate(depth);
                self.path.push((n, to));
                return true;
            }
        }
        false
    }
    pub fn delete(&mut self) {
        self.remember();
        if self.i == 0 {
            if self.path.is_empty() {
                if !self.root.is_empty() {
                    self.root.remove(0);
                }
            } else {
                self.unwrap_parent();
            }
            return;
        }
        let i = self.i - 1;
        let l = self.list();
        if let Node::F(_, slots) = &l[i] {
            let last = slots.len() - 1;
            let (len, empty) = (slots[last].len(), slots.iter().all(Vec::is_empty));
            if empty {
                l.remove(i);
                self.i = i;
            } else {
                self.path.push((i, last));
                self.i = len;
            }
        } else {
            l.remove(i);
            self.i = i;
        }
    }
    /// Remove the template around the cursor but keep what was typed inside it
    fn unwrap_parent(&mut self) {
        let (n, slot) = self.path.pop().unwrap();
        let l = self.list();
        if let Node::F(_, slots) = l.remove(n) {
            let before: usize = slots[..slot].iter().map(Vec::len).sum();
            let inner: Vec<Node> = slots.into_iter().flatten().collect();
            l.splice(n..n, inner);
            self.i = n + before;
        }
    }
}
fn slot_order(k: Kind) -> &'static [usize] {
    match k.slots() {
        1 => &[0],
        2 => &[0, 1],
        _ => &[0, 1, 2],
    }
}

/* ---------- expressions ---------- */
/// The letters of base 16 are bold
pub fn hex_digits(s: &str) -> String {
    s.chars().map(|c| if ('A'..='F').contains(&c) { char::from_u32(0xe011 + c as u32 - 'A' as u32).unwrap() } else { c }).collect()
}
pub fn token(t: &str) -> Rich {
    let plain = |s: &str| text(s);
    if let Some((k, v)) = t.split_once(':').filter(|(k, _)| !k.is_empty()) {
        return match k {
            "const" => text(char::from_u32(0xe200 + v.parse::<u32>().unwrap_or(0)).unwrap().to_string()),
            "hex" => text(hex_digits(v)),
            "sym" => plain(data::bold(v)),
            "conv" => plain(&data::conversions()[v.parse::<usize>().unwrap_or(0)].label),
            "est" => plain(match v { "x" => "ⅹ̂", "x2" => "ⅹ̂₂", "y" => "ŷ", _ => "▶t" }),
            _ => plain(&v.replace('x', "ⅹ")),
        };
    }
    match t {
        "neg" => plain("-"),
        "e" => plain("ℯ"),
        "i" => plain("ⅈ"),
        "y" => plain("𝑦"),
        "nPr" => plain("℗"),
        "nCr" => plain("℃"),
        "E" => plain("\u{e006}"),
        "⁻¹" => Sup(b(plain("-1"))),
        "▸a+bi" => plain("▸a+bⅈ"),
        // the calculator shows a small square until = is pressed
        "°" => plain("▫"),
        "º" => plain("\u{e008}"),
        "²" => Sup(b(plain("2"))),
        "³" => Sup(b(plain("3"))),
        // names of statistics are written with the upright x
        _ if t.len() > 1 && t.contains('x') => plain(&t.replace('x', "ⅹ")),
        _ => plain(t),
    }
}
/// `ed` draws the cursor; `line` uses one-line notation instead of textbook form
pub fn expression(nodes: &[Node], ed: Option<&Editor>, line: bool) -> Rich {
    list(nodes, &mut vec![], ed, line)
}
/// Is there nothing before place i that can be raised to a power?
pub fn no_base(nodes: &[Node], i: usize) -> bool {
    match i.checked_sub(1).map(|j| &nodes[j]) {
        None => true,
        Some(Node::F(..)) => false,
        Some(Node::T(t)) => ["+", "−", "×", "÷", "neg", ",", "=", ":", "nPr", "nCr", "∠", "•"].contains(&t.as_str()) || t.ends_with('('),
    }
}
fn list(nodes: &[Node], path: &mut Path, ed: Option<&Editor>, line: bool) -> Rich {
    let (depth, at) = (path.len(), path.clone());
    let here = ed.filter(|e| e.path == *path && !e.idle);
    let mut out = vec![];
    for i in 0..=nodes.len() {
        // a power that has nothing under it yet
        let lone = !line && nodes.get(i).is_some_and(|n| matches!(n, Node::F(Kind::Pow, _)) || ["²", "³", "⁻¹"].iter().any(|t| n.is(t))) && no_base(nodes, i);
        if let Some(e) = here.filter(|e| e.i == i) {
            out.push(Cursor { overwrite: e.overwrite });
        }
        if lone {
            out.push(Empty);
        }
        match nodes.get(i) {
            // powers are single letters in one-line notation
            Some(Node::T(t)) if line && ["²", "³"].contains(&t.as_str()) => out.push(text(t.clone())),
            Some(Node::T(t)) => out.push(token(t)),
            Some(Node::F(k, s)) => {
                let mut sub = |j: usize| {
                    path.push((i, j));
                    let r = list(&s[j], path, ed, line);
                    path.pop();
                    r
                };
                let open = ed.is_some_and(|e| e.path.len() > depth && e.path[..depth] == at[..] && e.path[depth].0 == i);
                out.push(template(*k, &mut sub, line, open));
            }
            None => {}
        }
    }
    if nodes.is_empty() && !path.is_empty() {
        out.push(Empty);
    }
    Row(out)
}
fn template(k: Kind, s: &mut dyn FnMut(usize) -> Rich, line: bool, open: bool) -> Rich {
    let t = text;
    if line {
        let name = match k {
            Kind::Frac => return Row(vec![s(0), t("⌟"), s(1)]),
            Kind::Mixed => return Row(vec![s(0), t("⌟"), s(1), t("⌟"), s(2)]),
            Kind::Root => return Row(vec![s(0), t("ˣ√("), s(1), t(if open { "" } else { ")" })]),
            Kind::Sqrt => "√(",
            Kind::Cbrt => "³√(",
            Kind::Pow => "^(",
            Kind::LogB => "log(",
            Kind::Pow10 => "10^(",
            Kind::EPow => "e^(",
            Kind::Abs => "Abs(",
            Kind::Int => "∫(",
            Kind::Deriv => "d/dx(",
            Kind::Sum => "Σ(",
        };
        let mut v = vec![t(name)];
        for j in 0..k.slots() {
            if j > 0 {
                v.push(t(","));
            }
            v.push(s(j));
        }
        // it is closed when the line goes on after it
        if !open {
            v.push(t(")"));
        }
        return Row(v);
    }
    match k {
        Kind::Frac => Frac(b(s(0)), b(s(1))),
        Kind::Mixed => Row(vec![t("\u{200a}"), s(0), Frac(b(s(1)), b(s(2)))]),
        Kind::Sqrt => Root(None, b(s(0))),
        Kind::Cbrt => Root(Some(b(t("3"))), b(s(0))),
        Kind::Root => Root(Some(b(s(0))), b(s(1))),
        Kind::Pow => Sup(b(s(0))),
        Kind::LogB => Row(vec![t("log"), Sub(b(s(0))), t("("), s(1), t(")")]),
        Kind::Pow10 => Row(vec![t("⑩"), Sup(b(s(0)))]),
        Kind::EPow => Row(vec![t("ℯ"), Sup(b(s(0)))]),
        Kind::Abs => Bars(b(s(0))),
        Kind::Int => Row(vec![Big("∫", b(s(2)), b(s(1))), s(0), t("dx")]),
        Kind::Sum => Row(vec![Big("Σ", b(s(2)), b(Row(vec![t("x="), s(1)]))), t("("), s(0), t(")")]),
        Kind::Deriv => Row(vec![Frac(b(t("d")), b(t("dx"))), t("("), s(0), t(")"), Big("|", b(Empty), b(Row(vec![t("x="), s(1)])))]),
    }
}

/* ---------- results ---------- */
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fmt {
    Norm1,
    Norm2,
    Fix(usize),
    Sci(usize),
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// textbook input / exact output
    pub math_in: bool,
    pub exact_out: bool,
    pub angle: Angle,
    pub fmt: Fmt,
    pub eng_symbol: bool,
    pub mixed: bool,
    pub polar: bool,
    pub comma: bool,
    pub separator: bool,
    pub stat_freq: bool,
    pub eq_complex: bool,
    pub table_g: bool,
    pub auto_calc: bool,
    pub show_formula: bool,
    pub arabic: bool,
    pub small_font: bool,
    pub contrast: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { math_in: true, exact_out: true, angle: Angle::Deg, fmt: Fmt::Norm1, eng_symbol: false, mixed: false, polar: false, comma: false, separator: false,
            stat_freq: false, eq_complex: true, table_g: true, auto_calc: true, show_formula: true, arabic: true, small_font: false, contrast: 3 }
    }
}
impl Settings {
    fn flags(&mut self) -> [&mut bool; 13] {
        [&mut self.math_in, &mut self.exact_out, &mut self.eng_symbol, &mut self.mixed, &mut self.polar, &mut self.comma, &mut self.separator, &mut self.stat_freq,
            &mut self.eq_complex, &mut self.table_g, &mut self.auto_calc, &mut self.show_formula, &mut self.small_font]
    }
    /// One line of numbers, for the settings file
    pub fn to_text(mut self) -> String {
        let (f, n) = match self.fmt { Fmt::Norm1 => (0, 0), Fmt::Norm2 => (1, 0), Fmt::Fix(n) => (2, n), Fmt::Sci(n) => (3, n) };
        let mut v = vec![2, self.angle as usize, f, n, self.contrast as usize, self.arabic as usize];
        v.extend(self.flags().map(|b| *b as usize));
        v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")
    }
    pub fn from_text(s: &str) -> Settings {
        let v: Vec<usize> = s.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        let mut out = Settings::default();
        if v.len() != 19 || v[0] != 2 {
            return out;
        }
        out.angle = [Angle::Deg, Angle::Rad, Angle::Gra][v[1].min(2)];
        out.fmt = match v[2] { 1 => Fmt::Norm2, 2 => Fmt::Fix(v[3].min(9)), 3 => Fmt::Sci(v[3].clamp(1, 10)), _ => Fmt::Norm1 };
        out.contrast = v[4].clamp(1, 5) as u8;
        out.arabic = v[5] == 1;
        for (b, x) in out.flags().into_iter().zip(&v[6..]) {
            *b = *x == 1;
        }
        out
    }
}
/// How the shown result has been switched with S⇔D, ENG, °'" and FACT
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct View {
    pub decimal: bool,
    pub eng: Option<i32>,
    pub dms: bool,
    pub factor: bool,
}

fn trim(s: &str) -> String {
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() }
}
fn sci_parts(v: f64, digits: usize) -> (String, i32) {
    let s = format!("{v:.*e}", digits - 1);
    let (m, e) = s.split_once('e').unwrap();
    (m.to_string(), e.parse().unwrap())
}
/// Ten significant digits, without an exponent
fn plain10(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let e = sci_parts(v, 10).1;
    trim(&format!("{v:.*}", (9 - e).max(0) as usize))
}
fn punctuate(s: &str, set: &Settings) -> String {
    let (i, f) = s.split_once('.').map_or((s, None), |(i, f)| (i, Some(f)));
    let (sign, digits) = i.strip_prefix('-').map_or(("", i), |d| ("-", d));
    let mut out = String::from(sign);
    for (k, c) in digits.chars().enumerate() {
        if set.separator && k > 0 && (digits.len() - k) % 3 == 0 {
            out.push('\u{202f}');
        }
        out.push(c);
    }
    if let Some(f) = f {
        out.push(if set.comma { ',' } else { '.' });
        out += f;
    }
    out
}
fn sci(m: &str, e: i32, set: &Settings) -> Rich {
    let raised: String = e.to_string().chars().map(|c| match c { '-' => '⁻', '1' => '¹', '2' => '²', '3' => '³', c => char::from_u32('⁰' as u32 + c as u32 - '0' as u32).unwrap() }).collect();
    text(format!("{}⏨{raised}", punctuate(m, set)))
}
pub fn eng_exponent(v: f64) -> i32 {
    if v == 0.0 { 0 } else { sci_parts(v, 10).1.div_euclid(3) * 3 }
}
fn decimal(v: f64, set: &Settings, eng: Option<i32>) -> Rich {
    let v = if v == 0.0 { 0.0 } else { v };
    if let (Some(e), true) = (eng, v != 0.0) {
        return sci(&plain10(v / 10f64.powi(e)), e, set);
    }
    if set.eng_symbol && v != 0.0 {
        let e = eng_exponent(v);
        if let Some(s) = data::ENG.iter().find(|x| x.1 == e) {
            return text(punctuate(&plain10(v / 10f64.powi(e)), set) + data::bold(s.0));
        }
    }
    let exp = if v == 0.0 { 0 } else { sci_parts(v, 10).1 };
    let auto_sci = || { let (m, e) = sci_parts(v, 10); sci(&trim(&m), e, set) };
    match set.fmt {
        Fmt::Sci(n) => { let (m, e) = sci_parts(v, n); sci(&m, e, set) }
        _ if exp >= 10 => auto_sci(),
        Fmt::Fix(n) => text(punctuate(&format!("{v:.n$}"), set)),
        f if v != 0.0 && exp < if f == Fmt::Norm1 { -2 } else { -9 } => auto_sci(),
        _ => text(punctuate(&plain10(v), set)),
    }
}
/// Fraction, surd or π form, or None when the calculator would show a decimal
fn exact(x: &Num, set: &Settings) -> Option<Rich> {
    let e = x.e.as_ref().filter(|e| !e.is_empty() && e.len() <= 2)?;
    let int = |n: i128| text(n.to_string());
    if x.is_rational() {
        let (n, d) = (e[0].n, e[0].d);
        if d == 1 {
            return None;
        }
        let a = n.abs();
        let whole = if set.mixed && a > d { a / d } else { 0 };
        let rest = a - whole * d;
        let len = |n: i128| n.to_string().len();
        if len(rest) + len(d) + if whole > 0 { len(whole) + 1 } else { 0 } > 9 {
            return None;
        }
        let mut out = vec![];
        if n < 0 {
            out.push(text("-"));
        }
        if whole > 0 {
            out.push(int(whole));
        }
        if set.math_in {
            out.push(Frac(b(int(rest)), b(int(d))));
        } else {
            out.push(text(format!("{}{rest}⌟{d}", if whole > 0 { "⌟" } else { "" })));
        }
        return Some(Row(out));
    }
    if !set.math_in {
        return None;
    }
    let lcm = e.iter().fold(1i128, |l, t| l / gcd(l, t.d) * t.d);
    let mut p: Vec<(i128, u64, i32)> = e.iter().map(|t| (t.n * (lcm / t.d), t.r, t.p)).collect();
    if lcm >= 100 || p.iter().any(|t| t.0.abs() >= if t.2 != 0 { 1_000_000 } else { 100 } || t.1 >= 1000 || !(0..=1).contains(&t.2)) || (p.len() > 1 && p.iter().any(|t| t.2 != 0)) {
        return None;
    }
    // the rational part goes first
    p.sort_by_key(|t| (t.1 > 1 || t.2 != 0, std::cmp::Reverse(t.1)));
    let piece = |t: &(i128, u64, i32), out: &mut Vec<Rich>| {
        if t.0.abs() != 1 || (t.1 == 1 && t.2 == 0) {
            out.push(int(t.0.abs()));
        }
        if t.1 > 1 {
            out.push(Root(None, b(text(t.1.to_string()))));
        }
        if t.2 == 1 {
            out.push(text("π"));
        }
    };
    let (mut lead, mut body) = (vec![], vec![]);
    if let ([(n, 1, 1)], true) = (&p[..], lcm > 1) {
        if *n < 0 {
            lead.push(text("-"));
        }
        lead.extend([Frac(b(int(n.abs())), b(int(lcm))), text("π")]);
        return Some(Row(lead));
    }
    if p[0].0 < 0 {
        if p.len() == 1 { lead.push(text("-")) } else { body.push(text("-")) }
    }
    piece(&p[0], &mut body);
    if let Some(t) = p.get(1) {
        body.push(text(if t.0 < 0 { "−" } else { "+" }));
        piece(t, &mut body);
    }
    if lcm == 1 { lead.extend(body) } else { lead.push(Frac(b(Row(body)), b(int(lcm)))) }
    Some(Row(lead))
}
pub fn real(x: &Num, set: &Settings, view: View) -> Rich {
    if view.dms {
        let total = (x.v.abs() * 360000.0).round(); // hundredths of a second
        let (d, m, s) = ((total / 360000.0).floor(), (total / 6000.0).floor() % 60.0, (total % 6000.0) / 100.0);
        return text(format!("{}{d}°{m}'{s}\"", if x.v < 0.0 { "-" } else { "" }));
    }
    if view.factor {
        if let Some(f) = prime_factors(x.v) {
            let mut out = vec![];
            for (i, (p, k)) in f.iter().enumerate() {
                out.push(text(format!("{}{p}", if i > 0 { "×" } else { "" })));
                if *k > 1 {
                    out.push(Sup(b(text(k.to_string()))));
                }
            }
            return Row(out);
        }
    }
    if set.exact_out && !view.decimal && view.eng.is_none() {
        if let Some(r) = exact(x, set) {
            return r;
        }
    }
    decimal(x.v, set, view.eng)
}
/// A result written on one line, as in 1⌟3 and √(2)
pub fn one_line(r: &Rich) -> String {
    match r {
        Row(v) => v.iter().map(one_line).collect(),
        Frac(a, b) => {
            let a = one_line(a);
            if a.contains(['+', '−']) || a.trim_start_matches('-').contains('-') { format!("({a})⌟{}", one_line(b)) } else { format!("{a}⌟{}", one_line(b)) }
        }
        Root(None, x) => format!("√({})", one_line(x)),
        r => r.plain(),
    }
}
/// Any value; `polar` shows complex numbers as r∠θ
pub fn value(x: &Val, set: &Settings, view: View, polar: bool) -> Rich {
    match x {
        Val::R(n) => real(n, set, view),
        Val::V(v) => value(&Val::M(vec![v.clone()]), set, view, polar),
        Val::M(m) => Matrix(m.iter().map(|r| r.iter().map(|n| real(n, set, view)).collect()).collect()),
        Val::C(re, im) => {
            if polar {
                if let (Ok(Val::R(r)), Ok(a)) = (absolute(x.clone()), argument(x.clone(), set.angle)) {
                    return Row(vec![real(&r, set, view), text("∠"), real(&a, set, view)]);
                }
            }
            let mut out = vec![];
            if !re.is_zero() {
                out.push(real(re, set, view));
            }
            if im.v < 0.0 {
                out.push(text(if re.is_zero() { "-" } else { "−" }));
            } else if !re.is_zero() {
                out.push(text("+"));
            }
            if im.v.abs() != 1.0 {
                out.push(real(&im.abs(), set, view));
            }
            out.push(text("ⅈ"));
            Row(out)
        }
    }
}
/// A root of an equation: a complex one is written over one line, (-1+√3ⅈ)/2
pub fn root(x: &Val, set: &Settings, view: View) -> Rich {
    if let (Val::C(re, im), true) = (x, set.exact_out && set.math_in && !view.decimal) {
        let lcm = [re, im].iter().filter_map(|n| n.e.as_ref()).flatten().fold(1i128, |l, t| l / gcd(l, t.d) * t.d);
        if lcm > 1 && lcm < 100 && re.e.is_some() && im.e.is_some() && !re.is_zero() {
            let d = Num::int(lcm as i64);
            if let (Ok(a), Ok(b1)) = (re.mul(&d), im.mul(&d)) {
                return Frac(b(value(&Val::C(a, b1), set, view, false)), b(text(lcm.to_string())));
            }
        }
    }
    value(x, set, view, set.polar)
}
/// Number for a table cell: six signs, where ×10 counts for two. What does not fit is cut off, not rounded.
/// Equations write the sign apart, so there it does not count.
pub fn short(v: f64, sign_apart: bool) -> String {
    let sign = if v < 0.0 { "-" } else { "" };
    let room = if sign_apart { 6 } else { 6 - sign.len() };
    let v = v.abs();
    let (m, e) = sci_parts(v, 10);
    let plain = plain10(v);
    let s = if v == 0.0 || (e >= -2 && plain.split('.').next().unwrap().len() <= room) {
        cut(&plain, room)
    } else {
        cut(&sci(&m, e, &Settings::default()).plain(), room)
    };
    format!("{sign}{s}")
}
/// The first signs of a number that fit in `room`; the power of ten stays whole
pub fn cut(s: &str, room: usize) -> String {
    let (m, e) = s.split_once('⏨').map_or((s, None), |(m, e)| (m, Some(e)));
    let room = e.map_or(room, |e| room.saturating_sub(2 + e.trim_start_matches('⁻').chars().count()));
    let whole = m.chars().count() <= room;
    let m = if whole { m.to_string() } else { trim(&m.chars().take(room).collect::<String>()) };
    e.map_or(m.clone(), |e| format!("{m}⏨{e}"))
}
/// A number as it would be typed, with E for ×10ˣ
pub fn typed(v: f64) -> String {
    let (m, e) = sci_parts(v, 10);
    if v == 0.0 || (-2..10).contains(&e) { plain10(v) } else { format!("{}E{e}", trim(&m)) }
}
