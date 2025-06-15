use crate::mergers::{KdlMergeStrategy, MergeStrategy};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct App {
    /// Subcommand to define the doc type of the entered values
    #[command(subcommand)]
    pub doc_type: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Merge KDL files together
    Kdl(KdlArgs),
    /// Merge JSON files together
    Json(DocArgs),
    /// Merge YAML files together
    Yaml(DocArgs),
    /// Merge TOML files together
    Toml(DocArgs),
    /// Weave two files together of different data format, outputting a new file in a specific format. Currently works with TOML, JSON and YAML.
    Weave(WeaveArgs),
}

#[derive(Args)]
pub struct WeaveArgs {
    /// The file to weave values into
    pub left: PathBuf,
    /// The file to weave values from
    pub right: PathBuf,
    /// The out file. If omitted, it will write the result to stdout
    pub out: Option<PathBuf>,
    /// The merge strategy to use.
    #[arg(short, long, value_enum, default_value_t = MergeStrategy::Ours)]
    pub strategy: MergeStrategy,
}

#[derive(Args)]
pub struct DocArgs {
    /// The file to merge values into
    pub left: PathBuf,

    /// The file to merge values from
    pub right: PathBuf,

    /// The out file. If omitted, it will write the result to stdout
    pub out: Option<PathBuf>,

    /// The merge strategy to use.
    #[arg(short, long, value_enum, default_value_t = MergeStrategy::Ours)]
    pub strategy: MergeStrategy,
}

#[derive(Args)]
pub struct KdlArgs {
    /// The file to merge values into
    pub left: PathBuf,

    /// The file to merge values from
    pub right: PathBuf,

    /// The out file. If omitted, it will write the result to stdout
    pub out: Option<PathBuf>,

    /// The merge strategy to use.
    #[arg(short, long, value_enum, default_value_t = KdlMergeStrategy::Keep)]
    pub strategy: KdlMergeStrategy,

    /// The KDL specification version to use.
    #[arg(short = 'k', long = "kdl-version", value_enum, default_value_t = KdlVersion::V2)]
    pub kdl_version: KdlVersion,

    /// Whether to format the file after merging, or keeping the formatting of the <LEFT> file.
    #[arg(short, long, value_enum, default_value_t = KdlFormatOption::No)]
    pub format: KdlFormatOption,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum KdlVersion {
    V1,
    V2,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum KdlFormatOption {
    No,
    Yes,
    RemoveComments,
}
