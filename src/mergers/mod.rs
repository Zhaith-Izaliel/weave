pub mod json;
pub mod kdl;
pub mod toml;
pub mod yaml;

use anyhow::Result;
use clap::ValueEnum;
use std::path::PathBuf;

pub trait Merger<DocType> {
    fn merge(&self, left: &DocType, right: &DocType) -> DocType;

    fn write(&self, doc: DocType, out: PathBuf) -> Result<()>;

    fn read(&self, path: PathBuf) -> Result<DocType>;
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum MergeStrategy {
    /// Duplicate values in the left file will **not** be overridden by the values in the right file.
    Ours,
    /// Duplicate values in the left file will be overridden by the values in right file.
    Theirs,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum KdlMergeStrategy {
    /// Duplicate values are kept and added to the document.
    Keep,
    /// Duplicate values in the left file will **not** be overridden by the values in the right file and duplicate sections will be joined.
    Ours,
    /// Duplicate values in the left file will be overridden by the values in right file and duplicate sections will be joined.
    Theirs,
}
