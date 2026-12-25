//! Gives a program for Windows its picture, and its name in the Task Manager. A build script calls it: Windows reads both
//! from the file of the program, so they have to be put there when it is made. It is written here in the form a compiler
//! of resources would leave behind, so that none is needed.

use std::path::{Path, PathBuf};

fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}
fn pad(o: &mut Vec<u8>) {
    o.resize(o.len().next_multiple_of(4), 0);
}
/// One thing in the file: its kind, its number, and what it is.
fn thing(o: &mut Vec<u8>, kind: u16, id: u16, d: &[u8]) {
    o.extend((d.len() as u32).to_le_bytes());
    o.extend(32u32.to_le_bytes());
    for n in [0xffff, kind, 0xffff, id] {
        o.extend(n.to_le_bytes());
    }
    // no version, can be moved, in English, and nothing more to say
    o.extend([0; 4]);
    o.extend([0x30, 0x10, 0x09, 0x04]);
    o.extend([0; 8]);
    o.extend(d);
    pad(o);
}
/// A named part of what Windows knows about a program, with parts of its own.
fn part(name: &str, value: &[u8], text: bool, inner: &[Vec<u8>]) -> Vec<u8> {
    let mut o = vec![0; 6];
    o.extend(wide(name));
    pad(&mut o);
    o.extend(value);
    for i in inner {
        pad(&mut o);
        o.extend(i);
    }
    let n = if text { value.len() / 2 } else { value.len() } as u16;
    let all = o.len() as u16;
    o[..6].copy_from_slice(&[all.to_le_bytes(), n.to_le_bytes(), (text as u16).to_le_bytes()].concat());
    o
}
fn about(name: &str, file: &str, version: &str) -> Vec<u8> {
    let mut v = version.split('.').map(|n| n.parse::<u16>().unwrap_or(0)).chain([0; 4]);
    let [a, b, c, d] = [(); 4].map(|_| v.next().unwrap() as u32);
    let (hi, lo) = (a << 16 | b, c << 16 | d);
    let fixed: Vec<u8> = [0xfeef_04bd, 0x1_0000, hi, lo, hi, lo, 0x3f, 0, 0x4_0004, 1, 0, 0, 0].iter().flat_map(|n: &u32| n.to_le_bytes()).collect();
    let words = [("FileDescription", name), ("FileVersion", version), ("InternalName", file), ("OriginalFilename", &format!("{file}.exe")), ("ProductName", "Eldoria"), ("ProductVersion", version)];
    let words: Vec<_> = words.iter().map(|(k, t)| part(k, &wide(t), true, &[])).collect();
    // American English, in Unicode
    let table = part("040904B0", &[], true, &words);
    part("VS_VERSION_INFO", &fixed, false, &[part("StringFileInfo", &[], true, &[table]), part("VarFileInfo", &[], true, &[part("Translation", &[0x09, 0x04, 0xb0, 0x04], false, &[])])])
}
/// Everything as it stands in a `.res` file. `ico` is an ordinary icon with pictures of many sizes.
pub fn resources(ico: &[u8], name: &str, file: &str, version: &str) -> Vec<u8> {
    let mut o = Vec::new();
    thing(&mut o, 0, 0, &[]);
    o[12..].fill(0);
    o[12..16].copy_from_slice(&[0xff, 0xff, 0, 0]);
    let num = |i: usize| u32::from_le_bytes(ico[i..i + 4].try_into().unwrap()) as usize;
    let mut group = ico[..6].to_vec();
    for i in 0..ico[4] as usize {
        let e = 6 + i * 16;
        thing(&mut o, 3, i as u16 + 1, &ico[num(e + 12)..num(e + 12) + num(e + 8)]);
        group.extend(&ico[e..e + 12]);
        group.extend((i as u16 + 1).to_le_bytes());
    }
    thing(&mut o, 14, 1, &group);
    thing(&mut o, 16, 1, &about(name, file, version));
    o
}
/// Puts it all into the program that is being built, if that is for Windows.
pub fn dress(ico: &Path, name: &str, file: &str) {
    println!("cargo:rerun-if-changed={}", ico.display());
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    if env("CARGO_CFG_TARGET_OS") != "windows" {
        return;
    }
    let out = PathBuf::from(env("OUT_DIR"));
    let res = out.join("dress.res");
    std::fs::write(&res, resources(&std::fs::read(ico).unwrap(), name, file, &env("CARGO_PKG_VERSION"))).unwrap();
    if env("CARGO_CFG_TARGET_ENV") != "gnu" {
        println!("cargo:rustc-link-arg={}", res.display());
        return;
    }
    // the linker of MinGW wants it in another form
    let o = out.join("dress.o");
    let done = ["x86_64-w64-mingw32-windres", "windres"].iter().any(|w| std::process::Command::new(w).args(["-J", "res", "-O", "coff", "-i"]).arg(&res).arg("-o").arg(&o).status().is_ok_and(|s| s.success()));
    if done {
        println!("cargo:rustc-link-arg={}", o.display());
    } else {
        println!("cargo:warning=windres was not found, so the program has no icon");
    }
}
