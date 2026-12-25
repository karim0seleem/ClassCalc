//! Writing on the keys: square-shouldered letters drawn as pen strokes, input boxes and small formulas.
use eframe::egui::*;
use std::sync::Arc;

enum Part {
    Text(Arc<Galley>),
    /// points, thickness, closed
    Stroke(Vec<Pos2>, f32, bool),
    /// convex outline, filled
    Fill(Vec<Pos2>),
    Dot(f32),
}
/// Positions are measured from the left end, at the middle of the capitals
pub struct Label {
    pub w: f32,
    parts: Vec<(Vec2, Part)>,
}
pub const MATH: &str = "math";
/// Thickness of the pen when capitals are 10 high: for large signs, and for small writing
pub const PEN: f32 = 1.6;
pub const BOLD: f32 = 1.85;

/// Outer width and strokes. Capitals go from 0 at the top to 10 at the foot, small letters start at 2.8.
/// Strokes are separated by "/"; "o" after a point rounds the corner, "u" rounds it less, "z" closes the stroke.
fn letter(c: char) -> Option<(f32, &'static str)> {
    Some(match c {
        '0' => (7.2, ".8,.8o 6.4,.8o 6.4,9.2o .8,9.2o z"),
        '1' => (3.1, "0,.8 2.3,.8 2.3,10"),
        '2' => (6.6, "0,.8 5.8,.8o 5.8,4.9o .8,4.9o .8,9.2 6.6,9.2"),
        '3' => (6.6, "0,.8 5.8,.8o 5.8,4.9u 2.2,4.9/2.2,4.9 5.8,4.9u 5.8,9.2o 0,9.2"),
        '4' => (8.0, "3.9,0 .9,5u .9,6.7u 8,6.7/5.9,0 5.9,10"),
        '5' => (6.6, "6.6,.8 .8,.8 .8,4.4 5.8,4.4o 5.8,9.2o 0,9.2"),
        '6' => (7.2, "6.6,.8 .8,.8o .8,9.2o 6.4,9.2o 6.4,4.4o .8,4.4"),
        '7' => (7.0, "0,.8 6.1,.8u 6.1,2 2.6,10"),
        '8' => (7.2, ".8,.8o 6.4,.8o 6.4,4.8u .8,4.8u z/.8,4.8u 6.4,4.8u 6.4,9.2o .8,9.2o z"),
        '9' => (7.2, ".6,9.2 6.4,9.2o 6.4,.8o .8,.8o .8,5.6o 6.4,5.6"),
        'A' => (7.6, ".8,10 3,.8u 4.6,.8u 6.8,10/1.8,7 5.8,7"),
        'B' => (6.8, ".8,4.8 .8,.8 5.5,.8o 5.5,4.8u .8,4.8 .8,9.2 6,9.2o 6,4.8u 3,4.8"),
        'C' => (6.4, "6.4,.8 .8,.8o .8,9.2o 6.4,9.2"),
        'D' => (6.9, ".8,.8 6.1,.8o 6.1,9.2o .8,9.2 z"),
        'E' => (6.0, "6,.8 .8,.8u .8,9.2u 6,9.2/.8,4.9 5.5,4.9"),
        'F' => (5.9, "5.9,.8 .8,.8u .8,10/.8,5.1 5.4,5.1"),
        'G' => (6.6, "6.4,.8 .8,.8o .8,9.2o 5.8,9.2 5.8,5 3.4,5"),
        'H' => (6.9, ".8,0 .8,10/6.1,0 6.1,10/.8,4.9 6.1,4.9"),
        'I' => (1.6, ".8,0 .8,10"),
        'J' => (5.4, "4.6,0 4.6,9.2o 0,9.2"),
        'K' => (6.6, ".8,0 .8,10/5.8,0 1.6,5 6,10"),
        'L' => (5.8, ".8,0 .8,9.2u 5.8,9.2"),
        'M' => (8.4, ".8,10 .8,.8 1.5,.8 4.2,6.2 6.9,.8 7.6,.8 7.6,10"),
        'N' => (7.0, ".8,10 .8,.8 1.5,.8 5.5,9.2 6.2,9.2 6.2,0"),
        'O' => (7.0, ".8,.8o 6.2,.8o 6.2,9.2o .8,9.2o z"),
        'P' => (6.6, ".8,10 .8,.8 5.8,.8o 5.8,5.9o .8,5.9"),
        'Q' => (7.0, ".8,.8o 6.2,.8o 6.2,9.2o .8,9.2o z/3.8,6.6 6.8,10.6"),
        'R' => (6.6, ".8,10 .8,.8 5.8,.8o 5.8,5.7o .8,5.7/3.4,5.7 5.9,10"),
        'S' => (6.6, "6.2,.8 .8,.8o .8,4.8o 5.8,4.8o 5.8,9.2o .3,9.2"),
        'T' => (6.4, "0,.8 6.4,.8/3.2,.8 3.2,10"),
        'U' => (6.9, ".8,0 .8,9.2o 6.1,9.2o 6.1,0"),
        'V' => (7.2, ".8,0 3.1,9.2u 4.1,9.2u 6.4,0"),
        'W' => (9.6, ".8,0 2.6,9.2 3.2,9.2 4.8,2 6.4,9.2 7,9.2 8.8,0"),
        'X' => (6.8, ".8,0 6,10/6,0 .8,10"),
        'Y' => (6.8, ".8,0 3.4,5 6,0/3.4,5 3.4,10"),
        'Z' => (6.4, "0,.8 5.4,.8 1,9.2 6.4,9.2"),
        'a' => (6.0, ".7,3.6 5.2,3.6o 5.2,10/5.2,9.2 .8,9.2u .8,6.4u 5.2,6.4"),
        'b' => (6.0, ".8,0 .8,9.2 5.2,9.2o 5.2,3.6o .8,3.6"),
        'c' => (5.5, "5.5,3.6 .8,3.6o .8,9.2o 5.5,9.2"),
        'd' => (6.0, "5.2,0 5.2,9.2 .8,9.2o .8,3.6o 5.2,3.6"),
        'e' => (6.0, "5.6,9.2 .8,9.2o .8,3.6o 5.2,3.6o 5.2,6.6 .8,6.6"),
        'g' => (6.0, "5.2,9.2 .8,9.2o .8,3.6o 5.2,3.6 5.2,12.2o .9,12.2"),
        'i' => (1.6, ".8,2.8 .8,10/.8,0 .8,1.6"),
        'l' => (1.6, ".8,0 .8,10"),
        'n' => (6.0, ".8,10 .8,3.6 5.2,3.6o 5.2,10"),
        'o' => (6.0, ".8,3.6o 5.2,3.6o 5.2,9.2o .8,9.2o z"),
        'r' => (4.2, ".8,10 .8,3.6o 4.2,3.6"),
        's' => (5.6, "5.1,3.6 .8,3.6u .8,6.4u 4.8,6.4u 4.8,9.2u .3,9.2"),
        't' => (4.6, "1.5,.8 1.5,9.2o 4.6,9.2/0,3.6 4.6,3.6"),
        '(' => (2.8, "2.6,-.8 .8,2o .8,8o 2.6,10.8"),
        ')' => (2.8, ".2,-.8 2,2o 2,8o .2,10.8"),
        '+' => (9.6, "0,5 9.6,5/4.8,.2 4.8,9.8"),
        '−' => (9.6, "0,5 9.6,5"),
        '-' => (4.4, "0,5 4.4,5"),
        '×' => (8.8, ".6,.8 8.2,9.2/8.2,.8 .6,9.2"),
        '÷' => (9.6, "0,5 9.6,5/@4.8,1.5 1.3/@4.8,8.5 1.3"),
        '=' => (9.6, "0,3.3 9.6,3.3/0,6.7 9.6,6.7"),
        '•' => (4.0, "@2,5 2"),
        '!' => (1.8, ".9,0 .9,6.6/@.9,9.1 1"),
        ':' => (2.0, "@1,1.8 1.5/@1,8.4 1.5"),
        ',' => (2.6, "@1.6,1.6 1.8/2.6,1.8 2.1,4.4 .8,5.8"),
        '#' => (7.4, "2.6,.6 1.4,9.4/5.8,.6 4.6,9.4/.6,3.4 7.2,3.4/.2,6.6 6.8,6.6"),
        '%' => (9.4, ".7,.7u 3.3,.7u 3.3,4.2u .7,4.2u z/6.1,5.8u 8.7,5.8u 8.7,9.3u 6.1,9.3u z/7.6,0 1.9,10"),
        '≈' => (11.0, "0,3.6 2.2,1.2o 5.6,2.6o 8.6,4.2o 11,1.6/0,8.4 2.2,6o 5.6,7.4o 8.6,9o 11,6.4"),
        '⇔' => (13.2, "1.2,5 4.2,1.6 4.2,3.5 9,3.5 9,1.6 12,5 9,8.4 9,6.5 4.2,6.5 4.2,8.4 z"),
        '▲' => (8.0, "1,8.5 4,2 7,8.5 z"),
        '▼' => (8.0, "1,1.5 4,8 7,1.5 z"),
        '◀' => (8.0, "7,2 1,5 7,8 z"),
        '▶' => (8.0, "1,2 7,5 1,8 z"),
        ' ' => (3.0, ""),
        _ => return None,
    })
}
/// Formulas that are pictures rather than text: width, height of capitals they were measured with, and parts:
/// `L` line of a thickness, `B` box, `O` open box, `T` text with height and centre, `F` filled shape, `C` ring, `Q` comma
fn picture(s: &str) -> Option<(f32, f32, &'static str)> {
    Some(match s {
        "■/□" => (33.0, 22.0, "B 5.5 -16.5 22 10|L3.6 0,-1 33,-1|O2 5.5 5 22 11"),
        "■■/□" => (40.0, 14.0, "B 0 -5.5 13 10|O1.8 21 -11.5 15.5 6|L2 17,0 40,0|O1.8 21 5.5 15.5 6"),
        "√■" => (34.0, 22.0, "L3.2 0,1 4,-1.5 10,10.5 18,-12 34,-12|B 20.5 -3.5 13.5 13.5"),
        "^{3}√■" => (26.0, 14.0, "T 9.5 3.6 -7.5 3|L2 4,2.5 6.5,1 10,9.5 14.5,-6 26,-6|B 16 1 9.5 9.5"),
        "^{■}√□" => (32.0, 14.0, "B 0 -10 9 8.5|L2 6.5,2.5 9,1 12.5,9.5 17,-5.5 32,-5.5|O2 20 0 9.5 9.5"),
        "∫^{□}_{□}■" => (56.0, 23.0, "L3 0,15.5 3.5,18.5o 6,12 10.5,-13 13.5,-18.5o 17.5,-15.5|O2 20 -15 11 11|O2 11.5 5 11 11|B 33 -3 23 11"),
        "Σ^{□}_{□}■" => (30.0, 14.0, "O1.6 .5 -14.5 13.5 5.5|L2 13.5,-4 13.5,-6 2,-6 8,0 2,6 13.5,6 13.5,4|O1.6 .5 9 13.5 5.5|B 16.5 -3.5 13.5 7.5"),
        "d/dx■" => (39.0, 14.0, "T 10.5 10.7 -8 d|L1.8 0,0 21.5,0|T 10 6.8 7.5 d|T 7.5 15.5 7.5 x|B 25.5 -5 13.5 10"),
        "log_{■}□" => (66.0, 22.0, "T 22 19.5 0 log|B 43.5 .5 9 10.5|O2 56 -11 10 22"),
        "° ' \"" => (56.0, 22.0, "C2.6 5 0 4.4|Q 21 -4 2.7|Q 41 -4 2.7|Q 51 -4 2.7"),
        "ab/c⇔d/c" => (66.0, 14.0, "T 13 4.5 -.5 a|T 9.5 19.5 -8 b|L1.8 12,0 27,0|T 10 19.5 5 c|T 12.5 38.5 0 ⇔|T 9.5 58 -8 d|L1.8 50,0 66,0|T 10 58 5 c"),
        "∠ ←" => (57.0, 14.0, "L2 15.5,-7.5 1.5,5 16,5|L2.8 38,0 57,0|F 32,0 40,-5 40,5"),
        "×10^{x}" => (88.0, 35.0, "L4.4 1,-5 21,16/21,-5 1,16|T 35 45 0 10|T 16 79 -14 x"),
        _ => return None,
    })
}
/// Turns "x,y" points into a line with its corners rounded; true if it is closed
fn path(s: &str, k: f32) -> (Vec<Pos2>, bool) {
    let mut v: Vec<(Pos2, f32)> = vec![];
    let mut closed = false;
    for t in s.split_whitespace() {
        if t == "z" {
            closed = true;
            continue;
        }
        let r = if t.ends_with('o') { 2.3 } else if t.ends_with('u') { 1.1 } else { 0.0 };
        let (x, y) = t.trim_end_matches(['o', 'u']).split_once(',').expect("x,y");
        v.push((pos2(x.parse().unwrap(), y.parse().unwrap()) * k, r * k));
    }
    (rounded(&v, closed), closed)
}
/// The second number of each point is how far from the corner the curve starts
pub fn rounded(v: &[(Pos2, f32)], closed: bool) -> Vec<Pos2> {
    let n = v.len();
    let mut out = vec![];
    for (i, &(c, r)) in v.iter().enumerate() {
        if r == 0.0 || (!closed && (i == 0 || i == n - 1)) {
            out.push(c);
            continue;
        }
        let side = |q: Pos2| { let d = q - c; c + d.normalized() * r.min(d.length() / 2.0) };
        let (a, b) = (side(v[(i + n - 1) % n].0), side(v[(i + 1) % n].0));
        for j in 0..=16 {
            let t = j as f32 / 16.0;
            out.push(a.lerp(c, t).lerp(c.lerp(b, t), t));
        }
    }
    out
}
fn numbers(s: &str) -> Vec<f32> {
    s.split_whitespace().map_while(|n| n.parse().ok()).collect()
}
fn corners(v: &[f32], inset: f32) -> Vec<Pos2> {
    let r = Rect::from_min_size(pos2(v[0], v[1]), vec2(v[2], v[3])).shrink(inset);
    vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()]
}
impl Label {
    fn add(&mut self, at: Vec2, part: Part) {
        self.parts.push((at, part));
    }
    fn strokes(&mut self, s: &str, at: Vec2, k: f32, pen: f32) {
        for s in s.split('/').filter(|s| !s.is_empty()) {
            if let Some(dot) = s.strip_prefix('@') {
                let (c, r) = dot.split_once(' ').unwrap();
                self.add(at + path(c, k).0[0].to_vec2(), Part::Dot(r.parse::<f32>().unwrap() * k));
            } else {
                let (v, closed) = path(s, k);
                self.add(at, Part::Stroke(v, pen * k, closed));
            }
        }
    }
    fn picture(p: &Painter, (w, cap, s): (f32, f32, &str), size: f32) -> Label {
        let k = size / cap;
        let mut l = Label { w: w * k, parts: vec![] };
        for s in s.split('|') {
            let (head, rest) = s.split_once(' ').unwrap();
            let pen: f32 = head[1..].parse().unwrap_or(0.0);
            let v = numbers(rest);
            let scaled = |v: Vec<Pos2>| -> Vec<Pos2> { v.into_iter().map(|q| q * k).collect() };
            match &head[..1] {
                "L" => l.strokes(rest, Vec2::ZERO, k, pen),
                "B" => l.add(Vec2::ZERO, Part::Fill(scaled(corners(&v, 0.0)))),
                "O" => l.add(Vec2::ZERO, Part::Stroke(scaled(corners(&v, pen / 2.0)), pen * k, true)),
                "F" => l.add(Vec2::ZERO, Part::Fill(path(rest, k).0)),
                "C" => {
                    let ring = (0..24).map(|i| (pos2(v[0], v[1]) + v[2] * Vec2::angled(i as f32 * std::f32::consts::TAU / 24.0)) * k).collect();
                    l.add(Vec2::ZERO, Part::Stroke(ring, pen * k, true));
                }
                "Q" => {
                    l.add(vec2(v[0], v[1]) * k, Part::Dot(v[2] * k));
                    let q = |x: f32, y: f32| (pos2(v[0], v[1]) + vec2(x, y) * v[2]) * k;
                    l.add(Vec2::ZERO, Part::Fill(vec![q(1.0, 0.0), q(0.7, 1.6), q(-0.5, 2.9), q(-0.8, 2.5), q(0.0, 1.0)]));
                }
                _ => {
                    let t = label(p, rest.split_whitespace().nth(3).unwrap(), v[0] * k, 1.4, if v[0] > 30.0 { PEN } else { BOLD });
                    let at = vec2(v[1] * k - t.w / 2.0, v[2] * k);
                    l.parts.extend(t.parts.into_iter().map(|(d, q)| (d + at, q)));
                }
            }
        }
        l
    }
    pub fn draw(self, p: &Painter, at: Pos2, ink: Color32) {
        for (d, part) in self.parts {
            let moved = |v: Vec<Pos2>| -> Vec<Pos2> { v.into_iter().map(|q| q + at.to_vec2() + d).collect() };
            match part {
                Part::Text(g) => { p.galley(at + d, g, ink); }
                Part::Stroke(v, w, true) => { p.add(Shape::closed_line(moved(v), Stroke::new(w, ink))); }
                Part::Stroke(v, w, false) => { p.add(Shape::line(moved(v), Stroke::new(w, ink))); }
                Part::Fill(v) => { p.add(Shape::convex_polygon(moved(v), ink, Stroke::NONE)); }
                Part::Dot(r) => { p.circle_filled(at + d, r, ink); }
            }
        }
    }
}
/// `size` is the height of capitals, `gap` the room between letters when that height is 10.
/// `^{..}` raises, `_{..}` lowers, ■ □ are input boxes.
pub fn label(p: &Painter, s: &str, size: f32, gap: f32, pen: f32) -> Label {
    if let Some(l) = picture(s) {
        return Label::picture(p, l, size);
    }
    let mut out = Label { w: 0.0, parts: vec![] };
    let mut level = 0.0f32;
    let mut c = s.chars().peekable();
    while let Some(ch) = c.next() {
        let k = if level == 0.0 { size } else { size * 0.6 };
        let y = -level * size * 0.38;
        let space = gap * k / 10.0;
        match ch {
            '^' | '_' if c.peek() == Some(&'{') => {
                c.next();
                level = if ch == '^' { 1.0 } else { -1.0 };
            }
            '}' => level = 0.0,
            '■' | '□' => {
                let v = corners(&[out.w, y - k * 0.5, k, k], if ch == '■' { 0.0 } else { k * 0.08 });
                out.add(Vec2::ZERO, if ch == '■' { Part::Fill(v) } else { Part::Stroke(v, k * 0.16, true) });
                out.w += k + space;
            }
            _ => {
                let slanted = "xyπ".contains(ch) || ("ei".contains(ch) && (s.chars().count() == 1 || s.starts_with("e^")));
                let known = match ch {
                    '−' if level > 0.0 => Some((5.0, "0,5 5,5")),
                    '+' if s.len() > 1 => Some((7.4, "0,5.2 7.4,5.2/3.7,1.5 3.7,8.9")),
                    _ => letter(ch).filter(|_| !slanted),
                };
                if let Some((w, strokes)) = known {
                    out.strokes(strokes, vec2(out.w, y - k / 2.0), k / 10.0, pen);
                    out.w += w * k / 10.0 + space;
                } else {
                    let font = if slanted { FontId::new(k * if ch == 'x' || ch == 'y' { 2.2 } else { 1.8 }, FontFamily::Name(MATH.into())) } else { FontId::proportional(k * 1.4) };
                    let g = p.layout_no_wrap(ch.to_string(), font, Color32::PLACEHOLDER);
                    let base = g.rows.first().map_or(0.0, |r| r.pos.y + r.row.glyphs.first().map_or(0.0, |g| g.pos.y));
                    out.add(vec2(out.w, y + k / 2.0 - base), Part::Text(g.clone()));
                    out.w += g.size().x + space * 0.4;
                }
            }
        }
    }
    out.w -= gap * size / 10.0;
    out
}
/// Centred, made smaller if it is wider than `max`
pub fn centred(p: &Painter, s: &str, size: f32, at: Pos2, max: f32, pen: f32, ink: Color32) {
    let mut l = label(p, s, size, 1.3, pen);
    if l.w > max {
        l = label(p, s, size * max / l.w, 1.3, pen);
    }
    let x = l.w / 2.0;
    l.draw(p, at - vec2(x, 0.0), ink);
}
#[cfg(test)]
mod tests {
    use super::*;
    use classcalc_core::keys::KEYS;
    #[test]
    fn every_key_label_can_be_drawn() {
        let _ = Context::default().run_ui(RawInput::default(), |ui| for k in KEYS {
            for s in [k.label, k.shift.1, k.alpha.1, k.extra].into_iter().filter(|s| !s.is_empty()) {
                assert!(label(ui.painter(), s, 14.0, 2.0, BOLD).w > 0.0, "{s}");
                assert!(picture(s).is_some() || s.chars().all(|c| letter(c).is_some() || "^_{}■□πxy".contains(c)), "{s}");
            }
        });
    }
}
