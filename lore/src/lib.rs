//! The rules of Eldoria, for whoever has to know them: the game, which plays by them, and the server, which sees to
//! it that everybody else does.

// numbers that were measured, and not worked out
#![allow(clippy::approx_constant)]

pub mod arms;
pub mod books;
pub mod data;
pub mod deeds;
pub mod furniture;
pub mod goods;
pub mod growth;
pub mod kinds;
pub mod lands;
pub mod places;
pub mod prey;
pub mod rooms;
pub mod routes;
pub mod sieges;
pub mod sites;
pub mod tables;
pub mod talk;
pub mod trade;
pub mod tribes;
pub mod wagons;
pub mod wells;

pub use books::{Books, Hero};
pub mod equipment;
pub mod estates;
pub mod names;
