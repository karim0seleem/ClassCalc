//! ClassCalc: a scientific calculator for teaching, as a native desktop window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod font;
mod label;
mod lcd;
mod skin;

use classcalc_core::calc::Calc;
use classcalc_core::display::Settings;
use classcalc_core::keys::{self, KEYS};
use eframe::egui::*;
use label::{centred, label, Label, BOLD, MATH, PEN};
use skin::grey;
use std::path::PathBuf;

/// Size of the calculator in its own units; everything scales with the window
const SIZE: Vec2 = vec2(773.0, 1292.0);
/// Size of a unit when the window opens
const SCALE: f32 = 0.67;

const DARK: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);
const YELLOW: Color32 = Color32::from_rgb(0xf5, 0xd8, 0x71);
const PINK: Color32 = Color32::from_rgb(0xe9, 0x83, 0x7b);
const SKY: Color32 = Color32::from_rgb(0x78, 0xaa, 0xfa);
const PURPLE: Color32 = Color32::from_rgb(0x9b, 0x82, 0xfa);
const BLUE: Color32 = Color32::from_rgb(0x5a, 0x78, 0xfa);
const GLASS: Color32 = Color32::from_rgb(0xd9, 0xe2, 0xd7);
/// The part of the glass that holds the dots, and signs that are off
const PAPER: Color32 = Color32::from_rgb(0xce, 0xd6, 0xcc);

#[derive(Default)]
struct Options {
    keys: String,
    shot: Option<PathBuf>,
    /// size of a unit, 0 for the usual one
    scale: f32,
}
struct Window {
    calc: Calc,
    saved: Settings,
    /// key pressed from the computer keyboard, highlighted briefly
    flash: Option<(&'static str, f64)>,
    shot: Option<PathBuf>,
    frames: u32,
    /// the LCD picture, and the dots, zoom and contrast it was made from
    lcd: Option<(TextureHandle, Vec<bool>, usize, u8)>,
}

fn settings_file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA").or(std::env::var_os("HOME"))?).join("ClassCalc").join("settings.txt"))
}
fn main() -> eframe::Result {
    // --keys "2 plus 3 eq" presses keys at start; --shot file.png saves a picture of the window and exits
    let mut o = Options::default();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--keys" => o.keys = args.next().unwrap_or_default(),
            "--shot" => o.shot = args.next().map(PathBuf::from),
            "--scale" => o.scale = args.next().and_then(|s| s.parse().ok()).unwrap_or(0.0),
            _ => {}
        }
    }
    let scale = if o.scale > 0.0 { o.scale } else { SCALE };
    let size = SIZE * scale;
    let viewport = ViewportBuilder::default().with_title("ClassCalc").with_inner_size(size).with_min_inner_size(SIZE * 0.25).with_clamp_size_to_monitor_size(true).with_icon(icon());
    eframe::run_native("ClassCalc", eframe::NativeOptions { viewport, centered: true, ..Default::default() }, Box::new(move |cc| {
        fonts(&cc.egui_ctx);
        Ok(Box::new(Window::new(o)))
    }))
}
/// The calculator in small, for the title bar and the taskbar
fn icon() -> IconData {
    let mut r = png::Decoder::new(std::io::Cursor::new(include_bytes!("../icon/window.png"))).read_info().expect("window.png");
    let mut rgba = vec![0; r.output_buffer_size().expect("window.png")];
    let size = r.next_frame(&mut rgba).expect("window.png");
    IconData { rgba, width: size.width, height: size.height }
}
/// Use the Windows fonts, which cover Arabic and mathematical symbols; nothing is bundled
fn fonts(ctx: &Context) {
    let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into())).join("Fonts");
    let mut f = FontDefinitions::default();
    for (i, name) in ["bahnschrift.ttf", "seguisb.ttf", "seguisym.ttf", "cambria.ttc"].iter().enumerate() {
        if let Ok(data) = std::fs::read(dir.join(name)) {
            f.font_data.insert(name.to_string(), FontData::from_owned(data).into());
            f.families.get_mut(&FontFamily::Proportional).unwrap().insert(i.min(f.font_data.len()), name.to_string());
        }
    }
    // slanted letters for the variables on the keys
    let mut math = f.families[&FontFamily::Proportional].clone();
    if let Ok(data) = std::fs::read(dir.join("timesbi.ttf")) {
        f.font_data.insert(MATH.into(), FontData::from_owned(data).into());
        math.insert(0, MATH.into());
    }
    f.families.insert(FontFamily::Name(MATH.into()), math);
    // the signs above the LCD
    let mut narrow = f.families[&FontFamily::Proportional].clone();
    if let Ok(data) = std::fs::read(dir.join("ARIALNB.TTF")) {
        f.font_data.insert("narrow".into(), FontData::from_owned(data).into());
        narrow.insert(0, "narrow".into());
    }
    f.families.insert(FontFamily::Name("narrow".into()), narrow);
    ctx.set_fonts(f);
}

impl Window {
    fn new(o: Options) -> Self {
        let mut calc = Calc::default();
        if o.shot.is_none() {
            if let Some(s) = settings_file().and_then(|f| std::fs::read_to_string(f).ok()) {
                calc.set = Settings::from_text(&s);
            }
        }
        let mut w = Window { saved: calc.set, calc, flash: None, shot: o.shot, frames: 0, lcd: None };
        for k in o.keys.split_whitespace() {
            let (prefix, id) = k.split_once(':').unwrap_or(("", k));
            match prefix {
                "S" => w.press("shift"),
                "A" => w.press("alpha"),
                _ => {}
            }
            // "120" presses 1, 2, 0
            let digits = id.bytes().all(|b| b.is_ascii_digit());
            let ids = if digits { id.split("").filter(|d| !d.is_empty()).collect() } else { vec![id] };
            for k in ids.into_iter().filter_map(keys::key) {
                w.press(k.id);
            }
        }
        w
    }
    fn press(&mut self, id: &'static str) {
        self.calc.press(id);
        if self.calc.set != self.saved && self.shot.is_none() {
            self.saved = self.calc.set;
            if let Some(f) = settings_file() {
                // settings are a convenience: the calculator still works if they cannot be saved
                let _ = std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(&f, self.saved.to_text()));
            }
        }
    }
    fn keyboard(&mut self, ui: &Ui) {
        let now = ui.input(|i| i.time);
        let mut hits: Vec<(bool, &'static str)> = vec![];
        ui.input(|i| for e in &i.events {
            match e {
                Event::Text(t) => for c in t.chars() {
                    let c = match c { '٠'..='٩' => char::from(b'0' + (c as u32 - 0x660) as u8), c => c };
                    let id = match c {
                        '+' => "plus", '-' => "minus", '*' => "times", '/' => "divide", '.' => "dot", '(' => "lparen", ')' => "rparen", '^' => "powk",
                        's' => "sin", 'c' => "cos", 't' => "tan", 'l' => "ln", 'r' => "sqrt", 'f' => "frac", 'x' => "xkey",
                        'p' => { hits.push((true, "exp")); continue }
                        '!' => { hits.push((true, "inv")); continue }
                        ',' => { hits.push((true, "rparen")); continue }
                        '=' => "eq",
                        _ => match KEYS.iter().find(|k| c.is_ascii_digit() && k.id.len() == 1 && k.id.starts_with(c)) { Some(k) => k.id, None => continue },
                    };
                    hits.push((false, id));
                },
                Event::Key { key, pressed: true, .. } => {
                    let id = match key {
                        Key::Enter => "eq", Key::Backspace | Key::Delete => "del", Key::Escape => "ac", Key::ArrowUp => "up", Key::ArrowDown => "down", Key::ArrowLeft => "left", Key::ArrowRight => "right",
                        Key::F1 => "shift", Key::F2 => "alpha", Key::F3 => "menu", Key::F4 => "optn",
                        _ => continue,
                    };
                    hits.push((false, id));
                }
                _ => {}
            }
        });
        for (shift, id) in hits {
            if shift {
                self.press("shift");
            }
            self.press(id);
            self.flash = Some((id, now));
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
    }
}
impl Window {
    fn draw(&mut self, ui: &mut Ui) {
        self.keyboard(ui);
        let all = ui.max_rect();
        ui.painter().rect_filled(all, 0.0, grey(0x4d));
        let u = (all.width() / SIZE.x).min(all.height() / SIZE.y);
        let o = all.center() - SIZE * u / 2.0;
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(x, y) * u, vec2(w, h) * u);
        self.body(ui, u, &at);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250)); // cursor blink
        if self.shot.is_some() {
            self.screenshot(ui.ctx());
        }
    }
}
/// How the pair of legends above a key is placed: distance from its left and right edges
fn legend_margins(id: &str) -> (f32, f32) {
    match id {
        "integral" => (14.0, 7.0),
        "rparen" | "mplus" => (8.0, 4.0),
        "del" => (7.0, 5.0),
        "dot" => (-2.0, -5.0),
        "exp" => (12.0, 10.0),
        "eng" => (12.0, 4.0),
        "calc" | "dms" => (0.0, 3.0),
        "sd" => (0.0, -2.0),
        _ => (3.0, 1.0),
    }
}
impl Window {
    /// Coordinates are those of the picture the layout follows
    fn body(&mut self, ui: &mut Ui, u: f32, at: &dyn Fn(f32, f32, f32, f32) -> Rect) {
        let p = ui.painter().clone();
        let point = |x: f32, y: f32| at(x, y, 0.0, 0.0).min;
        label(&p, "ClassCalc", 26.0 * u, 1.7, 2.5).draw(&p, point(54.0, 20.0), Color32::WHITE);
        let name = label(&p, "EL-WAZIR CALCULATOR", 21.0 * u, 3.0, PEN);
        let x = name.w;
        name.draw(&p, point(718.0, 20.0) - vec2(x, 0.0), PINK);

        p.rect_filled(at(53.0, 53.0, 665.0, 272.0), 42.0 * u, grey(0x14));
        self.screen(ui, u, at);

        // key, place, middle of its legend
        let mut place: Vec<(&'static str, Rect, f32)> = vec![];
        for (id, x) in [("shift", 107.0), ("alpha", 204.0), ("menu", 566.5), ("on", 664.0)] {
            place.push((id, at(x - 40.0, 355.0, 80.0, 80.0), 339.5));
        }
        for ((y, legend), ids) in [(495.0, 480.0), (587.0, 570.5), (679.0, 661.5), (771.0, 757.0)].into_iter().zip([["optn", "calc", "", "", "integral", "xkey"], ["frac", "sqrt", "square", "powk", "logk", "ln"], ["neg", "dms", "inv", "sin", "cos", "tan"], ["sto", "eng", "lparen", "rparen", "sd", "mplus"]]) {
            for (col, id) in ids.into_iter().enumerate().filter(|x| !x.1.is_empty()) {
                place.push((id, at(67.0 + 109.4 * col as f32, y, 91.0, 53.5), legend));
            }
        }
        for ((y, legend), ids) in [(869.0, 851.5), (976.5, 961.0), (1084.0, 1068.5), (1191.5, 1177.5)].into_iter().zip([["7", "8", "9", "del", "ac"], ["4", "5", "6", "times", "divide"], ["1", "2", "3", "plus", "minus"], ["0", "dot", "exp", "ans", "eq"]]) {
            for (col, id) in ids.into_iter().enumerate() {
                place.push((id, at([68.0, 199.0, 330.5, 460.0, 591.0][col], y, 112.0, 76.5), legend));
            }
        }
        for (id, x, y, w, h) in [("up", 335.0, 350.0, 102.0, 60.0), ("left", 256.0, 396.0, 76.0, 88.0), ("right", 440.0, 396.0, 76.0, 88.0), ("down", 335.0, 470.0, 102.0, 60.0)] {
            place.push((id, at(x, y, w, h), 0.0));
        }
        let now = ui.input(|i| i.time);
        let mut hit = None;
        let mut side = None;
        for (id, r, legend) in place {
            let k = keys::key(id).unwrap();
            let b = ui.interact(r, Id::unique(id), Sense::click());
            let flash = self.flash.is_some_and(|(f, t)| f == id && now - t < 0.15);
            let down = b.is_pointer_button_down_on() || flash;
            if b.clicked() {
                hit = Some(k.id);
            }
            if matches!(id, "up" | "down" | "left" | "right") {
                side = side.or(Some(id).filter(|_| down));
                continue;
            }
            let touched = |c: Color32| if down { c.lerp_to_gamma(Color32::BLACK, 0.25) } else if b.hovered() { c.lerp_to_gamma(if c == grey(0xeb) { Color32::BLACK } else { Color32::WHITE }, 0.08) } else { c };
            let round = matches!(id, "shift" | "alpha" | "menu" | "on");
            if round {
                let lit = (id == "shift" && self.calc.shift) || (id == "alpha" && self.calc.alpha);
                p.circle_filled(r.center(), 40.0 * u, if !lit { grey(0x33) } else if id == "shift" { YELLOW } else { PINK });
                p.circle_filled(r.center(), 32.0 * u, touched(grey(0x99)));
            } else {
                let big = r.height() > 60.0 * u;
                let (face, ink) = if !big { (grey(0x12), Color32::WHITE) } else if matches!(id, "del" | "ac") { (BLUE, Color32::WHITE) } else { (grey(0xeb), DARK) };
                let c = |wide: bool| ((if wide { 31.0 } else { 10.0 }) * u).round() as u8;
                let radius = CornerRadius { nw: c(matches!(id, "optn" | "7")), ne: c(matches!(id, "xkey" | "ac")), sw: c(matches!(id, "sto" | "0")), se: c(matches!(id, "mplus" | "eq")) };
                p.rect_filled(r, radius, if down && !big { grey(0x2c) } else { touched(face) });
                let size = match id { "del" | "ac" => 36.0, "exp" | "ans" => 35.0, _ if big => 40.0, "optn" | "calc" => 23.5, "xkey" => 22.0, _ => 22.0 } * u;
                centred(&p, k.label, size, r.center() + vec2(0.0, if k.label == "x" { -1.0 * u } else { 0.0 }), r.width() - 6.0 * u, if big { PEN } else { 1.75 }, ink);
            }
            // legends above the key: its own name if round, SHIFT, ALPHA, then the Base-N name
            let own = if round { k.label } else { "" };
            let first = match id { "shift" => YELLOW, "alpha" => PINK, _ => Color32::WHITE };
            let second = if k.alpha.1 == "i" { PURPLE } else { PINK };
            let y = point(0.0, legend).y;
            let mut above: Vec<(Label, Color32)> = [(own, first), (k.shift.1, YELLOW), (k.alpha.1, second), (k.extra, SKY)].into_iter().filter(|x| !x.0.is_empty())
                .map(|(s, c)| (label(&p, s, 14.5 * u, if s.len() > 6 { 1.6 } else { 2.0 }, BOLD), c)).collect();
            let hex = matches!(id, "neg" | "dms" | "inv" | "sin" | "cos" | "tan");
            if round && above.len() == 2 {
                // two names of one key, side by side
                let mut x = r.center().x - (above[0].0.w + above[1].0.w + 7.0 * u) / 2.0;
                for (l, c) in above {
                    let w = l.w;
                    l.draw(&p, pos2(x, y), c);
                    x += w + 7.0 * u;
                }
            } else if above.len() == 2 {
                let (left, right) = legend_margins(id);
                let (l2, c2) = above.pop().unwrap();
                let (l1, c1) = above.pop().unwrap();
                l1.draw(&p, pos2(r.left() + left * u, y), c1);
                let x = if hex { r.right() - 21.0 * u - l2.w / 2.0 } else { r.right() - right * u - l2.w };
                l2.draw(&p, pos2(x, y), c2);
            } else if let Some((l, c)) = above.pop() {
                let x = r.center().x - l.w / 2.0;
                l.draw(&p, pos2(x, y), c);
            }
            // brackets that tie a legend to its key
            let tie = if hex { Some((r.right() - 38.5 * u, r.right() - 4.0 * u, SKY)) } else if id == "eng" { Some((r.left() + 3.0 * u, r.left() + 38.5 * u, PURPLE)) } else { None };
            if let Some((a, b, c)) = tie {
                let top = r.top() - 14.5 * u;
                for (x, d) in [(a, 8.5), (b, -8.5)] {
                    p.add(Shape::line(vec![pos2(x + d * u, top), pos2(x, top), pos2(x, r.top())], Stroke::new(2.6 * u, c)));
                }
            }
        }
        skin::pad(&p, point(385.5, 439.5), u, side);
        if let Some(id) = hit {
            self.press(id);
        }
    }

    fn screen(&mut self, ui: &mut Ui, u: f32, at: &dyn Fn(f32, f32, f32, f32) -> Rect) {
        let off = self.calc.off;
        ui.painter().rect_filled(at(83.0, 69.0, 605.0, 241.5), 17.0 * u, GLASS);
        let paper = at(97.5, 107.5, 573.0, 190.5);
        ui.painter().rect_filled(paper, 0.0, PAPER);
        let blink = self.shot.is_some() || (ui.input(|i| i.time) * 2.0) as i64 % 2 == 0;
        let l = lcd::show(&self.calc, blink);
        let status = self.calc.status();
        let on = |s: &str| !off && match s { "▲" => l.up, "▼" => l.down, "☀" => true, _ => status.contains(&s) };
        skin::signs(ui.painter(), u, &|x, y| at(x, y, 0.0, 0.0).min, &on, GLASS, PAPER);
        let p = ui.painter().with_clip_rect(paper);
        // whole screen pixels for each dot where that wastes little room
        let ppp = ui.ctx().pixels_per_point();
        let rows = lcd::H - lcd::STRIP;
        let mut d = (paper.width() / lcd::W as f32).min(paper.height() / rows as f32) * ppp;
        if d >= 2.0 && d.fract() < 0.1 {
            d = d.floor();
        }
        let zoom = d.ceil().max(1.0) as usize;
        let contrast = self.calc.set.contrast;
        if self.lcd.as_ref().is_none_or(|s| s.1 != l.on || s.2 != zoom || s.3 != contrast) {
            let ink = Color32::BLACK.gamma_multiply((0.55 + 0.15 * contrast as f32).min(1.0));
            let (w, h, top) = (lcd::W as usize, rows as usize, lcd::STRIP as usize);
            let px = (0..h * zoom).flat_map(|y| (0..w * zoom).map(move |x| (x, y))).map(|(x, y)| if l.on[(top + y / zoom) * w + x / zoom] { ink } else { Color32::TRANSPARENT }).collect();
            let img = ColorImage::new([w * zoom, h * zoom], px);
            let tex = match self.lcd.take() {
                Some((mut t, ..)) => { t.set(img, TextureOptions::LINEAR); t }
                None => ui.ctx().load_texture("lcd", img, TextureOptions::LINEAR),
            };
            self.lcd = Some((tex, l.on.clone(), zoom, contrast));
        }
        let size = vec2(lcd::W as f32, rows as f32) * d / ppp;
        let corner = ((paper.center() - size / 2.0).to_vec2() * ppp).round() / ppp;
        let r = Rect::from_min_size(corner.to_pos2(), size);
        if let Some(s) = &self.lcd {
            p.image(s.0.id(), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
        }
        let mut picked = None;
        for ([x, y, w, h], hit) in &l.hits {
            let c = Rect::from_min_size(r.min + vec2(*x as f32, (*y - lcd::STRIP) as f32) * d / ppp, vec2(*w as f32, *h as f32) * d / ppp);
            let b = ui.interact(c, Id::unique(("lcd", x, y)), Sense::click());
            if b.hovered() {
                p.rect_filled(c, 0.0, Color32::BLACK.gamma_multiply(0.08));
            }
            if b.clicked() {
                picked = Some(*hit);
            }
        }
        match picked {
            Some(lcd::Hit::Item(i)) => self.calc.pick(i),
            Some(lcd::Hit::Cell(r, c)) => self.calc.select(r, c),
            None => {}
        }
    }

    fn screenshot(&mut self, ctx: &Context) {
        self.frames += 1;
        ctx.request_repaint();
        // wait a few frames so that fonts and layout have settled
        if self.frames != 4 {
            return;
        }
        let (path, ctx2) = (self.shot.clone().unwrap(), ctx.clone());
        ctx.request_screenshot(move |img| {
            if let Err(e) = save_png(&path, &img) {
                eprintln!("could not save {}: {e}", path.display());
            }
            ctx2.send_viewport_cmd(ViewportCommand::Close);
            ctx2.request_repaint();
        });
    }
}
fn save_png(path: &std::path::Path, img: &ColorImage) -> Result<(), Box<dyn std::error::Error>> {
    let bytes: Vec<u8> = img.pixels().iter().flat_map(|p| p.to_array()).collect();
    let mut e = png::Encoder::new(std::fs::File::create(path)?, img.resolution()[0] as u32, img.resolution()[1] as u32);
    e.set_color(png::ColorType::Rgba);
    e.write_header()?.write_image_data(&bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use classcalc_core::calc::Frame;

    struct Bench {
        ctx: Context,
        w: Window,
        time: f64,
    }
    impl Bench {
        fn new(size: Vec2) -> (Self, Rect) {
            // a picture path keeps the test away from the saved settings
            let mut w = Window::new(Options { shot: Some(PathBuf::from("unused")), ..Options::default() });
            w.frames = 100;
            let mut b = Bench { ctx: Context::default(), w, time: 0.0 };
            let screen = Rect::from_min_size(Pos2::ZERO, size);
            b.frame(screen, vec![]);
            (b, screen)
        }
        fn frame(&mut self, screen: Rect, events: Vec<Event>) {
            self.time += 0.05;
            let input = RawInput { screen_rect: Some(screen), time: Some(self.time), events, ..Default::default() };
            let w = &mut self.w;
            self.ctx.run_ui(input, |ui| w.draw(ui)).textures_delta.clear();
        }
        /// Move, press and release over separate frames, at a point in calculator units
        fn click(&mut self, screen: Rect, x: f32, y: f32) {
            let u = (screen.width() / SIZE.x).min(screen.height() / SIZE.y);
            let pos = screen.center() + (vec2(x, y) - SIZE / 2.0) * u;
            let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            self.frame(screen, vec![Event::PointerMoved(pos)]);
            self.frame(screen, vec![button(true)]);
            self.frame(screen, vec![button(false)]);
        }
        fn result(&self) -> String {
            match self.w.calc.frame() {
                Frame::Calc { result: Some(r), .. } => r.plain(),
                Frame::Main { name, .. } => name,
                Frame::Menu { items, .. } => items[0].2.clone(),
                _ => String::new(),
            }
        }
    }
    #[test]
    fn mouse_works_at_any_window_size() {
        for size in [SIZE, SIZE * SCALE, vec2(300.0, 420.0), vec2(1500.0, 1000.0)] {
            let (mut b, s) = Bench::new(size);
            for (x, y) in [(124.0, 907.0), (516.0, 1014.0), (255.0, 907.0), (647.0, 1230.0)] {
                b.click(s, x, y); // 7 × 8 =
            }
            assert_eq!(b.result(), "56");
            b.click(s, 566.0, 395.0); // MENU
            assert_eq!(b.result(), "عمليات حسابية");
            b.click(s, 600.0, 195.0); // fifth tile in the Arabic layout: vectors
            assert_eq!(b.result(), "VctA");
            b.click(s, 566.0, 395.0);
            // round the main menu with the arrow pad and back to the first tile
            let mut names = vec![b.result()];
            for (x, y) in [(386.0, 500.0), (290.0, 440.0), (480.0, 440.0), (386.0, 385.0)] {
                b.click(s, x, y);
                names.push(b.result());
            }
            assert!(names[1] != names[0] && names[2] != names[1], "{names:?}");
            assert_eq!((&names[3], &names[4]), (&names[1], &names[0]));
        }
    }
    #[test]
    fn the_icon_can_be_read() {
        let i = icon();
        assert_eq!(i.rgba.len(), (i.width * i.height * 4) as usize);
    }
    #[test]
    fn keyboard_works() {
        let (mut b, s) = Bench::new(SIZE * SCALE);
        for c in ["s", "3", "0", ")"] {
            b.frame(s, vec![Event::Text(c.into())]);
        }
        b.frame(s, vec![Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        assert_eq!(b.result(), "1/2");
    }
}
