//! Optimization passes.

use std::collections::BTreeMap as Map;

pub mod constant_prop;
pub mod dead_store_elimination;

#[cfg(test)]
mod tests;
