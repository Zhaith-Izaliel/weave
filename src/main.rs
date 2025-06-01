mod app;
mod mergers;

use anyhow::{anyhow, Result};
use clap::Parser;

use crate::app::{App, Commands};
use crate::mergers::{kdl::KdlMerger, toml::TomlMerger, Merger};

fn main() -> Result<()> {
    let args = App::parse();
    match args.doc_type {
        Commands::Kdl(kdl_args) => {
            let merger = KdlMerger::new(kdl_args.strategy, kdl_args.kdl_version, kdl_args.format);
            let left = merger.read(kdl_args.left)?;
            let right = merger.read(kdl_args.right)?;

            let doc = merger.merge(&left, &right);
            if let Some(out) = kdl_args.out {
                merger.write(doc, out)?;
            } else {
                println!("{}", doc);
            }
            Ok(())
        }
        Commands::Toml(toml_args) => {
            let merger = TomlMerger::new(toml_args.strategy);
            let left = merger.read(toml_args.left)?;
            let right = merger.read(toml_args.right)?;

            let doc = merger.merge(&left, &right);
            if let Some(out) = toml_args.out {
                merger.write(doc, out)?;
            } else {
                println!("{}", doc);
            }
            Ok(())
        }
        _ => Err(anyhow!("Not implemented.")),
    }
}
