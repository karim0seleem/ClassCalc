//! The case: flat shapes measured in the units of the window.
use crate::label::{label, rounded, BOLD};
use eframe::egui::*;

pub const fn grey(v: u8) -> Color32 {
    Color32::from_gray(v)
}
/// The arrow pad, a rounded diamond cut by two bars; `down` names the pressed side
pub fn pad(p: &Painter, c: Pos2, u: f32, down: Option<&str>) {
    let to = |x: f32, y: f32| c + vec2(x, y) * u;
    let shape = |v: &[(f32, f32)], color| { p.add(Shape::convex_polygon(v.iter().map(|q| to(q.0, q.1)).collect(), color, Stroke::NONE)); };
    let diamond = |x: f32, y: f32, side: f32, top: f32| -> Vec<Pos2> {
        rounded(&[(pos2(0.0, -y), top), (pos2(x, 0.0), side), (pos2(0.0, y), top), (pos2(-x, 0.0), side)], true).into_iter().map(|q| to(q.x, q.y)).collect()
    };
    let outline = diamond(155.0, 88.0, 83.0, 34.0);
    let (rim, face) = (grey(0x33), grey(0x99));
    p.add(Shape::convex_polygon(diamond(180.0, 105.0, 104.0, 42.0), rim, Stroke::NONE));
    p.add(Shape::convex_polygon(outline.clone(), face, Stroke::NONE));
    if let Some(id) = down {
        let inside = |v: &Pos2| {
            let d = (*v - c) / u;
            let steep = d.y.abs() * 73.0 > d.x.abs() * 48.5;
            match id { "up" => steep && d.y < 0.0, "down" => steep && d.y > 0.0, "left" => !steep && d.x < 0.0, _ => !steep && d.x > 0.0 }
        };
        // start the run of points after a gap, so that the left side does not wrap around
        let n = outline.len();
        let first = (0..n).find(|&i| inside(&outline[i]) && !inside(&outline[(i + n - 1) % n])).unwrap_or(0);
        let run = (0..n).map(|i| outline[(first + i) % n]).take_while(|v| inside(v));
        let (x, y) = (73.0, 48.5);
        let ends = match id { "up" => [(-x, -y), (x, -y)], "right" => [(x, -y), (x, y)], "down" => [(x, y), (-x, y)], _ => [(-x, y), (-x, -y)] };
        let mut v = vec![c, to(ends[0].0, ends[0].1)];
        v.extend(run);
        v.push(to(ends[1].0, ends[1].1));
        p.add(Shape::convex_polygon(v, grey(0x74), Stroke::NONE));
    }
    for (a, b) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        shape(&[(-65.0 * a, -54.7 * b), (-35.5 * a, -14.5 * b), (-54.0 * a, 0.0), (-82.0 * a, -44.7 * b)], rim);
    }
    shape(&[(-56.0, 0.0), (-35.5, -14.5), (-6.0, -28.5), (0.0, -30.0), (6.0, -28.5), (35.5, -14.5), (56.0, 0.0), (35.5, 14.5), (6.0, 28.5), (0.0, 30.0), (-6.0, 28.5), (-35.5, 14.5)], rim);
}
/// The row of signs above the LCD: those that are on are black, the others are faintly visible.
/// `at` turns the units of the window into a place on the screen.
pub fn signs(p: &Painter, u: f32, at: &dyn Fn(f32, f32) -> Pos2, on: &dyn Fn(&str) -> bool, paper: Color32, faint: Color32) {
    let ink = |s: &str| if on(s) { Color32::BLACK } else { faint };
    let narrow = |x: f32, s: &str, size: f32, c: Color32| {
        p.text(at(x, 92.0), Align2::CENTER_CENTER, s, FontId::new(size * u, FontFamily::Name("narrow".into())), c);
    };
    let tile = |x: f32, w: f32, c: Color32| { p.rect_filled(Rect::from_min_max(at(x, 82.5), at(x + w, 101.5)), 2.0 * u, c); };
    for (x, s) in [(99.0, "S"), (123.0, "A"), (269.0, "D"), (290.0, "R"), (310.0, "G")] {
        tile(x, 19.0, ink(s));
        narrow(x + 9.5, s, 21.0, paper);
    }
    for (x, s) in [(159.5, "M"), (359.0, "FIX"), (396.5, "SCI")] {
        narrow(x, s, 24.0, ink(s));
    }
    let line = |v: &[(f32, f32)], w: f32, c: Color32| { p.add(Shape::line(v.iter().map(|q| at(q.0, q.1)).collect(), Stroke::new(w * u, c))); };
    let fill = |v: &[(f32, f32)], c: Color32| { p.add(Shape::convex_polygon(v.iter().map(|q| at(q.0, q.1)).collect(), c, Stroke::NONE)); };
    // store: an arrow into a box
    let c = ink("STO");
    tile(188.0, 17.0, c);
    line(&[(181.0, 92.0), (189.0, 92.0)], 4.0, c);
    fill(&[(188.0, 86.5), (194.0, 92.0), (188.0, 97.5)], c);
    label(p, "x", 9.0 * u, 0.0, BOLD).draw(p, at(194.5, 91.0), paper);
    // natural writing: a root and a pencil
    let c = ink("Math");
    line(&[(219.5, 93.5), (222.5, 92.0), (226.0, 100.0), (231.5, 84.0), (246.0, 84.0)], 2.2, c);
    line(&[(243.0, 88.5), (233.5, 88.5), (233.5, 99.5), (243.5, 99.5), (243.5, 96.5)], 2.2, c);
    line(&[(243.5, 94.5), (254.5, 86.5)], 5.0, c);
    fill(&[(239.0, 98.0), (242.0, 92.4), (245.0, 96.6)], c);
    let c = ink("E");
    p.text(at(434.0, 92.0), Align2::CENTER_CENTER, "E", FontId::new(23.0 * u, FontFamily::Name(crate::label::MATH.into())), c);
    let i = label(p, "i", 12.5 * u, 0.0, BOLD);
    let w = i.w / 2.0;
    i.draw(p, at(457.0, 93.5) - vec2(w, 0.0), ink("i"));
    line(&[(487.0, 83.5), (473.5, 99.5), (488.5, 99.5)], 2.0, ink("∠"));
    p.add(Shape::closed_line([(500.5, 83.5), (507.5, 83.5), (507.5, 91.0), (511.0, 91.0), (504.0, 100.5), (497.0, 91.0), (500.5, 91.0)].iter().map(|q| at(q.0, q.1)).collect(), Stroke::new(1.8 * u, ink("⇩"))));
    fill(&[(523.5, 92.0), (538.0, 84.0), (538.0, 100.0)], ink("◀"));
    fill(&[(544.0, 85.0), (560.0, 85.0), (552.0, 99.5)], ink("▼"));
    fill(&[(564.5, 99.5), (572.5, 84.5), (580.5, 99.5)], ink("▲"));
    fill(&[(588.0, 84.0), (602.5, 92.0), (588.0, 100.0)], ink("▶"));
    tile(612.0, 22.0, ink("⏸"));
    line(&[(619.5, 86.0), (619.5, 98.0)], 3.0, paper);
    line(&[(626.5, 86.0), (626.5, 98.0)], 3.0, paper);
    // running on light
    let c = ink("☀");
    p.circle_filled(at(656.0, 91.5), 5.8 * u, c);
    for k in 0..8 {
        let d = Vec2::angled(k as f32 * std::f32::consts::TAU / 8.0);
        line(&[(656.0 + 7.6 * d.x, 91.5 + 7.6 * d.y), (656.0 + 11.0 * d.x, 91.5 + 11.0 * d.y)], 2.4, c);
    }
}
