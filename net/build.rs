//! Works out one number from everything the game is made of. Two programs that were built from the same source have the
//! same number, on whatever computer that was, and a server lets nobody in who has another.

use std::path::{Path, PathBuf};

fn walk(d: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() { walk(&p, out) } else { out.push(p) }
    }
}
fn main() {
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("..");
    let mut l = Vec::new();
    // the server itself is left out: it can be mended without everybody having to fetch a new game
    for d in ["engine/src", "game/src", "game/assets", "lore/src", "net/src"] {
        println!("cargo:rerun-if-changed={}", root.join(d).display());
        walk(&root.join(d), &mut l);
    }
    let mut l: Vec<(String, PathBuf)> = l.into_iter().map(|p| (p.strip_prefix(&root).unwrap().components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"), p)).collect();
    l.sort();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: &[u8], text: bool| {
        for c in b {
            // some systems end their lines in another way
            if !(text && *c == b'\r') {
                h = (h ^ *c as u64).wrapping_mul(0x0100_0000_01b3);
            }
        }
    };
    for (name, p) in l {
        let text = matches!(p.extension().and_then(|e| e.to_str()), Some("rs" | "glsl" | "vert" | "frag" | "txt" | "toml" | "md" | "json"));
        eat(name.as_bytes(), false);
        eat(&std::fs::read(&p).unwrap_or_default(), text);
    }
    for e in ["GLIC_URL", "GLIC_PRODUCT"] {
        println!("cargo:rerun-if-env-changed={e}");
    }
    let v = std::env::var("CARGO_PKG_VERSION").unwrap();
    println!("cargo:rustc-env=ELDORIA_BUILD={v}-{:08x}", (h ^ h >> 32) as u32);
}
