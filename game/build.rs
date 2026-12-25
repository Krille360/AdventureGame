#[path = "../engine/dress.rs"]
mod dress;

fn main() {
    println!("cargo:rerun-if-changed=../engine/dress.rs");
    dress::dress(std::path::Path::new("assets/eldoria.ico"), "Eldoria", "eldoria");
}
