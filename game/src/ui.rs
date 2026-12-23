//! Which font is which.
pub const BODY: usize = 0;
pub const BOLD: usize = 1;
pub const HEAD_F: usize = 2;
pub const SYS: usize = 3;
pub const SYSB: usize = 4;
pub fn fonts() -> Vec<ink::font::Font> {
    [&include_bytes!("../assets/body.ttf")[..], include_bytes!("../assets/bold.ttf"), include_bytes!("../assets/title.ttf"), include_bytes!("../assets/sys.ttf"), include_bytes!("../assets/sysb.ttf")].into_iter().map(ink::font::Font::new).collect()
}
