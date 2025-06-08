use super::{MergeStrategy, Merger};
use anyhow::{anyhow, Context, Result};
use serde_yml::{Mapping, Value};
use std::fs;
use std::path::PathBuf;

pub struct YamlMerger {
    strategy: MergeStrategy,
}

impl YamlMerger {
    pub fn new(strategy: MergeStrategy) -> Self {
        Self { strategy }
    }
}

impl Merger<Mapping> for YamlMerger {
    fn merge(&self, left: &Mapping, right: &Mapping) -> Mapping {
        if left.is_empty() {
            return right.clone();
        }

        if right.is_empty() {
            return left.clone();
        }

        let mut doc = Mapping::new();

        let mut keys_iterator: Vec<&str> = left
            .keys()
            .chain(right.keys())
            .filter_map(|key| key.as_str())
            .collect();
        keys_iterator.sort();

        keys_iterator.dedup_by(|a, b| *a == *b);
        let keys_iterator = keys_iterator.iter().map(|key| key.to_owned());

        keys_iterator.for_each(|key| {
            let value: Value = if left.contains_key(key) && right.contains_key(key) {
                let left_val = left.get(key).unwrap().to_owned();
                let right_val = right.get(key).unwrap().to_owned();

                if left_val.is_mapping() && right_val.is_mapping() {
                    Value::Mapping(self.merge(
                        left_val.as_mapping().unwrap(),
                        right_val.as_mapping().unwrap(),
                    ))
                } else {
                    match self.strategy {
                        MergeStrategy::Ours => left_val,
                        MergeStrategy::Theirs => right_val,
                    }
                }
            } else {
                left.get(key).or(right.get(key)).unwrap().to_owned()
            };

            doc.insert(Value::from(key.to_owned()), value.clone());
        });

        doc.to_owned()
    }

    fn write(&self, doc: Mapping, out: PathBuf) -> Result<()> {
        let parsed_doc = serde_yml::to_string(&doc).context(format!(
            "Failed to parse the serialized values from `doc` to a string, for the file `{}`",
            out.as_path().display()
        ))?;

        fs::write(out.clone(), parsed_doc).context(format!(
            "Failed to write JSON document to file `{}`",
            out.as_path().display()
        ))?;

        Ok(())
    }

    fn read(&self, path: PathBuf) -> Result<Mapping> {
        let doc = fs::read_to_string(path.clone()).context(format!(
            "Failed to read file `{}`.",
            path.as_path().display()
        ))?;

        let doc = serde_yml::from_str::<Mapping>(doc.as_str()).context(format!(
            "Failed to parse YAML file `{}`",
            path.as_path().display()
        ))?;

        let number_of_keys = doc.iter().count();
        if number_of_keys != doc.iter().filter_map(|k| k.0.as_str()).count() {
            return Err(anyhow!(
                "The file `{}` has keys that are not strings. Refusing to evaluate YAML document.",
                path.as_path().display()
            ));
        }

        Ok(doc)
    }
}
