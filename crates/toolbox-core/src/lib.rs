#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]

pub mod error;
pub mod platform;

pub use error::{Result, ToolError};
pub use platform::{DllFunc, DllResult, Platform, ServiceStatus};
