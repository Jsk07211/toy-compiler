#![warn(missing_docs)]
//! the cflat language implementation library.

pub use std::collections::{BTreeMap as Map, BTreeSet as Set};

pub mod back;
pub mod front;
pub mod middle;
pub mod types;
pub mod utils;
pub mod vm;
