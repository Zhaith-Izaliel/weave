mod app;
mod mergers;

use anyhow::{anyhow, Result};
use clap::Parser;
use kdl::KdlDocument;

use crate::app::{App, Commands};
use crate::mergers::{Merger, kdl::KdlMerger};

fn main() -> Result<()>{
    let args = App::parse();
    match args.doc_type {
        Commands::Kdl(kdl_args) => {
            
            let merger = KdlMerger::new(kdl_args.strategy, kdl_args.kdl_version);
            let left: KdlDocument = merger.read(kdl_args.left)?;
            let right: KdlDocument = merger.read(kdl_args.right)?;
            
            let doc = merger.merge(&left, &right);
            if let Some(out) = kdl_args.out {
                merger.write(doc, out)?;
            } else {
                println!("{}", doc);
            }
            Ok(())
            
        }
        _ => {
            Err(anyhow!("Not implemented."))
        }
    }
}
