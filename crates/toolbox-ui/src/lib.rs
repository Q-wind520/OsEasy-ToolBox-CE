#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]

pub mod app;
pub mod pages;
pub mod state;
pub mod theme;

pub use app::run;
