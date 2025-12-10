//! SmartMuv EVM Storage Optimization Crate
//!
//! This crate provides tools for analyzing EVM storage access patterns and generating optimized storage layouts.
//!
//! # Components
//!
//! - [`sniffer::StorageSniffer`]: A `revm` Inspector that traces storage accesses.
//! - [`packer::StaticSlotPacker`]: An engine that generates gas-optimized storage layouts using bin packing.

pub mod error;
pub mod packer;
pub mod sniffer;
pub mod types;
pub mod utils;
