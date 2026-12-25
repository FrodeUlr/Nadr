//! Core domain types for Nadr.
//!
//! This crate provides the foundational error type ([`NadrError`]) and the
//! virtual environment lifecycle traits ([`Create`], [`Delete`], [`Activate`])
//! that are implemented by the concrete types in `nadr-shared`.
//!
//! It intentionally has no dependency on any I/O or infrastructure concern so
//! that it can be reused by every crate in the workspace without pulling in
//! heavy transitive dependencies.

pub mod error;
pub mod venvtraits;

pub use error::{NadrError, Result};
pub use venvtraits::{Activate, Create, Delete};
