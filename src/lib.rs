//! Lightweight logging library with automatic output environment detection.
//!
//! `logasm` detects the environment the application runs in and adjusts log output accordingly.
//!
//! ## Example
//!
//! ```
//! use logasm::{Logger, Priority};
//!
//! let logger = Logger::new();
//! logger.log(Priority::Info, "Hello, world!");
//! ```
pub mod logger;

pub use logger::{Logger, Priority};
