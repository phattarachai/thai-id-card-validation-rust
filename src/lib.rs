#![doc = include_str!("../README.md")]

mod rule;

pub use crate::rule::{ThaiId, is_valid_thai_id, normalize_thai_id};

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
