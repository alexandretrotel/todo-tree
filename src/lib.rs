pub mod baseline;
pub mod config;
pub mod core;
pub mod display;
pub mod error;
pub mod git;
pub mod parser;
pub mod printer;
pub mod scanner;

pub use crate::core::{ScanResult, ScanSummary, TodoItem, TodoPriority};
pub use crate::error::{Error, Result};
