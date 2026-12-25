//! The keypad: what each key does alone, after SHIFT and after ALPHA.
use crate::engine::Kind;

pub struct Key {
    pub id: &'static str,
    pub label: &'static str,
    pub main: &'static str,
    pub shift: (&'static str, &'static str),
    pub alpha: (&'static str, &'static str),
    /// extra legend printed on the key: Base-N name
    pub extra: &'static str,
}
const fn k(id: &'static str, label: &'static str, main: &'static str, shift: (&'static str, &'static str), alpha: (&'static str, &'static str), extra: &'static str) -> Key {
    Key { id, label, main, shift, alpha, extra }
}
const N: (&str, &str) = ("", "");
/// Labels use ^{..} and _{..} for raised and lowered text.
pub const KEYS: &[Key] = &[
    k("shift", "SHIFT", "", N, N, ""), k("alpha", "ALPHA", "", N, N, ""), k("menu", "MENU", "menu", ("setup", "SETUP"), N, ""), k("on", "ON", "", N, N, ""),
    k("up", "▲", "up", N, N, ""), k("down", "▼", "down", N, N, ""), k("left", "◀", "left", N, N, ""), k("right", "▶", "right", N, N, ""),
    k("optn", "OPTN", "optn", ("qr", "QR"), N, ""), k("calc", "CALC", "calc", ("solve", "SOLVE"), ("=", "="), ""),
    k("integral", "∫^{□}_{□}■", "integral", ("deriv", "d/dx■"), (":", ":"), ""), k("xkey", "x", "x", ("sigma", "Σ^{□}_{□}■"), N, ""),
    k("frac", "■/□", "frac", ("mixed", "■■/□"), N, ""), k("sqrt", "√■", "sqrt", ("cbrt", "^{3}√■"), N, ""), k("square", "x^{2}", "²", ("³", "x^{3}"), N, "DEC"),
    k("powk", "x^{■}", "pow", ("root", "^{■}√□"), N, "HEX"), k("logk", "log_{■}□", "logb", ("pow10", "10^{■}"), N, "BIN"), k("ln", "ln", "ln(", ("epow", "e^{■}"), N, "OCT"),
    k("neg", "(−)", "neg", ("log(", "log"), ("A", "A"), ""), k("dms", "° ' \"", "°", ("factor", "FACT"), ("B", "B"), ""), k("inv", "x^{−1}", "⁻¹", ("!", "x!"), ("C", "C"), ""),
    k("sin", "sin", "sin(", ("sin⁻¹(", "sin^{−1}"), ("D", "D"), ""), k("cos", "cos", "cos(", ("cos⁻¹(", "cos^{−1}"), ("E", "E"), ""), k("tan", "tan", "tan(", ("tan⁻¹(", "tan^{−1}"), ("F", "F"), ""),
    k("sto", "STO", "sto", ("recall", "RECALL"), N, ""), k("eng", "ENG", "eng", ("engback", "∠ ←"), ("i", "i"), ""), k("lparen", "(", "(", ("abs", "Abs"), N, ""),
    k("rparen", ")", ")", (",", ","), ("x", "x"), ""), k("sd", "S⇔D", "sd", ("mixconv", "ab/c⇔d/c"), ("y", "y"), ""), k("mplus", "M+", "mplus", ("mminus", "M−"), ("M", "M"), ""),
    k("7", "7", "7", ("const", "CONST"), N, ""), k("8", "8", "8", ("conv", "CONV"), N, ""), k("9", "9", "9", ("reset", "RESET"), N, ""), k("del", "DEL", "del", ("ins", "INS"), ("undo", "UNDO"), ""), k("ac", "AC", "ac", ("off", "OFF"), N, ""),
    k("4", "4", "4", N, N, ""), k("5", "5", "5", N, N, ""), k("6", "6", "6", N, N, ""), k("times", "×", "×", ("nPr", "nPr"), N, ""), k("divide", "÷", "÷", ("nCr", "nCr"), N, ""),
    k("1", "1", "1", N, N, ""), k("2", "2", "2", N, N, ""), k("3", "3", "3", N, N, ""), k("plus", "+", "+", ("Pol(", "Pol"), N, ""), k("minus", "−", "−", ("Rec(", "Rec"), N, ""),
    k("0", "0", "0", ("Rnd(", "Rnd"), N, ""), k("dot", "•", ".", ("Ran#", "Ran#"), ("RanInt#(", "RanInt"), ""), k("exp", "×10^{x}", "E", ("π", "π"), ("e", "e"), ""), k("ans", "Ans", "Ans", ("%", "%"), N, ""), k("eq", "=", "eq", ("approx", "≈"), N, ""),
];
pub fn key(id: &str) -> Option<&'static Key> {
    KEYS.iter().find(|k| k.id == id)
}
/// Actions that insert a template, and whether it takes the number before the cursor
pub fn template_for(a: &str) -> Option<(Kind, bool)> {
    Some(match a {
        "frac" => (Kind::Frac, true),
        "mixed" => (Kind::Mixed, false),
        "sqrt" => (Kind::Sqrt, false),
        "cbrt" => (Kind::Cbrt, false),
        "root" => (Kind::Root, false),
        "pow" => (Kind::Pow, false),
        "logb" => (Kind::LogB, false),
        "pow10" => (Kind::Pow10, false),
        "epow" => (Kind::EPow, false),
        "abs" => (Kind::Abs, false),
        "integral" => (Kind::Int, false),
        "deriv" => (Kind::Deriv, false),
        "sigma" => (Kind::Sum, false),
        _ => return None,
    })
}
/// Actions that are commands, so they never go into an expression
pub fn is_command(a: &str) -> bool {
    ["menu", "setup", "optn", "qr", "calc", "solve", "factor", "sto", "recall", "eng", "engback", "sd", "mixconv", "mplus", "mminus", "const", "conv", "reset", "off", "ac", "eq", "approx", ""].contains(&a)
}
/// The letter on a key, for STO
pub fn letter(id: &str) -> Option<&'static str> {
    if id == "xkey" { Some("x") } else { key(id).map(|k| k.alpha.1).filter(|a| crate::engine::VARS.contains(a)) }
}
