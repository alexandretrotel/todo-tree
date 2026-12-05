//! Core library for `todo-tree`: parses TODO-style comments out of source
//! files and produces structured scan results.
//!
//! This crate is intentionally silent and side-effect-free: it never prints
//! to stdout/stderr and never reads CLI arguments. Those concerns live in
//! the `todo-tree`/`tt` binaries, which are thin CLI wrappers around
//! [`parser::TodoParser`], [`scanner::Scanner`], and [`printer::Printer`].

#![warn(missing_docs)]

/// Filtering a scan against a previously saved JSON scan.
pub mod baseline;
/// `.todorc` configuration file discovery, parsing, and merging with CLI
/// overrides.
pub mod config;
/// Domain types shared across the crate: TODO items, scan results and
/// summaries, priorities, and the built-in tag catalog.
pub mod core;
/// Terminal display helpers (priority-to-color mapping) shared by the
/// library's printers and the CLI binaries.
pub mod display;
/// Errors returned by the library.
pub mod error;
/// Git integration: lines added since a ref, and per-line blame.
pub mod git;
/// Regex-based parsing of TODO-style comments out of file content.
pub mod parser;
/// Formatting a [`core::ScanResult`] as tree, flat, JSON, or SARIF output.
pub mod printer;
/// Directory walking and file parsing orchestration.
pub mod scanner;

pub use crate::core::{ScanResult, ScanSummary, TodoItem, TodoPriority};
pub use crate::error::{Error, Result};
