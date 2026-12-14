//! Fail CI when a folder holds too many files.
//!
//! Small folders keep related code together and unrelated code apart.

pub mod config;
pub mod scan;

pub use config::Config;
pub use scan::{Level, Violation, check};
