mod app;
mod mergers;
mod weave;

use crate::app::{App, Commands};
use crate::mergers::{
    json::JsonMerger, kdl::KdlMerger, toml::TomlMerger, yaml::YamlMerger, Merger,
};
use anyhow::{anyhow, Context, Result};
use clap::Parser;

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
        Commands::Yaml(yaml_args) => {
            let merger = YamlMerger::new(yaml_args.strategy);
            let left = merger.read(yaml_args.left)?;
            let right = merger.read(yaml_args.right)?;

            let doc = merger.merge(&left, &right);
            if let Some(out) = yaml_args.out {
                merger.write(doc, out)?;
            } else {
                let parsed_doc = serde_yml::to_string(&doc)
                    .context("Failed to parse the serialized values from `doc`")?;
                println!("{}", parsed_doc);
            }
            Ok(())
        }
        Commands::Json(json_args) => {
            let merger = JsonMerger::new(json_args.strategy);
            let left = merger.read(json_args.left)?;
            let right = merger.read(json_args.right)?;

            let doc = merger.merge(&left, &right);
            if let Some(out) = json_args.out {
                merger.write(doc, out)?;
            } else {
                let parsed_doc = serde_json::to_string(&doc)
                    .context("Failed to parse the serialized values from `doc`")?;
                println!("{}", parsed_doc);
            }
            Ok(())
        }
        Commands::Weave(_weave_args) => Err(anyhow!("Not implemented!")),
    }
}
