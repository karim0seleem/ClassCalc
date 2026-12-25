//! Scientific constants (CODATA 2010) and unit conversions.

/// (group, symbol, value)
pub const CONSTANTS: &[(&str, &str, f64)] = &[
    ("Universal", "h", 6.62606957e-34), ("Universal", "ħ", 1.054571726e-34), ("Universal", "c₀", 299792458.0), ("Universal", "ε₀", 8.854187817e-12),
    ("Universal", "μ₀", 1.2566370614e-6), ("Universal", "Z₀", 376.730313461), ("Universal", "G", 6.67384e-11), ("Universal", "l_P", 1.616199e-35), ("Universal", "t_P", 5.39106e-44),
    ("Electromagnetic", "μ_N", 5.05078353e-27), ("Electromagnetic", "μ_B", 9.27400968e-24), ("Electromagnetic", "e", 1.602176565e-19), ("Electromagnetic", "Φ₀", 2.067833758e-15),
    ("Electromagnetic", "G₀", 7.7480917346e-5), ("Electromagnetic", "K_J", 4.8359787e14), ("Electromagnetic", "R_K", 25812.8074434),
    ("Atomic&Nuclear", "m_p", 1.672621777e-27), ("Atomic&Nuclear", "m_n", 1.674927351e-27), ("Atomic&Nuclear", "m_e", 9.10938291e-31), ("Atomic&Nuclear", "m_μ", 1.883531475e-28),
    ("Atomic&Nuclear", "a₀", 5.2917721092e-11), ("Atomic&Nuclear", "α", 7.2973525698e-3), ("Atomic&Nuclear", "r_e", 2.8179403267e-15), ("Atomic&Nuclear", "λ_C", 2.4263102389e-12),
    ("Atomic&Nuclear", "γ_p", 2.675222005e8), ("Atomic&Nuclear", "λ_Cp", 1.32140985623e-15), ("Atomic&Nuclear", "λ_Cn", 1.3195909068e-15), ("Atomic&Nuclear", "R_∞", 10973731.568539),
    ("Atomic&Nuclear", "μ_p", 1.410606743e-26), ("Atomic&Nuclear", "μ_e", -9.2847643e-24), ("Atomic&Nuclear", "μ_n", -9.6623647e-27), ("Atomic&Nuclear", "μ_μ", -4.49044807e-26), ("Atomic&Nuclear", "m_τ", 3.16747e-27),
    ("Physico-Chem", "u", 1.660538921e-27), ("Physico-Chem", "F", 96485.3365), ("Physico-Chem", "N_A", 6.02214129e23), ("Physico-Chem", "k", 1.3806488e-23), ("Physico-Chem", "V_m", 0.022710953),
    ("Physico-Chem", "R", 8.3144621), ("Physico-Chem", "c₁", 3.74177153e-16), ("Physico-Chem", "c₂", 0.014387770), ("Physico-Chem", "σ", 5.670373e-8),
    ("Adopted Values", "g", 9.80665), ("Adopted Values", "atm", 101325.0), ("Adopted Values", "R_K-90", 25812.807), ("Adopted Values", "K_J-90", 4.835979e14),
    ("Other", "t", 273.15),
];

/// (group, from, to, factor): each gives both directions
const PAIRS: &[(&str, &str, &str, f64)] = &[
    ("Length", "in", "cm", 2.54), ("Length", "ft", "m", 0.3048), ("Length", "yd", "m", 0.9144), ("Length", "mile", "km", 1.609344), ("Length", "n mile", "m", 1852.0), ("Length", "pc", "km", 3.085678e13),
    ("Area", "acre", "m²", 4046.856),
    ("Volume", "gal(US)", "L", 3.785412), ("Volume", "gal(UK)", "L", 4.54609),
    ("Mass", "oz", "g", 28.34952), ("Mass", "lb", "kg", 0.4535924),
    ("Velocity", "km/h", "m/s", 1.0 / 3.6),
    ("Pressure", "atm", "Pa", 101325.0), ("Pressure", "mmHg", "Pa", 133.3224), ("Pressure", "kgf/cm²", "Pa", 98066.5), ("Pressure", "lbf/in²", "kPa", 6.894757),
    ("Energy", "kgf·m", "J", 9.80665), ("Energy", "J", "cal", 1.0 / 4.1858),
    ("Power", "hp", "kW", 0.7457),
];

pub struct Conversion {
    pub group: &'static str,
    pub label: String,
    pub factor: f64,
    pub offset: f64,
}
pub fn conversions() -> &'static [Conversion] {
    static C: std::sync::OnceLock<Vec<Conversion>> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        let mut v = vec![];
        for (group, a, b, f) in PAIRS {
            v.push(Conversion { group, label: format!("{a}▸{b}"), factor: *f, offset: 0.0 });
            v.push(Conversion { group, label: format!("{b}▸{a}"), factor: 1.0 / f, offset: 0.0 });
        }
        v.push(Conversion { group: "Temperature", label: "°F▸°C".into(), factor: 5.0 / 9.0, offset: -160.0 / 9.0 });
        v.push(Conversion { group: "Temperature", label: "°C▸°F".into(), factor: 9.0 / 5.0, offset: 32.0 });
        v
    })
}

/// Engineering symbols and their powers of ten
pub const ENG: &[(&str, i32)] = &[("m", -3), ("μ", -6), ("n", -9), ("p", -12), ("f", -15), ("k", 3), ("M", 6), ("G", 9), ("T", 12), ("P", 15), ("E", 18)];
/// Engineering symbols are shown in bold
pub fn bold(s: &str) -> &str {
    match s {
        "m" => "𝐦", "μ" => "𝛍", "n" => "𝐧", "p" => "𝐩", "f" => "𝐟", "k" => "𝐤", "M" => "𝐌", "G" => "𝐆", "T" => "𝐓", "P" => "𝐏", "E" => "𝐄",
        _ => s,
    }
}
