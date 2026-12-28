//! Ink: the engine behind Eldoria. Windows, graphics, audio and text are written against the
//! operating system directly. There are no external crates.

pub mod audio;
pub mod bin;
pub mod font;
pub mod gl;
pub mod jpeg;
pub mod math;
pub mod mesh;
pub mod paint;
pub mod platform;
pub mod render;
pub mod sculpt;
pub mod svg;
pub mod ui;
pub mod veil;

pub use math::*;
