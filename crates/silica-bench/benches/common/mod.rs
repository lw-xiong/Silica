//! Fixtures shared by the benchmarks: synthetic vaults built once per process.

#![allow(dead_code)]

use silica_bench::synth::{synthetic_vault, SyntheticVault};
use std::sync::LazyLock;

/// Notes a whole-vault benchmark walks: enough for every note shape the
/// generator writes, small enough for CPU simulation.
pub const BATCH_NOTES: usize = 300;

/// Files in the vault the link resolver and the quick switcher look through.
pub const LARGE_NOTES: usize = 5_000;

/// The batch the parse, render, index and search benchmarks walk.
pub static BATCH: LazyLock<SyntheticVault> = LazyLock::new(|| synthetic_vault(BATCH_NOTES, 1));

/// A larger vault, for the benchmarks whose cost grows with the file count.
pub static LARGE: LazyLock<SyntheticVault> = LazyLock::new(|| synthetic_vault(LARGE_NOTES, 1));

/// One long note: the first notes of the batch joined, about 100 KB.
pub static LONG_NOTE: LazyLock<String> = LazyLock::new(|| {
    BATCH
        .notes
        .iter()
        .take(50)
        .map(|n| n.body.as_str())
        .collect::<Vec<_>>()
        .join("\n")
});
