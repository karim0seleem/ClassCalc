//! On Windows: a 16 MB stack, since formulas can nest deeply, and the icon of the program file.
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=icon/classcalc.ico");
    if std::env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "msvc");
    let bare_ld = std::env::var("RUSTC_LINKER").is_ok_and(|l| l.contains("ld.lld"));
    println!("cargo:rustc-link-arg-bins={}", if msvc { "/STACK:16777216" } else if bare_ld { "--stack=16777216" } else { "-Wl,--stack,16777216" });
    if std::env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|a| a == "x86_64") {
        let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("icon.o");
        std::fs::write(&out, icon_object(&std::fs::read("icon/classcalc.ico").unwrap())).unwrap();
        println!("cargo:rustc-link-arg-bins={}", out.display());
    }
}
/// An object file whose only section holds the icon as Windows resources, so that no resource compiler is needed
fn icon_object(ico: &[u8]) -> Vec<u8> {
    let u16_at = |i: usize| u16::from_le_bytes([ico[i], ico[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes([ico[i], ico[i + 1], ico[i + 2], ico[i + 3]]) as usize;
    let n = u16_at(4) as usize;
    // the pictures, then the group: the list at the head of the file with numbers in place of offsets
    let mut files: Vec<Vec<u8>> = (0..n).map(|i| { let e = 6 + 16 * i; ico[u32_at(e + 12)..][..u32_at(e + 8)].to_vec() }).collect();
    let mut group = ico[..6].to_vec();
    for i in 0..n {
        group.extend(&ico[6 + 16 * i..][..12]);
        group.extend((i as u16 + 1).to_le_bytes());
    }
    files.push(group);

    // three levels of directories: type, number, language; then where each file is
    let dir = |entries: &[(u32, u32)]| {
        let mut d = vec![0u8; 14];
        d.extend((entries.len() as u16).to_le_bytes());
        for (id, to) in entries {
            d.extend(id.to_le_bytes());
            d.extend(to.to_le_bytes());
        }
        d
    };
    const SUB: u32 = 1 << 31;
    let (icons, one) = (32u32, 32 + 16 + 8 * n as u32);
    let langs = one + 24;
    let places = langs + 24 * (n as u32 + 1);
    let mut s = dir(&[(3, SUB | icons), (14, SUB | one)]);
    s.extend(dir(&(0..n as u32).map(|i| (i + 1, SUB | (langs + 24 * i))).collect::<Vec<_>>()));
    s.extend(dir(&[(1, SUB | (langs + 24 * n as u32))]));
    for i in 0..=n as u32 {
        s.extend(dir(&[(1033, places + 16 * i)]));
    }
    let mut at = places + 16 * (n as u32 + 1);
    for f in &files {
        for v in [at, f.len() as u32, 0, 0] {
            s.extend(v.to_le_bytes());
        }
        at += (f.len() as u32).next_multiple_of(8);
    }
    for f in &files {
        s.extend(f);
        s.resize(s.len().next_multiple_of(8), 0);
    }

    // file header, section header, section, relocations (addresses of the files), one symbol
    let relocs = 60 + s.len() as u32;
    let mut o = vec![];
    o.extend(0x8664u16.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(0u32.to_le_bytes());
    o.extend((relocs + 10 * files.len() as u32).to_le_bytes());
    o.extend(1u32.to_le_bytes());
    o.extend([0; 4]);
    o.extend(b".rsrc\0\0\0");
    for v in [0, 0, s.len() as u32, 60, relocs, 0, files.len() as u32, 0x4030_0040] {
        o.extend(v.to_le_bytes());
    }
    o.extend(s);
    for i in 0..files.len() as u32 {
        o.extend((places + 16 * i).to_le_bytes());
        o.extend(0u32.to_le_bytes());
        o.extend(3u16.to_le_bytes()); // address relative to the start of the program
    }
    o.extend(b".rsrc\0\0\0");
    o.extend(0u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(0u16.to_le_bytes());
    o.extend([3, 0]);
    o.extend(4u32.to_le_bytes());
    o
}
