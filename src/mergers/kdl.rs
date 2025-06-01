use crate::app::{KdlFormatOption, KdlVersion};

use super::{KdlMergeStrategy, Merger};
use anyhow::{Context, Result};
use kdl::{KdlDocument, KdlNode};
use std::{fs, path::PathBuf};

pub struct KdlMerger {
    strategy: KdlMergeStrategy,

    kdl_version: KdlVersion,

    format: KdlFormatOption,
}

impl KdlMerger {
    pub fn new(
        strategy: KdlMergeStrategy,
        kdl_version: KdlVersion,
        format: KdlFormatOption,
    ) -> Self {
        Self {
            strategy,
            kdl_version,
            format,
        }
    }

    fn find_node<'a>(node: &'a KdlNode, nodes_in_level: &'a [KdlNode]) -> Option<&'a KdlNode> {
        nodes_in_level.iter().find(|current| {
            let mut same = true;
            same &= current.ty() == node.ty();
            same &= current.entries().iter().eq(node.entries().iter());
            same &= current.name().eq(node.name());
            same
        })
    }

    fn merge_nodes(&self, left_nodes: &[KdlNode], right_nodes: &[KdlNode]) -> Vec<KdlNode> {
        let non_existing_right_nodes = right_nodes.iter().filter_map(|node| {
            if KdlMerger::find_node(node, left_nodes).is_none() {
                return Some(node.clone());
            }
            None
        });

        let merged_left_nodes = left_nodes.iter().map(|node| {
            if let Some(duplicate) = KdlMerger::find_node(node, right_nodes) {
                let mut new_node = match self.strategy {
                    KdlMergeStrategy::Ours => node.clone(),
                    KdlMergeStrategy::Theirs => duplicate.clone(),
                    _ => panic!("You used an unsupported strategy in `merge_nodes_non_unique`, you should not be there."),
                };

                match duplicate.children() {
                    Some(right) => {
                        if let Some(left) = node.children() {
                            let doc = self.merge(left, right);
                            new_node.set_children(doc);
                            return new_node;
                        }
                        return new_node;
                    }
                    None => {
                        return new_node;
                    }
                }
            }
            node.clone()
        });

        let mut doc_nodes = vec![];
        doc_nodes.extend(non_existing_right_nodes);
        doc_nodes.extend(merged_left_nodes);
        doc_nodes
    }
}

impl Merger<KdlDocument> for KdlMerger {
    fn merge(&self, left: &KdlDocument, right: &KdlDocument) -> KdlDocument {
        if right.is_empty() {
            return left.clone();
        }

        if left.is_empty() {
            return right.clone();
        }

        let mut doc = left.clone();

        let doc_nodes = doc.nodes_mut();
        let left_nodes = left.nodes();
        let right_nodes = right.nodes();

        doc_nodes.clear();

        match self.strategy {
            KdlMergeStrategy::Keep => {
                doc_nodes.extend_from_slice(left_nodes);
                doc_nodes.extend_from_slice(right_nodes);
            }
            _ => {
                doc_nodes.extend(self.merge_nodes(left_nodes, right_nodes));
            }
        }

        match self.format {
            KdlFormatOption::Yes => doc.autoformat(),
            KdlFormatOption::RemoveComments => doc.autoformat_no_comments(),
            KdlFormatOption::No => {}
        }

        match self.kdl_version {
            KdlVersion::V1 => doc.ensure_v1(),
            KdlVersion::V2 => doc.ensure_v2(),
        }

        doc
    }

    fn write(&self, doc: KdlDocument, out: PathBuf) -> Result<()> {
        fs::write(out.clone(), doc.to_string()).context(format!(
            "Failed to write KDL document to file `{}`",
            out.as_path().display()
        ))?;

        Ok(())
    }

    fn read(&self, path: PathBuf) -> Result<KdlDocument> {
        let doc = fs::read_to_string(path.clone()).context(format!(
            "Failed to read file `{}`.",
            path.as_path().display()
        ))?;

        let doc = match self.kdl_version {
            KdlVersion::V1 => KdlDocument::parse_v1(doc.as_str()).context(format!(
                "Failed to parse KDL document (Version 1) at `{}`.",
                path.as_path().display()
            ))?,
            KdlVersion::V2 => KdlDocument::parse_v2(doc.as_str()).context(format!(
                "Failed to parse KDL document (Version 2) at `{}`.",
                path.as_path().display()
            ))?,
        };

        Ok(doc)
    }
}
