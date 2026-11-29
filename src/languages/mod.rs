//! National romanization rules, one module per language, each behind its own
//! feature so apps only compile the languages they use.
//!
//! Adding a language: copy `uk.rs`, replace the table, add tests built from the
//! official examples, then add the feature to `Cargo.toml` and a line below.

#[cfg(feature = "uk")]
mod uk;

#[cfg(feature = "uk")]
pub use uk::Ukrainian;
