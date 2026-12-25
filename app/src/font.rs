//! The dot letters of the LCD. The shapes are text pictures in the font folder,
//! so they can be read and changed with any editor.
use std::collections::HashMap;
use std::sync::OnceLock;

/// A picture made of dots. Row 0 is the baseline; rows above it are negative.
#[derive(Clone, Default, Debug)]
pub struct Pic {
    pub w: i32,
    /// rows from the top down to the baseline, which is included
    pub up: i32,
    pub down: i32,
    pub dots: Vec<(i32, i32)>,
    /// column, top row, bottom row, overwrite mode
    pub cursor: Option<(i32, i32, i32, bool)>,
}
impl Pic {
    pub fn h(&self) -> i32 {
        self.up + self.down
    }
    /// Draw another picture into this one, with its baseline start at (x, y)
    pub fn add(&mut self, o: &Pic, x: i32, y: i32) {
        self.w = self.w.max(x + o.w);
        self.up = self.up.max(o.up - y);
        self.down = self.down.max(o.down + y);
        self.dots.extend(o.dots.iter().map(|d| (d.0 + x, d.1 + y)));
        self.cursor = self.cursor.or(o.cursor.map(|c| (c.0 + x, c.1 + y, c.2 + y, c.3)));
    }
    pub fn fill(&mut self, x: std::ops::Range<i32>, y: std::ops::Range<i32>) {
        self.up = self.up.max(1 - y.start);
        self.down = self.down.max(y.end - 1);
        self.dots.extend(y.flat_map(|y| x.clone().map(move |x| (x, y))));
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Face {
    Large,
    Small,
    Tiny,
}
impl Face {
    /// Every letter takes the same width
    pub fn advance(self) -> i32 {
        if self == Face::Large { 11 } else { 6 }
    }
    pub fn height(self) -> i32 {
        match self { Face::Large => 12, Face::Small => 9, Face::Tiny => 7 }
    }
    /// Row of the fraction bar and of the minus sign
    pub fn axis(self) -> i32 {
        match self { Face::Large => -5, Face::Small => -4, Face::Tiny => -3 }
    }
}
struct Shape {
    pic: Pic,
    /// column under which Arabic dots are centred
    dot: i32,
    top: i32,
}
/// `from_top`: the number in the header counts rows above the baseline instead of below the picture
fn parse(file: &str, from_top: bool) -> HashMap<&str, Shape> {
    let mut out = HashMap::new();
    let mut lines = file.lines().peekable();
    while let Some(l) = lines.next() {
        let Some(head) = l.strip_prefix('@') else { continue };
        let mut head = head.split(' ');
        let name = head.next().unwrap();
        let mut numbers = head.filter_map(|x| x.parse::<i32>().ok());
        let n = numbers.next().unwrap_or(0);
        let mut rows = vec![];
        while let Some(r) = lines.next_if(|l| !l.starts_with('@')) {
            rows.push(r);
        }
        let w = rows.first().map_or(0, |r| r.len()) as i32;
        let top = if from_top { -n } else { 1 - n - rows.len() as i32 };
        let mut pic = Pic { w, up: 1 - top, down: top + rows.len() as i32 - 1, ..Pic::default() };
        for (y, r) in rows.iter().enumerate() {
            pic.dots.extend(r.bytes().enumerate().filter(|c| c.1 == b'#').map(|(x, _)| (x as i32, top + y as i32)));
        }
        out.insert(name, Shape { pic, dot: numbers.next().unwrap_or(w / 2), top });
    }
    out
}
fn shapes(i: usize) -> &'static HashMap<&'static str, Shape> {
    static ALL: OnceLock<[HashMap<&'static str, Shape>; 5]> = OnceLock::new();
    &ALL.get_or_init(|| {
        [parse(include_str!("../font/large.txt"), false), parse(include_str!("../font/small.txt"), false), parse(include_str!("../font/tiny.txt"), false),
            parse(include_str!("../font/arabic.txt"), true), parse(include_str!("../font/icons.txt"), false)]
    })[i]
}
pub fn glyph(face: Face, c: char) -> Option<&'static Pic> {
    let c = match c { '·' => '∙', '⌟' => '┘', c => c };
    let of = |f: Face| shapes(f as usize).get(c.encode_utf8(&mut [0; 4]) as &str).map(|s| &s.pic);
    // rare tiny letters borrow the small ones
    of(face).or_else(|| of(Face::Small).filter(|_| face == Face::Tiny))
}
/// Main menu picture, 36 × 20 dots
pub fn icon(key: &str) -> Option<&'static Pic> {
    shapes(4).get(key).map(|s| &s.pic)
}

/* ---------- Arabic ---------- */
pub fn is_arabic(s: &str) -> bool {
    s.chars().any(|c| ('\u{600}'..'\u{700}').contains(&c))
}
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    None,
    Above(u8),
    Below(u8),
    HamzaAbove,
    HamzaBelow,
}
/// Body when alone or last, body when first or in the middle, marks, and whether it joins the next letter
fn letter(c: char) -> Option<(&'static str, &'static str, Mark, bool)> {
    use Mark::*;
    Some(match c {
        'ا' => ("alef", "alef", None, false),
        'أ' => ("short", "short", HamzaAbove, false),
        'إ' => ("alef", "alef", HamzaBelow, false),
        'ب' => ("beh", "tooth", Below(1), true),
        'ت' => ("beh", "tooth", Above(2), true),
        'ث' => ("beh", "tooth", Above(3), true),
        'ن' => ("noon", "tooth", Above(1), true),
        'ي' => ("yeh", "tooth", Below(2), true),
        'ئ' => ("yeh", "tooth", HamzaAbove, true),
        'ى' => ("yeh", "yeh", None, false),
        'ج' => ("hah", "hah", Below(1), true),
        'ح' => ("hah", "hah", None, true),
        'خ' => ("hah", "hah", Above(1), true),
        'د' => ("dal", "dal", None, false),
        'ذ' => ("dal", "dal", Above(1), false),
        'ر' => ("reh", "reh", None, false),
        'ز' => ("reh", "reh", Above(1), false),
        'س' => ("seen", "seen", None, true),
        'ش' => ("seen", "seen", Above(3), true),
        'ص' => ("sad", "sad", None, true),
        'ض' => ("sad", "sad", Above(1), true),
        'ط' => ("tah", "tah", None, true),
        'ظ' => ("tah", "tah", Above(1), true),
        'ع' => ("ain", "ain", None, true),
        'غ' => ("ain", "ain", Above(1), true),
        'ف' => ("feh", "feh", Above(1), true),
        'ق' => ("qaf", "feh", Above(2), true),
        'ك' => ("kaf", "kaf", None, true),
        'ل' => ("lam", "lam", None, true),
        'م' => ("meem", "meem", None, true),
        'ه' => ("heh", "heh", None, true),
        'ة' => ("heh", "heh", Above(2), false),
        'و' => ("waw", "waw", None, false),
        'ؤ' => ("waw", "waw", HamzaAbove, false),
        'ء' => ("hamza", "hamza", None, false),
        _ => return Option::None,
    })
}
/// Draw an Arabic word, choosing the joined form of every letter
fn word(s: &[char]) -> Pic {
    let mut out = Pic::default();
    let mut right = 0; // letters are placed leftwards from here
    let mut joined = false;
    let mut i = 0;
    while i < s.len() {
        let mut n = 1;
        let (end, body, mark, joins) = match (s[i], s.get(i + 1)) {
            ('ل', Some('ا')) => { n = 2; ("la", "la", Mark::None, false) }
            ('ل', Some('أ')) => { n = 2; ("las", "las", Mark::HamzaAbove, false) }
            ('ل', Some('إ')) => { n = 2; ("la", "la", Mark::HamzaBelow, false) }
            (c, _) => letter(c).unwrap_or(("dash", "dash", Mark::None, false)),
        };
        i += n;
        let next = joins && i < s.len() && s[i] != 'ء';
        let (name, form) = match (joined, next) { (false, true) => (body, "i"), (true, true) => (body, "m"), (true, false) => (end, "f"), _ => (end, "s") };
        let all = shapes(3);
        let shape = &all[format!("{name}.{form}").as_str()];
        if !joined && right < 0 {
            right -= 1;
        }
        let x = right - shape.pic.w;
        out.add(&shape.pic, x, 0);
        let cx = x + shape.dot;
        let two = |cy: i32, n: u8, out: &mut Pic| {
            match n { 1 => out.fill(cx..cx + 1, cy..cy + 1), _ => { out.fill(cx - 1..cx, cy..cy + 1); out.fill(cx + 1..cx + 2, cy..cy + 1) } }
            if n == 3 {
                out.fill(cx..cx + 1, cy - 1..cy);
            }
        };
        match mark {
            Mark::None => {}
            Mark::Above(k) => {
                let y = match name { "noon" => -2, "reh" => -4, "tah" => -5, "heh" => -6, _ => shape.top.min(-2) - 3 }.max(-6);
                two(y, k, &mut out);
            }
            Mark::Below(k) => {
                let y = match (name, form) { ("hah", "s" | "f") => 1, ("hah", _) => 2, ("yeh", _) => 4, ("beh", _) => 2, _ => 3 };
                two(y, k, &mut out);
            }
            Mark::HamzaAbove | Mark::HamzaBelow => {
                // over the alef, which is the left stroke of lam-alef
                let x = if name.starts_with("la") { x } else { cx - 1 };
                let y = if mark == Mark::HamzaBelow { 2 } else { shape.top - 4 };
                out.fill(x..x + 2, y..y + 1);
                out.fill(x..x + 1, y + 1..y + 2);
                out.fill(x..x + 2, y + 2..y + 3);
            }
        }
        right = x;
        joined = next;
    }
    out.dots.iter_mut().for_each(|d| d.0 -= right);
    out.w = -right;
    out
}
/// A right-to-left line. Latin words and numbers inside it keep their own direction.
pub fn arabic(s: &str, latin: &dyn Fn(&str) -> Pic) -> Pic {
    let c: Vec<char> = s.chars().collect();
    let kind = |c: char| if letter(c).is_some() { 0 } else if " /-؟:".contains(c) { 1 } else { 2 };
    let mut parts: Vec<(Pic, i32)> = vec![];
    let mut i = 0;
    while i < c.len() {
        let mut j = i + 1;
        while kind(c[i]) != 1 && j < c.len() && kind(c[j]) == kind(c[i]) {
            j += 1;
        }
        parts.push(match (kind(c[i]), c[i]) {
            (0, _) => (word(&c[i..j]), 0),
            (1, ' ') => (Pic { w: 4, ..Pic::default() }, 0),
            (1, p) => (shapes(3)[match p { '/' => "slash.s", '-' => "dash.s", ':' => "colon.s", _ => "question.s" }].pic.clone(), 2),
            _ => (latin(&c[i..j].iter().collect::<String>()), 0),
        });
        i = j;
    }
    let mut x: i32 = parts.iter().map(|p| p.0.w + 2 * p.1).sum();
    let mut out = Pic { w: x, ..Pic::default() };
    for (p, gap) in parts {
        x -= p.w + gap;
        out.add(&p, x, 0);
        x -= gap;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glyph_files_are_complete() {
        for (name, ..) in "ابتثنيجحخدذرزسشصضطظعغفقكلمهةوؤءأإئ".chars().filter_map(letter) {
            for f in ["s", "f"] {
                assert!(name == "hamza" || shapes(3).contains_key(format!("{name}.{f}").as_str()), "{name}.{f}");
            }
        }
        for i in 1..=11 {
            assert_eq!(icon(&format!("{i:X}")).unwrap().w, 36);
        }
        // every written word must be drawable, joined or not
        assert!(arabic("فيزيائي-كيميائي ؟ 1~4", &|_| Pic::default()).w > 40);
        for c in "0123456789+−×÷=().,-√∠π°'\"!%ABCDEFMxyeinrPCθ∞<>≤≥".chars() {
            assert!(glyph(Face::Large, c).is_some() && glyph(Face::Small, c).is_some(), "{c}");
        }
    }
}
