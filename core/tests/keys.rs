//! Drives the calculator through its keys, as a student would.
use classcalc_core::calc::*;
use classcalc_core::display::*;
use classcalc_core::engine::*;
use classcalc_core::keys::KEYS;
use classcalc_core::num::Angle;

fn new() -> Calc {
    let mut c = Calc::default();
    c.set.arabic = false;
    c
}
/// "S:sin" is SHIFT then sin, "A:neg" is ALPHA then (−), "120" types digits
fn keys(c: &mut Calc, seq: &str) {
    for k in seq.split_whitespace() {
        if k.bytes().all(|b| b.is_ascii_digit()) {
            for d in k.chars() {
                c.press(&d.to_string());
            }
            continue;
        }
        let id = match k.split_once(':') {
            Some((p, id)) => { c.press(if p == "S" { "shift" } else { "alpha" }); id }
            None => k,
        };
        assert!(KEYS.iter().any(|x| x.id == id), "no key {id}");
        c.press(id);
    }
}
/// The LCD letters as ordinary ones
fn screen(c: &Calc) -> String {
    let mut out = String::new();
    for ch in raw(c).replace("⏨", "×10^").chars() {
        out.push(match ch {
            'ⅈ' => 'i', 'ⅹ' => 'x', '𝑦' => 'y', '−' => '-',
            '⁻' => '-', '⁰' => '0', '¹' => '1', '²' | '³' if out.contains("×10^") => if ch == '²' { '2' } else { '3' },
            '⁴'..='⁹' if out.contains("×10^") => char::from(b'4' + (ch as u32 - '⁴' as u32) as u8),
            '\u{e011}'..='\u{e016}' => char::from(b'A' + (ch as u32 - 0xe011) as u8),
            c => c,
        });
    }
    out
}
fn raw(c: &Calc) -> String {
    match c.frame() {
        Frame::Off => "off".into(),
        Frame::Calc { expr, result, tag, .. } => result.map_or(expr.plain(), |r| tag.to_string() + &r.plain()),
        Frame::Notice { message, .. } => message,
        Frame::Memory(v) => v.iter().map(|x| format!("{}={}", x.0, x.1.plain())).collect::<Vec<_>>().join(" "),
        Frame::Menu { heads, items, .. } => format!("{} {}", heads.join(" "), items.iter().map(|i| format!("{}:{}", i.1, i.2)).collect::<Vec<_>>().join(" ")),
        Frame::Lines { lines, .. } => lines.iter().map(Rich::plain).collect::<Vec<_>>().join(" | "),
        Frame::Ask { name, .. } => format!("{name}?"),
        Frame::Grid { rows, bottom, .. } => rows.iter().map(|r| r.cells.iter().map(|c| c.2.clone()).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";") + " = " + &bottom.plain(),
        Frame::Fill { rows, .. } => rows.iter().map(|r| r.0.clone() + &r.1.plain()).collect::<Vec<_>>().join(" "),
        Frame::Main { name, .. } => name,
        Frame::Answer { head, value, .. } => head.iter().chain([&value]).map(Rich::plain).collect::<Vec<_>>().join(" "),
        Frame::Values { title, rows, .. } => title + &rows.iter().map(|r| format!(" {}={}", r.0, r.1)).collect::<String>(),
    }
}
fn check(cases: &[(&str, &str)]) {
    let mut bad = vec![];
    for (seq, want) in cases {
        let mut c = new();
        keys(&mut c, seq);
        let mut got = screen(&c);
        // = goes on to the next answer
        while matches!(c.frame(), Frame::Answer { .. }) {
            keys(&mut c, "eq");
            if matches!(c.frame(), Frame::Answer { .. }) {
                got += &(" | ".to_string() + &screen(&c));
            }
        }
        if got != *want {
            bad.push(format!("{seq}\n    got  {got}\n    want {want}"));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

#[test]
fn arithmetic() {
    check(&[
        ("2 plus 3 times 4 eq", "14"),
        ("frac 1 down 3 right plus frac 1 down 6 eq", "1/2"),
        ("3 frac 4 eq", "3/4"),
        ("1 frac 8 eq sd", "0.125"),
        ("1 frac 8 eq sd sd", "1/8"),
        ("0 dot 1 plus 0 dot 2 eq sd", "0.3"),
        ("sqrt 8 eq", "2√2"),
        ("1 divide sqrt 2 eq", "√2/2"),
        ("1 divide lparen 1 plus sqrt 2 right rparen eq", "-1+√2"),
        ("neg 3 square eq", "-9"),
        ("lparen neg 3 rparen square eq", "9"),
        ("1 divide 2 S:exp eq", "0.1591549431"),
        ("2 S:exp eq", "2π"),
        ("5 S:inv eq", "120"),
        ("10 S:divide 3 eq", "120"),
        ("5 S:times 2 eq", "20"),
        ("2 powk 10 eq", "1024"),
        ("2 powk 40 eq", "1.099511628×10^12"),
        ("S:sqrt neg 8 eq", "-2"),
        ("S:powk 4 right 81 eq", "3"),
        ("logk 2 right 8 eq", "3"),
        ("S:neg 1000 eq", "3"),
        ("3 exp 5 times 2 eq", "600000"),
        ("6 dot 02 exp 23 eq", "6.02×10^23"),
        ("1 divide 1000 eq sd", "1×10^-3"),
        ("200 times 5 S:ans eq", "10"),
        ("S:frac 1 right 1 right 2 eq", "3/2"),
        ("7 frac 3 eq S:sd", "21/3"),
        ("6 times 7 eq plus 8 eq", "50"),
        ("360 eq S:dms", "2^3×3^2×5"),
        ("12345 eq eng", "12.345×10^3"),
        ("12345 eq eng eng", "12345×10^0"),
        ("2 dms 30 dms eq", "2°30'0\""),
        ("2 dot 5 eq dms", "2°30'0\""),
        ("S:eq", ""),
        ("1 frac 3 S:eq", "0.3333333333"),
    ]);
}
#[test]
fn functions() {
    check(&[
        ("sin 30 rparen eq", "1/2"),
        ("sin 45 eq", "√2/2"),
        ("cos 75 eq", "√6-√2/4"),
        ("tan 90 eq", "Math ERROR"),
        ("S:sin 0 dot 5 eq", "30"),
        ("S:menu 2 2 sin S:exp divide 6 eq", "1/2"),
        ("S:menu 2 2 S:tan 1 eq", "1/4π"),
        ("integral xkey square right 0 right 3 eq", "9"),
        ("S:integral xkey powk 3 right right 2 eq", "12"),
        ("S:xkey xkey right 1 right 100 eq", "5050"),
        ("optn optn 1 12 S:rparen 18 eq", "6"),
        ("optn optn 2 12 S:rparen 18 eq", "36"),
        ("17 optn optn down 1 5 eq", "3, R=2"),
        ("optn 1 1 0 eq", "0"),
        ("1 S:8 1 1 eq", "127/50"),
        ("S:7 down 1 1 eq sd", "9.80665"),
        ("S:plus 3 S:rparen 4 eq", "r=5,θ=53.13010235"),
        ("S:minus 2 S:rparen 60 eq", "x=1,y=1.732050808"),
        ("5 optn 3 6 eq", "5000"),
    ]);
}
#[test]
fn memory_and_editing() {
    check(&[
        ("7 sto neg A:neg times 3 eq", "21"),
        ("5 mplus 4 mplus A:mplus eq", "9"),
        ("5 mplus 4 S:mplus A:mplus eq", "1"),
        ("1 divide 0 eq", "Math ERROR"),
        ("2 plus times eq", "Syntax ERROR"),
        ("1 divide 0 eq right del 4 eq sd", "0.25"),
        ("1 plus 1 eq ac 2 plus 2 eq up", "2"),
        ("1 plus 1 eq ac up", "2"),
        ("12 del 3 eq", "13"),
        ("12 del A:del eq", "12"),
        ("123 ac A:del eq", "123"),
        ("2 A:rparen plus 1 calc 5 eq eq", "11"),
        ("1 A:integral 2 eq eq", "2"),
        ("xkey square A:calc 2 S:calc 1 eq eq", "x^2=2 | x= 1.414213562 | L-R= 0"),
        ("A:neg xkey A:calc 6 S:calc 2 eq 1 eq eq", "Ax=6 | x= 3 | L-R= 0"),
        ("S:menu 3 1 4 2 divide 3 eq sd", "0.6667"),
        ("S:menu 3 2 3 2 divide 3 eq sd", "6.67×10^-1"),
        ("S:ac 1", "off"),
        ("S:ac on 1 plus 1 eq", "2"),
        ("S:optn", "QR is not available"),
    ]);
}
#[test]
fn complex_and_base() {
    check(&[
        ("menu 2 lparen 1 plus A:eng rparen square eq", "2i"),
        ("menu 2 2 S:eng 90 eq", "2i"),
        ("menu 2 sqrt neg 4 eq", "2i"),
        ("menu 2 A:eng mplus A:eng mplus A:mplus eq", "2i"),
        ("menu 2 optn 1 1 plus A:eng eq", "45"),
        ("menu 2 1 plus A:eng eq optn down 1 eq", "√2∠45"),
        ("menu 3 powk neg tan eq", "[Hex]000000AF"),
        ("menu 3 powk neg tan eq square", "[Dec]175"),
        ("menu 3 powk neg tan eq logk", "[Bin]0000 0000 0000 0000\n0000 0000 1010 1111"),
        ("menu 3 neg 1 eq powk", "Syntax ERROR"),
        ("menu 3 0 minus 1 eq powk", "[Hex]FFFFFFFF"),
        ("menu 3 12 optn 3 10 eq", "[Dec]8"),
        ("menu 3 optn down 2 neg tan eq", "[Dec]175"),
        ("menu 3 40000 eq logk", "[Bin]0000 0000 0000 0000\n1001 1100 0100 0000"),
        ("menu 3 optn 1 1 rparen eq powk", "[Hex]FFFFFFFF"),
    ]);
}
#[test]
fn matrices_and_vectors() {
    let m = "menu 4 1 2 2 1 eq 2 eq 3 eq 4 eq ac optn";
    let v = "menu 5 1 2 1 eq 2 eq ac optn";
    check(&[
        (&format!("{m} down 2 optn 3 eq"), "-2"),
        (&format!("{m} 3 inv eq"), "-2,1;1.5,-0.5 = -2"),
        (&format!("{m} 3 square eq"), "7,10;15,22 = 7"),
        (&format!("{m} down 3 optn 3 eq"), "1,3;2,4 = 1"),
        (&format!("{m} 3 square eq times 2 eq"), "14,20;30,44 = 14"),
        (&format!("{m} 4 eq"), "Dimension ERROR"),
        (&format!("{v} 3 optn down 2 optn 3 eq"), "5"),
        (&format!("{v} 3 times optn 3 eq"), "0;0;0 = 0"),
    ]);
}
#[test]
fn statistics() {
    let mut c = new();
    keys(&mut c, "menu 6 1 1 eq 2 eq 3 eq 4 eq 5 eq optn 3");
    let s = c.stats.clone().unwrap();
    for (k, v) in [("x̄", 3.0), ("Σx²", 55.0), ("Q1", 1.5), ("Med", 3.0), ("Q3", 4.5), ("n", 5.0), ("s²x", 2.5)] {
        assert_eq!(s.value(k).unwrap(), v, "{k}");
    }
    let reg = "menu 6 2 1 eq 2 eq 3 eq up up up right 3 eq 5 eq 7 eq";
    check(&[
        (&format!("{reg} optn 4"), "y=a+bx a=1 b=2 r=1"),
        (&format!("{reg} ac 10 optn down 4 5 eq"), "21"),
        ("menu 6 1 1 eq 2 eq 3 eq ac optn down 4 1 0 rparen eq", "0.5"),
        ("menu 6 1 1 eq 3 eq up optn 2 1 2 eq optn 3", " x̄=2 Σx=6 Σx²=14 σ²x=0.6666666667 σx=0.8164965809 s²x=1"),
    ]);
}
#[test]
fn equations() {
    check(&[
        ("menu 9 1 2 1 eq 2 eq 8 eq 3 eq neg 1 eq 3 eq eq", "x= 2 | y= 3"),
        ("menu 9 1 2 1 eq 1 eq 1 eq 1 eq 1 eq 2 eq eq", "No Solution"),
        ("menu 9 1 2 1 eq 1 eq 1 eq 1 eq 1 eq 1 eq eq", "Infinite Solution"),
        ("menu 9 1 3 1 eq 1 eq 1 eq 6 eq 1 eq neg 1 eq 1 eq 2 eq 1 eq 1 eq neg 1 eq 0 eq eq", "x= 1 | y= 2 | z= 3"),
        ("menu 9 2 2 1 eq neg 5 eq 6 eq eq", "ax²+bx+c=0 x₁= 3 | ax²+bx+c=0 x₂= 2 | Min of y=ax²+bx+c x= 5/2 | Min of y=ax²+bx+c y= -1/4"),
        ("menu 9 2 2 1 eq 0 eq 1 eq eq", "ax²+bx+c=0 x₁= i | ax²+bx+c=0 x₂= -i | Min of y=ax²+bx+c x= 0 | Min of y=ax²+bx+c y= 1"),
        ("menu 9 2 3 1 eq neg 6 eq 11 eq neg 6 eq eq", "ax³+bx²+cx+d=0 x₁= 1 | ax³+bx²+cx+d=0 x₂= 3 | ax³+bx²+cx+d=0 x₃= 2"),
        ("menu 9 2 4 1 eq 0 eq neg 5 eq 0 eq 4 eq eq", "ax⁴+bx³+∙∙∙+e=0 x₁= 2 | ax⁴+bx³+∙∙∙+e=0 x₂= 1 | ax⁴+bx³+∙∙∙+e=0 x₃= -1 | ax⁴+bx³+∙∙∙+e=0 x₄= -2"),
        ("menu neg 2 2 1 eq 0 eq neg 4 eq eq", "a<x<b -2<x<2"),
        ("menu neg 2 3 1 eq 0 eq neg 4 eq eq", "x≤a,b≤x x≤-2,2≤x"),
        ("menu neg 2 4 1 eq 0 eq 0 eq eq", "x=a x=0"),
        ("menu neg 2 3 1 eq 0 eq 0 eq eq", "All Real Numbers"),
        ("menu neg 2 2 1 eq 0 eq 1 eq eq", "No Solution"),
        ("menu dms 2 3 eq 4 eq 6 eq eq", "X= 8"),
        ("menu dms 1 1 eq 2 eq 10 eq eq", "X= 5"),
    ]);
}
#[test]
fn table_and_spreadsheet() {
    check(&[
        ("menu 8 xkey square eq eq eq eq eq", "1,1;2,4;3,9;4,16 = 1"),
        ("menu 8 xkey eq 1 eq 100 eq 1 eq eq", "Range ERROR"),
        ("S:menu down down 2 2 menu 8 xkey eq 2 xkey eq eq", "1,1,2;2,2,4;3,3,6;4,4,8 = 1"),
    ]);
    let mut c = new();
    keys(&mut c, "menu 7 5 eq 7 eq A:calc A:neg 1 plus A:neg 2 eq");
    assert_eq!(c.cell_value("A3").unwrap().v, 12.0);
    keys(&mut c, "up up 6 eq"); // editing a cell updates what depends on it
    assert_eq!(c.cell_value("A3").unwrap().v, 11.0);
    keys(&mut c, "A:calc A:neg 3 eq");
    assert_eq!(screen(&c), "Circular ERROR");
    keys(&mut c, "ac optn 1 A:neg 1 times 2 eq A:dms 1 A:integral A:dms 3 eq eq");
    assert_eq!(c.cell_value("B3").unwrap().v, 22.0, "{}", screen(&c));
    keys(&mut c, "down down down down A:calc optn down 2 A:neg 1 A:integral A:neg 3 eq");
    assert_eq!(c.cell_value("A7").map(|n| n.v), Ok(11.0), "{}", screen(&c));
}
#[test]
fn spreadsheet_cells_can_be_moved() {
    let mut c = new();
    // A1=2, A2=A1×3; copy A2 to B2 (=B1×3), cut A1 to C1, take a reference with Grab
    keys(&mut c, "menu 7 2 eq A:calc A:neg 1 times 3 eq up optn down 2 right eq ac");
    assert_eq!((c.cell_value("A2").unwrap().v, c.cell_value("B2").unwrap().v), (6.0, 0.0));
    keys(&mut c, "left up optn down 1 right right eq");
    assert_eq!((c.cell_value("A1").unwrap().v, c.cell_value("C1").unwrap().v), (0.0, 2.0));
    keys(&mut c, "down A:calc optn 2 up eq plus 5 eq");
    assert_eq!(c.cell_value("C2").unwrap().v, 7.0);
    keys(&mut c, "optn 4");
    assert_eq!(screen(&c), "1645 Bytes Free");
}
#[test]
fn numbers_in_lists() {
    use classcalc_core::display::{cut, short, typed};
    // six signs in a cell, and what does not fit is cut off
    for (v, want) in [(1e20 / 3.0, "3⏨¹⁹"), (-1e7 / 3.0, "-3⏨⁶"), (1234567.0, "1.2⏨⁶"), (123456.0, "123456"), (-123456.0, "-1⏨⁵"), (0.005, "5⏨⁻³"), (-0.012345, "-0.012"), (99999.96, "99999"), (0.0, "0")] {
        assert_eq!(short(v, false), want);
    }
    assert_eq!(short(-1e7 / 3.0, true), "-3.3⏨⁶");
    assert_eq!(cut("-0.6666666667", 12), "-0.666666666");
    assert_eq!(cut("2.222222222⏨⁻⁷", 12), "2.2222222⏨⁻⁷");
    assert_eq!((typed(1e20).as_str(), typed(1.23456789).as_str(), typed(-2.5e-7).as_str()), ("1E20", "1.23456789", "-2.5E-7"));
}
#[test]
fn calc_and_solve_ask_in_order() {
    // = with nothing typed goes on, and SOLVE finds the variable in front
    for (seq, want) in [("A:neg plus A:dms calc 5 eq eq", "5"), ("A:neg plus A:dms calc 5 eq 10 eq up eq", "15"),
        ("A:neg plus A:dms minus 3 S:calc eq", "A= 3"), ("xkey plus A:sd minus 3 S:calc 5 eq eq", "y= -2")] {
        let mut c = new();
        keys(&mut c, seq);
        assert!(screen(&c).contains(want), "{seq}: {}", screen(&c));
    }
}
/// SOLVE from one end to the other, as on the real calculator
#[test]
fn solve_as_the_original_does() {
    let eq = "5 xkey square A:calc 25 S:calc";
    for (seq, want) in [
        ("555 eq eq", "5x^2=25 | x= 2.236067977 | L-R= 0"),
        // = and SOLVE ask once more, for the other root
        ("555 eq eq eq", "x?"), ("555 eq eq S:calc neg 555 eq eq", "5x^2=25 | x= -2.236067977 | L-R= 0"),
        // the arrows go back to the equation, which can be changed
        ("555 eq eq left del del 80", "5x^2=80"), ("555 eq eq right 9", "95x^2=25"), ("555 eq eq left del del 80 S:calc 1 eq eq", "5x^2=80 | x= 4 | L-R= 0"),
        // AC clears the value, then leaves; an arrow brings the equation back
        ("7 ac", "x?"), ("7 ac ac", ""), ("555 eq eq ac", ""), ("555 eq eq ac left 9", "5x^2=259"),
        // these do nothing, and the others start a new line
        ("555 eq eq del", "5x^2=25 | x= 2.236067977 | L-R= 0"), ("555 eq eq up", "5x^2=25 | x= 2.236067977 | L-R= 0"), ("555 eq eq plus", "Ans+"), ("555 eq eq 7", "7"),
        // a wrong value can be put right
        ("1 divide 0 eq", "Math ERROR"), ("1 divide 0 eq left del 1 eq eq", "5x^2=25 | x= 2.236067977 | L-R= 0"), ("1 divide 0 eq ac", "x?")] {
        let mut c = new();
        keys(&mut c, &format!("{eq} {seq}"));
        assert_eq!(screen(&c).replace('│', ""), want, "{seq}");
    }
    for (seq, want) in [("xkey square minus 2 xkey plus 1 A:calc 0 S:calc 5 eq eq", "x= 1 | L-R= 0"), ("1 divide 3 xkey A:calc 2 S:calc 1 eq eq", "x= 0.1666666667 | L-R= 0"),
        ("xkey plus A:neg A:calc 3 S:calc down 2 eq eq", "A= 3 | L-R= 0"), ("xkey plus A:neg A:calc 3 S:calc down 2 eq eq eq", "A?"), ("1 divide xkey A:calc 0 S:calc 1 eq eq", "Continue:[=] | x= 1.099511×10^12"),
        ("xkey square plus 1 S:calc 1 eq eq", "Cannot Solve"), ("2 plus A:calc xkey S:calc 1 eq eq", "Syntax ERROR"), ("3 S:calc", "Variable ERROR"),
        ("5 xkey calc 7 eq eq", "35"), ("5 xkey calc 7 eq eq eq", "x?"), ("1 plus 2 eq ac left 9", "1+29"), ("1 plus 2 ac left", "")] {
        let mut c = new();
        keys(&mut c, seq);
        assert!(screen(&c).contains(want), "{seq}: {}", screen(&c));
    }
}
#[test]
fn long_reference_chain_is_fast() {
    let mut c = new();
    keys(&mut c, "menu 7 1 eq optn 1 A:neg 1 plus A:neg 1 eq A:neg 2 A:integral A:neg 40 eq eq");
    assert_eq!(c.cell_value("A40").unwrap().v, 2f64.powi(39));
}
#[test]
fn settings_survive_saving() {
    let s = Settings { fmt: Fmt::Sci(4), angle: Angle::Gra, arabic: false, mixed: true, contrast: 5, ..Settings::default() };
    assert_eq!(Settings::from_text(&s.to_text()), s);
    assert_eq!(Settings::from_text("garbage"), Settings::default());
}
#[test]
fn settings_and_reset() {
    let mut c = new();
    keys(&mut c, "S:menu 2 2 S:9 1 eq ac sin 30 eq");
    assert_eq!(screen(&c), "1/2");
    c.set.arabic = true;
    keys(&mut c, "menu");
    assert_eq!(screen(&c), "عمليات حسابية");
    keys(&mut c, "left"); // the Arabic menu runs right to left
    assert_eq!(screen(&c), "الأعداد المركبة");
}
fn random_keys(seed: u64) {
    let mut x = seed;
    let mut rnd = |m: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % m as u64) as usize };
    let mut c = new();
    let start = std::time::Instant::now();
    let mut n = 0;
    while start.elapsed().as_secs() < 8 {
        if n % 300 == 0 {
            c = new();
            c.set.arabic = rnd(2) == 0;
            c.dispatch("menu");
            c.pick(rnd(11));
        }
        n += 1;
        let k = KEYS[rnd(KEYS.len())].id;
        // nested integrals and sums are legal but slow, so press those keys less often
        if ["integral", "xkey"].contains(&k) && rnd(4) > 0 {
            continue;
        }
        c.press(k);
        let _ = screen(&c);
        c.status();
    }
    assert!(n > 5_000, "only {n} presses");
}
#[test]
fn random_presses_never_panic_1() { random_keys(11) }
#[test]
fn random_presses_never_panic_2() { random_keys(222) }
#[test]
fn random_presses_never_panic_3() { random_keys(3333) }
#[test]
fn engine_limits() {
    let deep: Vec<Node> = std::iter::repeat_n(tok("("), 199).chain([tok("1")]).collect();
    assert!(evaluate(&deep, &mut Env::default()).is_err());
    assert!(evaluate(&deep[170..], &mut Env::default()).is_ok());
}
