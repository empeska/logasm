//! Lightweight logging library with automatic output environment detection.
//!
//! `logasm` detects the environment the application runs in and adjusts log output accordingly.
//!
//! ## Example
//!
//! ```
//! use logasm::{Logger, Priority};
//!
//! // Local instance
//! let logger = Logger::new();
//! logger.log(Priority::Info, "Hello, world!");
//!
//! // Global instance
//! logasm::init(logger);
//! logasm::log(Priority::Info, "Hello from anywhere!");
//! ```
mod logger;

pub use logger::{Logger, Priority, init};

/// General log function that runs on an initialized global instance.
pub fn log(priority: Priority, msg: impl AsRef<str>) {
    logger::get().log(priority, msg.as_ref());
}
