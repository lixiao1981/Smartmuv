//! Core data structures and types for the Smartmuv Solidity analysis framework.
//!
//! This crate provides the foundational types used across the Smartmuv ecosystem,
//! including:
//! - Solidity Type System (`types`)
//! - Contract Intermediate Representation (`ir`)
//! - Storage Layout (`layout`)
//! - Analysis Artifacts (`analysis`)

#![warn(missing_docs)]

/// Analysis artifacts and key source tracking.
pub mod analysis;
/// Error types and handling.
pub mod error;
/// Contract Intermediate Representation (IR).
pub mod ir;
/// Storage layout definitions.
pub mod layout;
/// Solidity type system.
pub mod types;

pub use analysis::KeySource;
pub use error::SmartmuvError;
pub use ir::ContractIR;
pub use layout::StorageLayout;
pub use types::Type;
