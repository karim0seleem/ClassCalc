//! Draws every screen of the calculator on the LCD dots.
use crate::font::*;
use classcalc_core::calc::{menu_key, Calc, Frame, GridRow, Look, Place};
use classcalc_core::display::Rich;
use Face::*;

pub const W: i32 = 192;
/// The strip of small signs above the main area
pub const STRIP: i32 = 9;
pub const H: i32 = STRIP + 63;
/// Right edge of the last letter cell; its last column is empty
const R: i32 = W + 1;
/// Baselines of the four lines of a menu
const LINES: [i32; 4] = [STRIP + 11, STRIP + 27, STRIP + 43, STRIP + 59];
/// Baseline of a result
const B: i32 = STRIP + 60;

/* ---------- formulas ---------- */
pub fn text(s: &str, f: Face) -> Pic {
    let mut out = Pic { up: f.height(), ..Pic::default() };
    let mut low = false; // after "_" the rest is lowered
    // these have pictures of their own
    let s = &if s.contains('⏨') { s.replace("⏨⁻", "\u{e007}") } else { s.replace("⁻¹", "\u{e001}").replace("ⅹ\u{304}", "\u{e002}").replace("y\u{304}", "\u{e003}").replace('ȳ', "\u{e003}").replace("ⅹ\u{302}", "\u{e004}").replace('ŷ', "\u{e005}") };
    // the smaller letters have no pictures for some of them
    let mut plain = String::new();
    for ch in s.chars() {
        match ch {
            '\u{e001}' if glyph(f, ch).is_none() => plain.push_str("⁻¹"),
            '\u{e007}' if glyph(f, ch).is_none() => plain.push_str("⏨⁻"),
            '\u{e006}' if glyph(f, ch).is_none() => plain.push('⏨'),
            '\u{e008}' if glyph(f, ch).is_none() => plain.push('°'),
            '\u{e011}'..='\u{e016}' if glyph(f, ch).is_none() => plain.push(char::from(b'A' + (ch as u32 - 0xe011) as u8)),
            _ => plain.push(ch),
        }
    }
    let mut c = plain.chars();
    let small = if f == Large { Small } else { Tiny };
    let mut exponent = false;
    let mut put = |out: &mut Pic, c: char, f: Face, y: i32| {
        let g = glyph(f, c);
        assert!(g.is_some() || !cfg!(test), "no {f:?} dots for {c:?}");
        let w = g.map_or(0, |g| g.w);
        // the small ×10 of a result, the digits of its exponent and the sign of degrees have their own widths
        let step = match c { '⏨' | '\u{e007}' if f != Large => 12, '⏨' | '\u{e007}' => 22, '\u{e006}' => 22, _ if ('\u{e200}'..='\u{e2ff}').contains(&c) => if f == Large { w } else { g.map_or(0, |g| g.dots.iter().map(|d| d.0).max().unwrap_or(0) + 2) }, _ if exponent => 9, _ => f.advance() };
        let at = out.w + if matches!(c, '⏨' | '\u{e007}') { ((step - w) / 2).max(0) - (f == Large) as i32 } else if exponent { 0 } else { ((step - w) / 2).max(0) };
        exponent = f == Large && (exponent || matches!(c, '⏨' | '\u{e007}'));
        if let Some(g) = g {
            let end = out.w;
            out.add(g, at, y);
            out.w = end;
        }
        out.w += step;
    };
    let mut prev = ' ';
    while let Some(ch) = c.next() {
        const RAISED: [(char, char); 14] = [('⁰', '0'), ('¹', '1'), ('²', '2'), ('³', '3'), ('⁴', '4'), ('⁵', '5'), ('⁶', '6'), ('⁷', '7'), ('⁸', '8'), ('⁹', '9'), ('⁻', '-'), ('ˣ', 'x'), ('⁺', '+'), ('ᵇ', 'b')];
        if ch == '_' {
            low = true;
        } else if ch == '\u{200a}' {
            out.w += 2;
        } else if ch == '\u{202f}' {
            out.w += 4; // between groups of three digits
        } else if ch == ' ' {
            out.w += f.advance();
        } else if let Some(r) = RAISED.iter().find(|r| r.0 == ch && glyph(f, ch).is_none()) {
            put(&mut out, r.1, small, if f == Large { -6 } else { -3 });
        } else if ('₀'..='₉').contains(&ch) && glyph(f, ch).is_none() {
            put(&mut out, char::from(b'0' + (ch as u32 - '₀' as u32) as u8), small, if f == Large { 3 } else { 1 });
        } else if low {
            put(&mut out, ch, small, if f == Large { 3 } else { 1 });
        } else {
            // the x of a word such as Fix, max or xor stands upright
            let ch = if ch == 'x' && f == Large && (matches!(prev, 'a' | 'e' | 'i') || s.trim_start().starts_with("xor") || s.trim_start().starts_with("xnor")) { 'ⅹ' } else { ch };
            put(&mut out, ch, f, 0);
        }
        prev = ch;
    }
    if exponent {
        out.w += 2;
    }
    out
}
pub fn lay(r: &Rich, f: Face) -> Pic {
    let axis = f.axis();
    let small = if f == Large { Small } else { f };
    match r {
        Rich::Text(s) => Lcd::words(s, f),
        Rich::Row(v) => {
            let mut out = Pic { up: if v.is_empty() { 0 } else { f.height() }, ..Pic::default() };
            let mut prev = f.height();
            for (i, x) in v.iter().enumerate() {
                let mut p = around(v, i, f).unwrap_or_else(|| lay(x, f));
                // exponents climb with whatever they are attached to
                let y = if let Rich::Sup(_) = x { -(prev - 5) - p.down } else { 0 };
                // and the cursor grows with the bracket before it
                let after = |i: usize| v.get(i).filter(|r| matches!(r, Rich::Text(t) if t == ")")).and_then(|_| around(v, i, f));
                if let (Some(c), Some(q)) = (&mut p.cursor, i.checked_sub(1).and_then(|k| if matches!(v[k], Rich::Sup(_)) { k.checked_sub(1).and_then(after) } else { after(k) })) {
                    (c.1, c.2) = (1 - q.up, q.down + 1);
                }
                if let (Some(c), true) = (&mut p.cursor, i > 0 && matches!((x, &v[i - 1]), (Rich::Cursor { .. }, Rich::Sup(_)))) {
                    c.1 = 1 - out.up; // as tall as the exponent before it
                }
                if !matches!(x, Rich::Cursor { .. } | Rich::Sup(_)) {
                    prev = p.up.max(f.height());
                }
                let at = out.w;
                out.add(&p, at, y);
            }
            out
        }
        Rich::Frac(a, b) => {
            let (a, b) = (lay(a, f), lay(b, f));
            let big = f == Large;
            // room between the bar and the numbers
            let (gap, side) = if big { (3, 2) } else { (3, 2) };
            let w = a.w.max(b.w);
            let mut out = Pic::default();
            out.fill(0..w + 2 * side - 1, axis..axis + 1);
            // every line of large letters has a free row under it
            let low = |p: &Pic| p.down.max(big as i32);
            let (up, down) = (axis - 2 - low(&a), axis + gap - 1 + b.up);
            out.add(&a, side + (w - a.w) / 2, up);
            out.add(&b, side + (w - b.w) / 2, down);
            out.down = out.down.max(down + low(&b));
            out.w = w + 2 * side;
            out
        }
        Rich::Root(i, x) if f == Large => {
            let x = lay(x, f);
            let (top, bottom) = (-x.up.max(12) - 2, if x.down <= 1 { 1 } else { x.down + 1 });
            let mut out = Pic::default();
            let mut at = 0;
            if let Some(i) = i {
                let i = lay(i, Small);
                at = i.w;
                out.add(&i, 2, top + 4);
            }
            // the hook, from the bottom row up; then a stem with one step, and the roof
            const HOOK: [&[i32]; 9] = [&[5], &[5], &[5], &[4, 5], &[4, 5], &[4, 6], &[2, 4, 6], &[2, 3, 6], &[3, 6]];
            for (n, r) in HOOK.iter().enumerate() {
                for c in *r {
                    out.dots.push((at + c, bottom - n as i32));
                }
            }
            let step = (top + 1 + bottom - 9).div_euclid(2) + 1;
            out.fill(at + 6..at + 7, step..bottom - 8);
            out.fill(at + 7..at + 8, top..step);
            out.fill(at + 7..at + 11 + x.w, top..top + 1);
            out.add(&x, at + 10, 0);
            out.down = out.down.max(bottom);
            out.w = at + 14 + x.w;
            out
        }
        Rich::Root(i, x) => {
            let x = lay(x, f);
            let (up, down) = (x.up.max(f.height()), x.down);
            let mut out = Pic::default();
            let mut at = 0;
            if let Some(i) = i {
                let i = lay(i, Tiny);
                at = (i.w - 3).max(0);
                out.add(&i, 0, down - 6 - i.down);
            }
            // the hook at the bottom left, the stem and the roof
            const HOOK: [&str; 8] = ["###....", ".##....", ".##....", "..##...", "..##.#.", "..##.#.", "...##..", "...##.."];
            for (n, r) in HOOK.iter().enumerate() {
                out.dots.extend(r.bytes().enumerate().filter(|c| c.1 == b'#').map(|c| (at + c.0 as i32, down - 7 + n as i32)));
            }
            let top = -up - 1;
            out.fill(at + 5..at + 6, down - 3..down - 2);
            out.fill(at + 6..at + 7, top..down - 2);
            out.fill(at + 6..at + 9 + x.w, top..top + 1);
            out.add(&x, at + 8, 0);
            out.w = at + 10 + x.w;
            out
        }
        Rich::Sup(x) => {
            let mut p = lay(x, small);
            p.w += if f == Large { 2 } else { 0 };
            p
        }
        Rich::Sub(x) => {
            let p = lay(x, small);
            let mut out = Pic::default();
            out.add(&p, 0, if f == Large { 4 } else { 3 });
            out
        }
        Rich::Small(x) => lay(x, small),
        Rich::Big(s, hi, lo) => {
            let (hi, lo) = (lay(hi, Small), lay(lo, Small));
            let mut out = Pic { up: f.height(), ..Pic::default() };
            if *s == "|" {
                // the place where a derivative is taken
                out.fill(0..2, -11..11);
                out.add(&lo, 6, 8);
                return out;
            }
            if *s == "∫" {
                out.fill(5..8, -21..-20);
                out.fill(4..6, -20..-4);
                out.fill(7..9, -20..-19);
                out.fill(3..6, -4..-3);
                out.fill(3..5, -3..6);
                out.fill(0..2, 5..6);
                out.fill(1..4, 6..7);
                out.add(&hi, 11, -12 - hi.down);
                out.add(&lo, 11, 8);
                out.w = 13 + hi.w.max(lo.w);
                out.up += 1;
                return out;
            }
            let g = text("\u{e010}", Large);
            let w = g.w.max(hi.w).max(lo.w);
            out.add(&g, (w - g.w) / 2 - 1, 0);
            out.add(&hi, (w - hi.w) / 2, -13 - hi.down);
            out.add(&lo, (w - lo.w) / 2, 2 + lo.up);
            out.w = w + 1;
            out
        }
        Rich::Bars(x) => {
            let x = lay(x, f);
            let mut out = Pic::default();
            let (top, bottom) = (-x.up.max(f.height()) - 1, x.down.max(1) + 1);
            out.fill(1..3, top..bottom);
            out.add(&x, 6, 0);
            out.fill(x.w + 8..x.w + 10, top..bottom);
            out.w = x.w + 12;
            out
        }
        Rich::Matrix(m) => {
            let cells: Vec<Vec<Pic>> = m.iter().map(|r| r.iter().map(|c| lay(c, Small)).collect()).collect();
            let wide = |c: usize| cells.iter().map(|r| r[c].w).max().unwrap_or(0);
            let high: Vec<(i32, i32)> = cells.iter().map(|r| (r.iter().map(|c| c.up).max().unwrap_or(0), r.iter().map(|c| c.down).max().unwrap_or(0))).collect();
            let total: i32 = high.iter().map(|h| h.0 + h.1 + 2).sum();
            let mut out = Pic::default();
            let mut y = f.axis() - total / 2 + 1;
            let top = y - 1;
            let mut w = 0;
            for (r, h) in cells.iter().zip(high) {
                y += h.0;
                let mut x = 6;
                for (c, p) in r.iter().enumerate() {
                    out.add(p, x + wide(c) - p.w, y - 1);
                    x += wide(c) + 6;
                }
                w = x;
                y += h.1 + 2;
            }
            brackets(&mut out, 0, w, top, y - 1);
            out.w = w + 4;
            out
        }
        Rich::Cursor { overwrite } => Pic { cursor: Some((-1, 1 - f.height(), (f == Large) as i32, *overwrite)), ..Pic::default() },
        Rich::Empty => {
            let (w, h, low) = (f.advance() - 1, f.height(), (f == Large) as i32);
            let mut out = Pic::default();
            out.fill(0..w, 1 - h..2 - h);
            out.fill(0..w, low..low + 1);
            out.fill(0..1, 1 - h..low);
            out.fill(w - 1..w, 1 - h..low);
            out.w = w + 1;
            out
        }
    }
}
/// The same value with fractions written on one line
fn flat(r: &Rich) -> Rich {
    match r {
        Rich::Row(v) => Rich::Row(v.iter().map(flat).collect()),
        Rich::Frac(a, b) => Rich::Row(vec![flat(a), Rich::Text("⌟".into()), flat(b)]),
        r => r.clone(),
    }
}
/// A bracket in a row is as tall as what stands between it and the other one
fn around(v: &[Rich], i: usize, f: Face) -> Option<Pic> {
    let of = |r: &Rich| match r { Rich::Text(s) => s.ends_with('(') as i32 - (s == ")") as i32, _ => 0 };
    let side = of(&v[i]);
    if f != Large || side == 0 {
        return None;
    }
    let (mut depth, mut j) = (side, i as i32);
    while depth != 0 {
        j += side;
        let Some(r) = usize::try_from(j).ok().and_then(|j| v.get(j)) else { break };
        depth += of(r);
    }
    let inside = if side > 0 { i + 1..j as usize } else { (j + 1) as usize..i };
    let body = lay(&Rich::Row(v[inside].to_vec()), f);
    let top = body.dots.iter().map(|d| d.1).min()?;
    let bottom = body.dots.iter().map(|d| d.1).max()?;
    if top >= 1 - f.height() && bottom <= 4 {
        return None;
    }
    let mut out = Pic::default();
    if let (Rich::Text(s), 1) = (&v[i], side) {
        out = text(&s[..s.len() - 1], f);
    }
    let at = out.w;
    out.add(&paren(side < 0, top, if bottom <= 1 { 0 } else { bottom }), at, 0);
    out.w = at + 11;
    Some(out)
}
fn paren(close: bool, top: i32, bottom: i32) -> Pic {
    let mut p = Pic::default();
    let left = glyph(Large, '(').map_or(0, |g| (11 - g.w) / 2 + g.dots.iter().map(|d| d.0).min().unwrap_or(0)) - 1;
    for y in top..=bottom {
        let k = match (y - top).min(bottom - y) { 0 => 3, 1 => 2, 2 | 3 => 1, _ => 0 };
        let x = left + k;
        let x = if close { 7 - x } else { x };
        p.fill(x..x + 2, y..y + 1);
    }
    p.w = 11;
    p
}
/// Names in menus and titles are written with the upright x
fn upright(s: &str) -> String {
    if s.contains("(x)") && s.starts_with(['f', 'g']) { s.into() } else { s.replace('x', "ⅹ").replace('-', "−").replace("Q1", "Q₁").replace("Q3", "Q₃") }
}
fn brackets(p: &mut Pic, l: i32, r: i32, top: i32, bottom: i32) {
    p.fill(l..l + 2, top..bottom + 1);
    p.fill(r..r + 2, top..bottom + 1);
    for y in [top, bottom - 1] {
        p.fill(l + 2..l + 4, y..y + 2);
        p.fill(r - 2..r, y..y + 2);
    }
}

/* ---------- the dots ---------- */
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hit {
    Item(usize),
    Cell(usize, usize),
}
pub struct Lcd {
    pub on: Vec<bool>,
    pub up: bool,
    pub down: bool,
    /// places that can be clicked: x, y, width, height
    pub hits: Vec<([i32; 4], Hit)>,
    blink: bool,
    /// drawing is limited to these columns and rows
    clip: [i32; 4],
}
/// Everything the calculator shows now. `blink` is true while the cursor is visible.
pub fn show(calc: &Calc, blink: bool) -> Lcd {
    let mut l = Lcd { on: vec![false; (W * H) as usize], up: false, down: false, hits: vec![], blink, clip: [0, 0, W, H] };
    let small = calc.set.small_font;
    l.frame(calc.frame(), calc.set.arabic, if small { Small } else { Large });
    l
}
impl Lcd {
    fn set(&mut self, x: i32, y: i32, v: bool) {
        if x >= self.clip[0] && y >= self.clip[1] && x < self.clip[2] && y < self.clip[3] {
            self.on[(y * W + x) as usize] = v;
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, v: bool) {
        for y in y..y + h {
            for x in x..x + w {
                self.set(x, y, v);
            }
        }
    }
    fn invert(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for y in y.max(0)..(y + h).min(H) {
            for x in x.max(0)..(x + w).min(W) {
                self.on[(y * W + x) as usize] ^= true;
            }
        }
    }
    fn put(&mut self, p: &Pic, x: i32, y: i32) {
        for d in &p.dots {
            self.set(x + d.0, y + d.1, true);
        }
        if let (Some((cx, a, b, over)), true) = (p.cursor, self.blink) {
            if over {
                // a black arrowhead over the letter that will be replaced
                for d in 0..8 {
                    self.rect(x + cx + 2, y - 9 + d, 2 + 2 * d.min(7 - d), 1, true);
                }
            } else { self.rect(x + cx, y + a, 3, b - a + 1, true) }
        }
    }
    fn right(&mut self, p: &Pic, right: i32, y: i32) {
        self.put(p, right - p.w, y);
    }
    /// A formula in the room from x to the right edge, moved so that the cursor stays visible
    fn formula(&mut self, p: &Pic, x: i32, y: i32, room: i32) {
        // it moves 16 dots at a time
        let shift = p.cursor.filter(|c| c.0 > 180).map_or(0, |c| 8 + (c.0 - 189 + 15).max(0) / 16 * 16);
        let old = self.clip;
        self.clip = [(x - 1).max(old[0]), old[1], (x + room).min(old[2]), old[3]];
        self.put(p, x - shift, y);
        if shift > 0 {
            self.arrow(x - 1, y, false, true);
        }
        if p.w - shift > room + 2 {
            self.arrow(x + room - 9, y, true, p.cursor.is_some());
        }
        self.clip = old;
    }
    /// The line goes on to this side; y is the baseline
    fn arrow(&mut self, x: i32, y: i32, right: bool, full: bool) {
        self.rect(x - 2 * right as i32, y - 13, 11 + 2 * right as i32, 15, false);
        for d in 0..8 {
            let n = 2 * (1 + d.min(7 - d));
            let y = y - 9 + d;
            if !right {
                self.rect(x + 10 - n, y, n, 1, true);
            } else if full {
                self.rect(x, y, n, 1, true);
            } else {
                self.set(x, y, true);
                self.rect(x + n - 2, y, 2, 1, true);
            }
        }
    }
    /// A word of the interface in either language
    fn words(s: &str, f: Face) -> Pic {
        if is_arabic(s) { arabic(s, &|t| text(t, if f == Large { Large } else { Small })) } else { text(s, f) }
    }
    /// The largest letters that fit
    fn fit(s: &str, f: Face, room: i32) -> Pic {
        let p = Self::words(s, f);
        if p.w > room && f == Large && !is_arabic(s) { text(s, Small) } else { p }
    }
    /// "1:label", or the mirror image of it in Arabic. y is the bottom row of the number.
    fn entry(&mut self, key: &str, label: &Pic, lift: bool, x: i32, w: i32, y: i32, f: Face, rtl: bool) {
        let dy = if lift { 2 } else { 0 };
        let a = f.advance();
        if rtl {
            let k = x + w - key.chars().count() as i32 * a;
            self.put(&text(key, f), k, y);
            self.put(&text(":", f), k - a, y);
            self.right(label, k - a - if f == Large { 3 } else { 0 }, y - dy);
        } else {
            self.put(&text(&format!("{key}:"), f), x, y);
            self.put(label, x + (key.chars().count() as i32 + 1) * a, y - dy);
        }
    }
    /// A line of large letters, from the right in Arabic
    fn line(&mut self, s: &str, y: i32, rtl: bool) {
        let p = Self::fit(s, Large, W);
        if rtl && is_arabic(s) { self.right(&p, W - 6, y - 2) } else { self.put(&p, 1, y) }
    }
    /// The bar that shows which page is open
    fn bar(&mut self, page: usize, pages: usize) {
        if pages < 2 {
            return;
        }
        let (a, b) = ((63 * page / pages) as i32, (63 * (page + 1) / pages) as i32);
        self.rect(W - 4, STRIP + a, 4, b - a, true);
        for (x, y) in [(W - 4, a), (W - 1, a), (W - 4, b - 1), (W - 1, b - 1)] {
            self.set(x, STRIP + y, false);
        }
    }
    fn frame(&mut self, frame: Frame, rtl: bool, f: Face) {
        const T: i32 = STRIP; // top of the main area
        match frame {
            Frame::Off => {}
            Frame::Calc { expr, result, tag, line, hint } => {
                let plain = result.as_ref().map(|r| r.plain()).unwrap_or_default();
                let mut e = lay(&expr, f);
                let mut r = result.as_ref().filter(|_| !plain.contains('\n')).map(|r| lay(r, Large));
                let tag_h = if tag.is_empty() { 0 } else { 14 };
                // the answer may stand beside a tall formula
                let full = |e: &Pic, r: &Option<Pic>| match r {
                    Some(r) if line || e.w + r.w > R || e.h() > H - T => e.h() + tag_h + r.h(),
                    _ => e.h() + tag_h,
                };
                if full(&e, &r) > H - T {
                    e = lay(&expr, Small);
                }
                if let (Some(p), Some(src)) = (&r, &result) {
                    if p.w > R || full(&e, &r) > H - T {
                        r = Some(lay(src, Small));
                    }
                }
                // a formula taller than the screen follows the cursor
                let over = (e.h() - (H - T)).max(0);
                let up = e.cursor.map_or(0, |c| (c.2 + e.up + 6 - (H - T)).clamp(0, over));
                self.clip[1] = T;
                let base = T + tag_h + e.up - 1 - up;
                self.formula(&e, 1, base, W - 1);
                if tag_h > 0 {
                    self.put(&text(tag, Large), 1, LINES[0]);
                }
                if let Some(r) = r {
                    let y = if line { (base + if e.down <= 3 { 0 } else { e.down } + 1 + r.up + if r.up == 12 { 1 } else { 0 }).min(B + 1 - r.down.max(1)) } else { B + 1 - r.down.max(1) };
                    self.right(&r, R, y);
                }
                // binary numbers fill two rows, four digits together
                for (i, l) in plain.split('\n').enumerate().filter(|_| plain.contains('\n')) {
                    for (k, group) in l.split(' ').enumerate() {
                        self.put(&text(group, Large), 5 + 48 * k as i32, base + 14 * (i as i32 + 1));
                    }
                }
                for (i, h) in hint.iter().rev().enumerate() {
                    self.right(&Self::fit(&upright(h), Large, W), if rtl { W - 4 } else { R }, B - 14 * i as i32);
                }
            }
            Frame::Notice { message, sub, keys, foot } => {
                let middle = !sub.is_empty();
                let p = Self::fit(&message, Large, W);
                if middle { self.put(&p, (W - p.w) / 2 + 1, LINES[0]) } else { self.line(&message, LINES[0], rtl) }
                self.line(&sub, LINES[1], rtl);
                for (i, (k, what)) in keys.iter().enumerate() {
                    let (y, mut key) = (LINES[2 + i], text(k, Large));
                    let p = Self::fit(what, Large, 110);
                    if rtl {
                        let at = W - 4 - key.w;
                        key.add(&text(":", Large), -11, 0);
                        self.put(&key, at, y);
                        self.right(&p, at - 14, y - 2);
                    } else {
                        self.put(&key, 1, y);
                        self.put(&text(":", Large), 67, y);
                        self.put(&p, 78, y);
                    }
                }
                let p = Self::fit(&foot, Large, W);
                self.put(&p, (W - p.w) / 2, LINES[3]);
            }
            Frame::Menu { heads, foot, items, small, page, pages } => {
                for (i, h) in heads.iter().enumerate() {
                    self.line(h, LINES[i.min(3)], rtl);
                }
                self.line(&foot, LINES[3], rtl);
                for (i, key, label, Place { row, col, cols, .. }) in &items {
                    let (face, y, pitch) = if small { (Small, T + 8 + 10 * *row as i32, 10) } else { (Large, LINES[(row + heads.len()).min(3)], 16) };
                    let w = match (small, cols) { (_, 1) => W - 7, (true, 2) => 96, (true, _) => 60, (_, 2) => 99, _ => 66 };
                    let x = if rtl { W - 6 - w * (*col as i32 + 1) } else { w * *col as i32 + if small && *cols == 3 { 2 } else { 1 } };
                    let p = Self::fit(&upright(label), face, if *cols == 1 { W - 22 } else { w - 23 });
                    self.entry(key, &p, is_arabic(label), x, w, y, face, rtl);
                    self.hits.push(([x, y - pitch + 4, w, pitch], Hit::Item(*i)));
                }
                if !items.is_empty() {
                    self.bar(page, pages);
                }
            }
            Frame::Answer { head, value, list, decimal, shift } => {
                let v = lay(&value, Large);
                if !list.is_empty() && decimal {
                    // one end of the ranges on each line
                    self.put(&lay(&head[0], Small), 1, T + 8);
                    for (i, (n, r)) in list.iter().enumerate() {
                        let y = T + 20 + 12 * i as i32;
                        self.put(&text(n, Small), 1, y);
                        self.right(&lay(&flat(r), Small), R, y);
                    }
                    return;
                }
                for (i, h) in head.iter().enumerate() {
                    let p = lay(h, Large);
                    if is_arabic(&h.plain()) { self.right(&p, W - 4, LINES[0] - 1) } else { self.put(&p, 1, LINES[0] + 14 * i as i32) }
                }
                let y = B + 1 - v.down.max(1);
                if v.w <= R {
                    self.right(&v, R, y);
                    return;
                }
                // wider than the screen: ◀ and ▶ move it
                let shift = (11 * shift as i32).min(v.w - R + 1);
                self.put(&v, 1 - shift, y);
                for (show, right) in [(shift > 0, false), (v.w - shift > R - 1, true)] {
                    if show {
                        self.rect(if right { W - 7 } else { 0 }, y - 19, 7, 29, false);
                        self.rect(if right { W - 11 } else { 0 }, y - 10, 11, 9, false);
                        for d in 0..8 {
                            let n = 2 * (1 + d.min(7 - d));
                            self.rect(if right { W - 9 } else { 9 - n }, y - 9 + d, n, 1, true);
                        }
                    }
                }
            }
            Frame::Values { title, rows, page, pages } => {
                let mut y = T + 8;
                if !title.is_empty() {
                    self.put(&text(&upright(&title), Small), 37, y);
                    for (n, v) in &rows {
                        y += 10;
                        self.put(&text(&format!("{n}={v}"), Small), 67, y);
                    }
                    return;
                }
                for (n, v) in &rows {
                    self.put(&text(&upright(n), Small), 37, y);
                    self.put(&text(&format!("={v}"), Small), 79, y);
                    y += 10;
                }
                self.bar(page, pages);
            }
            Frame::Lines { lines, up, down } => {
                self.lines(&lines, if lines.len() > 4 || up { Small } else { Large });
                self.up_down(up, down);
            }
            Frame::Memory(v) => {
                for (i, (n, r)) in v.iter().enumerate() {
                    let p = lay(&Rich::Row(vec![Rich::Text(format!("{n}=")), r.clone()]), Small);
                    self.put(&p, (i % 2) as i32 * 96 + 1, T + 8 + 12 * (i / 2) as i32);
                }
            }
            Frame::Ask { expr, name, input, typing } => {
                let mut e = lay(&expr, f);
                if e.h() > 46 {
                    e = lay(&expr, Small);
                }
                self.formula(&e, 1, T + e.up - 1, W - 1);
                let mut p = lay(&input, Large);
                if p.h() > 13 || p.w > W - 34 {
                    p = lay(&input, Small);
                }
                // a value with a fraction needs a taller bar
                let tall = p.h() > 13;
                let top = if tall { B - p.h() - 1 } else { T + 49 };
                if tall {
                    self.rect(0, top, W, H - top, false);
                }
                self.put(&text(&format!("{name} ="), Large), 1, B - if tall { p.down } else { 0 });
                self.formula(&p, 34, B - p.down, W - 34);
                // the bar is dark until something is typed
                if !typing {
                    self.invert(0, top, W, H - top);
                }
            }
            Frame::Fill { title, rows } => {
                let rows: Vec<(&str, Pic, bool, Hit)> = rows.iter().enumerate().map(|(i, r)| (r.0.as_str(), lay(&r.1, Large), r.2, Hit::Cell(i, 0))).collect();
                self.dialog(&title, &rows, rtl);
            }
            Frame::Grid { look: Look::Form, title, rows, bottom, .. } => {
                let rows: Vec<(&str, Pic, bool, Hit)> = rows.iter().map(|r| { let c = &r.cells[0]; (r.label.as_str(), if c.3 { lay(&bottom, Large) } else { text(&c.2, Large) }, c.3, Hit::Cell(c.0, 0)) }).collect();
                self.dialog(&title, &rows, rtl);
            }
            Frame::Grid { look, title, heads, rows, bottom } => {
                self.table(look, &title, &heads, &rows);
                let mut p = lay(&bottom, Large);
                if p.h() > 13 || (p.w > R && p.cursor.is_none()) {
                    p = lay(&bottom, Small);
                }
                let y = B - p.down;
                if p.h() > 13 {
                    self.rect(if p.cursor.is_some() { 0 } else { W - p.w - 2 }, H - p.h() - 2, p.w + 2, p.h() + 2, false);
                }
                if p.cursor.is_some() { self.formula(&p, 1, y, W - 1) } else { self.right(&p, R, y) }
            }
            Frame::Main { sel, first, name } => {
                for n in 0..8 {
                    let i = first + n;
                    let key = menu_key(i);
                    let Some(icon) = icon(&key).filter(|_| i < 11) else { continue };
                    let col = if rtl { 3 - n % 4 } else { n % 4 } as i32;
                    let (x, y) = (1 + 48 * col, T - 1 + 24 * (n / 4) as i32);
                    self.put(icon, x, y + 20);
                    self.rect(x, y + 22, 45, 1, true);
                    self.rect(x + 45, y + 1, 1, 21, true);
                    self.rect(x + 37, y + 12, 9, 11, true);
                    self.set(x + 37, y + 12, false);
                    for d in &text(&key, Tiny).dots {
                        self.set(x + 39 + d.0, y + 21 + d.1, false);
                    }
                    if i == sel {
                        self.invert(x, y + 1, 46, 22);
                    }
                    self.hits.push(([x, y, 46, 23], Hit::Item(i)));
                }
                self.entry(&menu_key(sel), &Self::fit(&name, Large, W - 30), rtl, 1, W - 7, LINES[3], Large, rtl);
                self.up_down(first > 0, first == 0);
            }
        }
    }
    /// There is more above or below: shown by signs over the LCD
    fn up_down(&mut self, up: bool, down: bool) {
        (self.up, self.down) = (up, down);
    }
    /// Results one under another: "x=" on the left and its value on the right
    fn lines(&mut self, lines: &[Rich], face: Face) {
        let split = |r: &Rich, f: Face| -> (Pic, Option<Pic>) {
            if let Rich::Text(s) = r {
                return (Self::fit(s, f, W), None);
            }
            if let Rich::Row(v) = r {
                if let Some(i) = v.iter().position(|x| matches!(x, Rich::Text(s) if s.ends_with("= "))) {
                    let mut head = v[..=i].to_vec();
                    if let Rich::Text(s) = &mut head[i] {
                        *s = s.trim_end().into();
                    }
                    let mut value = lay(&Rich::Row(vec![v[i + 1].clone()]), f);
                    // a note such as (Minimum) stands before the number
                    let mut head = lay(&Rich::Row(head), f);
                    if let Some(Rich::Text(note)) = v.get(i + 2) {
                        let at = head.w + 6;
                        head.add(&Self::words(note.trim().trim_matches(['(', ')']), Small), at, 0);
                    } else if v.len() > i + 2 {
                        value = lay(&Rich::Row(v[i + 1..].to_vec()), f);
                    }
                    return (head, Some(value));
                }
            }
            (lay(r, f), None)
        };
        let all = |f: Face| -> Vec<(Pic, Option<Pic>)> { lines.iter().map(|l| split(l, f)).collect() };
        let high = |v: &[(Pic, Option<Pic>)], gap: i32| -> i32 { v.iter().map(|(a, b)| a.up.max(b.as_ref().map_or(0, |b| b.up)) + a.down.max(b.as_ref().map_or(0, |b| b.down)) + gap).sum() };
        let wide = |v: &[(Pic, Option<Pic>)]| v.iter().any(|(a, b)| a.w + b.as_ref().map_or(0, |b| b.w) > W);
        let mut v = all(face);
        let mut gap = if face == Large { 3 } else { 1 };
        if face == Large && (high(&v, gap) > H - STRIP || wide(&v)) {
            v = all(Small);
            gap = if high(&v, 3) > H - STRIP { 1 } else { 3 };
            if high(&v, gap) > H - STRIP + 6 {
                // fractions on one line, so that nothing is cut off
                let flat: Vec<Rich> = lines.iter().map(flat).collect();
                v = flat.iter().map(|l| split(l, Small)).collect();
            }
        }
        // a full page of small letters has a row every ten dots
        let tight = high(&v, gap) > H - STRIP;
        let mut y = STRIP - 1;
        // after SOLVE the formula stays at the top and the answers go to the bottom
        let spare = H - STRIP - high(&v, gap);
        let apart = v.len() > 1 && v[0].1.is_none() && v[1..].iter().all(|l| l.1.is_some());
        if apart && face == Large && v.len() == 3 {
            self.put(&v[0].0, 1, STRIP + v[0].0.up - 1);
            for (y, (a, b)) in [B - 14, B].into_iter().zip(&v[1..]) {
                self.put(a, 1, y);
                self.right(b.as_ref().unwrap(), R, y);
            }
            return;
        }
        for (i, (a, b)) in v.into_iter().enumerate() {
            if i == 1 && apart {
                y += spare.max(0);
            }
            let mut up = a.up.max(b.as_ref().map_or(0, |b| b.up));
            let mut down = a.down.max(b.as_ref().map_or(0, |b| b.down));
            if tight && up + down < 15 {
                (up, down) = (9, 0);
            }
            let arabic = lines.len() == 1 && b.is_none() && is_arabic(&lines[0].plain());
            if arabic { self.right(&a, W - 4, y + up + 4) } else { self.put(&a, 1, y + up) }
            if let Some(b) = b {
                self.right(&b, W, y + up);
            }
            y += up + down + gap;
        }
    }
    /// A title and three questions; the one being answered is dark
    fn dialog(&mut self, title: &str, rows: &[(&str, Pic, bool, Hit)], rtl: bool) {
        if rtl {
            let t = Self::fit(title, Small, W);
            self.put(&t, (W - t.w) / 2, STRIP + 8);
        } else {
            self.line(title, LINES[0], false);
        }
        for (i, (name, value, sel, hit)) in rows.iter().enumerate() {
            let y = LINES[i + 1];
            if rtl {
                self.right(&Self::words(name, Small), W - 4, y - 2);
                self.put(&text(":", Large), W - 65, y);
                let shift = value.cursor.map_or(0, |c| c.0 + 4 - value.w).max(0);
                self.right(value, W - 68 - shift, y);
            } else {
                // Start, End and Step stand a little to the right
                let (x, colon) = if rows.len() == 3 { (12, 67) } else { (1, 67) };
                self.put(&text(if *name == "Formula" { "Form" } else { name }, Large), x, y);
                self.put(&text(if *name == "Formula" { "=" } else { ":" }, Large), colon, y);
                self.formula(value, colon + 11, y, W - colon - 11);
            }
            if *sel {
                self.invert(0, y - 11, W, 14);
            }
            self.hits.push(([0, y - 13, W, 16], *hit));
        }
    }
    fn number(&mut self, s: &str, right: i32, y: i32, room: i32, f: Face) {
        let p = text(s, f);
        let p = if p.w > room { text(s, Tiny) } else { p };
        self.right(&p, right, y);
    }
    fn table(&mut self, look: Look, title: &str, heads: &[String], rows: &[GridRow]) {
        let t = STRIP;
        match look {
            Look::Columns | Look::Sheet => {
                let sheet = look == Look::Sheet;
                for (j, h) in heads.iter().enumerate() {
                    let p = text(if h == "x" && !heads.iter().any(|h| h.contains('(')) { "ⅹ" } else { h }, Tiny);
                    self.put(&p, 19 + 42 * j as i32 + (43 - p.w) / 2 + if sheet || h.starts_with('g') { 2 } else { 1 }, t + 7);
                }
                if sheet {
                    self.invert(19, t, W - 19, 8);
                    self.rect(0, t + 8, W, 1, true);
                }
                for (i, r) in rows.iter().enumerate() {
                    let y = t + 9 + 10 * i as i32;
                    self.number(&r.label, 19, y + 7, 19, Tiny);
                    for (j, (a, b, s, sel)) in r.cells.iter().enumerate() {
                        let x = 19 + 42 * j as i32;
                        // the point stands a dot further right in a sheet and before a power of ten
                        let s = if sheet || s.contains('⏨') { s.replace('.', "\u{e009}") } else { s.clone() };
                        self.number(&s, x + 40, y + 7, 60, Tiny);
                        if *sel {
                            if sheet { self.invert(x + 1, y, 41, 9) } else { self.invert(x + 3, y + 1, 36, 8) }
                        }
                        self.hits.push(([x, y, 42, 10], Hit::Cell(*a, *b)));
                    }
                    if sheet {
                        self.invert(0, y, 19, 9);
                    }
                    if sheet && i < 3 {
                        self.rect(0, y + 9, W, 1, true);
                    }
                }
                for j in 0..=heads.len() as i32 {
                    self.rect(19 + 42 * j, t + if sheet { 8 } else { 0 }, 1, if sheet { 40 } else { 48 }, true);
                }
                if sheet {
                    self.rect(W - 5, t + 8, 1, 40, true);
                }
            }
            Look::Matrix => {
                self.put(&text(title, Tiny), 1, t + 7);
                let w = rows.first().map_or(1, |r| r.cells.len()) as i32;
                for (i, r) in rows.iter().enumerate() {
                    let y = t + 9 + 10 * i as i32;
                    for (j, (a, b, s, sel)) in r.cells.iter().enumerate() {
                        let x = 19 + 42 * j as i32;
                        self.number(&s.replace('.', "\u{e009}"), x + 40, y + 7, 60, Tiny);
                        if *sel {
                            self.invert(x + 3, y + 1, 36, 8);
                        }
                        self.hits.push(([x, y, 42, 10], Hit::Cell(*a, *b)));
                    }
                }
                let mut p = Pic::default();
                brackets(&mut p, 17, 20 + 42 * w, 1, 10 * rows.len() as i32 - 2);
                self.put(&p, 0, t + 9);
            }
            Look::Polynomial | Look::Linear => {
                let poly = look == Look::Polynomial;
                if poly {
                    self.put(&text(title, Small), 1, t + 8);
                }
                // an inequality has its sign and zero after the last number
                let end = title.trim_start_matches(|c| !"<>≤≥".contains(c));
                let first = rows.first().and_then(|r| r.cells.first()).map_or(0, |c| c.1);
                for (i, r) in rows.iter().enumerate() {
                    for (j, (a, b, s, sel)) in r.cells.iter().enumerate() {
                        let col = j as i32 % 3;
                        let x = 9 + 62 * col;
                        let y = t + if poly { 22 + 12 * (j as i32 / 3) } else { 10 + 12 * i as i32 };
                        let n = rows.len();
                        // the sign of a number is written apart, after the term before it
                        let signed = if poly { j > 0 } else { *b > 0 && *b < n };
                        let minus = s.starts_with('-');
                        let sign = if minus { "−" } else if signed { "+" } else { "" };
                        self.number(s.trim_start_matches('-'), x + 43, y, 40, Small);
                        let name = if poly { ["", "ⅹ", "ⅹ²", "ⅹ³", "ⅹ⁴"][r.cells.len() - 1 - j] } else if *b == n { "" } else { ["ⅹ", "y", "z", "t"][*b] };
                        self.put(&text(name, Small), x + 43, y);
                        if poly && j + 1 == r.cells.len() && !end.is_empty() {
                            self.put(&text(&end[..end.len() - 1], Small), x + 45, y);
                            self.put(&text("0", Small), x + 53, y);
                        }
                        // on the first column of a scrolled line there is no room for the sign
                        let equal = !poly && *b == n;
                        if equal {
                            self.put(&text("=", Small), x - 12, y);
                        }
                        let lead = equal || !sign.is_empty();
                        if !sign.is_empty() {
                            self.put(&text(sign, Small), if col > 0 { x - 6 } else { x + 1 }, y);
                        }
                        if *sel {
                            let x0 = if lead && col > 0 { x - 7 } else { x };
                            self.invert(x0, y - 8, x + 42 - x0, 10);
                        }
                        self.hits.push(([x, y - 10, 60, 12], Hit::Cell(*a, *b)));
                    }
                }
                if !poly && first == 0 {
                    let h = 12 * rows.len() as i32;
                    let mid = t + h / 2;
                    self.rect(4, t + 4, 2, h - 6, true);
                    for (x, y, w) in [(6, t + 2, 2), (5, t + 3, 2), (5, t + h - 2, 2), (6, t + h - 1, 2), (3, mid - 1, 2), (2, mid, 3), (3, mid + 1, 2)] {
                        self.rect(4, y, 2, 1, (mid - 1..=mid + 1).contains(&y) && y != mid);
                        self.rect(x, y, w, 1, true);
                    }
                }
            }
            Look::Ratio => {
                for (j, c) in title.chars().filter(|c| c.is_ascii_uppercase()).enumerate() {
                    let (x, y) = ([9, 51, 105, 147][j], t + 28);
                    if j < 3 {
                        self.put(&text([":", "=", ":"][j], Small), x + if j == 1 { 43 } else { 37 }, y);
                    }
                    if c == 'X' {
                        self.number("X", x + 37, y, 40, Small);
                        continue;
                    }
                    let i = match c { 'A' => 0, 'B' => 1, _ => 2 };
                    let (a, b, s, sel) = &rows[i].cells[0];
                    self.number(s, x + 37, y, 40, Small);
                    self.rect(x, y + 2, 36, 1, true);
                    if *sel {
                        self.invert(x, y - 8, 36, 10);
                    }
                    self.hits.push(([x, y - 10, 42, 13], Hit::Cell(*a, *b)));
                }
            }
            Look::Form => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use classcalc_core::keys::KEYS;
    /// Presses keys at random and draws every screen: nothing may panic, and every letter must have dots
    fn wander(seed: u64, arabic: bool) {
        let mut x = seed;
        let mut rnd = |m: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % m as u64) as usize };
        let start = std::time::Instant::now();
        let mut c = Calc::default();
        for n in 0.. {
            if start.elapsed().as_secs() > 7 {
                assert!(n > 3000, "only {n} screens");
                break;
            }
            if n % 200 == 0 {
                c = Calc::default();
                (c.set.arabic, c.set.small_font) = (arabic, rnd(4) == 0);
                c.dispatch("menu");
                c.pick(rnd(11));
            }
            let k = if rnd(6) == 0 { ["shift", "alpha", "optn", "down", "eq"][rnd(5)] } else { KEYS[rnd(KEYS.len())].id };
            if ["integral", "xkey", "on"].contains(&k) && rnd(4) > 0 {
                continue;
            }
            c.press(k);
            c.set.arabic = arabic;
            show(&c, true);
        }
    }
    #[test]
    fn every_screen_can_be_drawn_in_arabic() { wander(77, true) }
    #[test]
    fn every_screen_can_be_drawn_in_arabic_2() { wander(991, true) }
    #[test]
    fn every_screen_can_be_drawn_in_english() { wander(5, false) }
    #[test]
    fn every_menu_can_be_drawn() {
        for arabic in [true, false] {
            for app in 0..11 {
                for key in ["setup", "const", "conv", "optn", "reset"] {
                    for i in 0..24 {
                        let mut c = Calc::default();
                        c.set.arabic = arabic;
                        c.dispatch("menu");
                        c.pick(app);
                        if key == "optn" {
                            c.dispatch("ac");
                        }
                        c.dispatch(key);
                        c.pick(i);
                        for _ in 0..4 {
                            show(&c, true);
                            c.dispatch("down");
                        }
                    }
                }
            }
        }
        for s in ["No Solution", "No Real Roots", "Infinite Solution", "All Real Numbers", "Math ERROR", "Stack ERROR", "Time Out", "Range ERROR", "Memory ERROR", "Circular ERROR", "Cannot Solve", "Argument ERROR"] {
            for arabic in [true, false] {
                let mut c = Calc::default();
                c.set.arabic = arabic;
                c.message(s);
                show(&c, true);
            }
        }
    }
}
