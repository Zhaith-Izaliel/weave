use super::{MergeStrategy, Merger};
use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;
use toml::{Table, Value};

pub struct TomlMerger {
    strategy: MergeStrategy,
}

impl TomlMerger {
    pub fn new(strategy: MergeStrategy) -> Self {
        Self { strategy }
    }
}

impl Merger<Table> for TomlMerger {
    fn merge(&self, left: &Table, right: &Table) -> Table {
        if left.is_empty() {
            return right.clone();
        }

        if right.is_empty() {
            return left.clone();
        }

        let mut doc = Table::new();

        let mut keys_iterator: Vec<&String> = left.keys().chain(right.keys()).collect();
        keys_iterator.sort();
        keys_iterator.dedup_by(|a, b| *a == *b);
        let keys_iterator = keys_iterator.iter().map(|key| key.to_owned());

        keys_iterator.for_each(|key| {
            let value: Value = if left.contains_key(key) && right.contains_key(key) {
                let left_val = left.get(key).unwrap().to_owned();
                let right_val = right.get(key).unwrap().to_owned();

                if left_val.is_table() && right_val.is_table() {
                    Value::Table(
                        self.merge(left_val.as_table().unwrap(), right_val.as_table().unwrap()),
                    )
                } else {
                    match self.strategy {
                        MergeStrategy::Ours => left_val,
                        MergeStrategy::Theirs => right_val,
                    }
                }
            } else {
                left.get(key).or(right.get(key)).unwrap().to_owned()
            };

            doc.insert(key.clone(), value.clone());
        });

        doc.to_owned()
    }

    fn write(&self, doc: Table, out: PathBuf) -> Result<()> {
        let parsed_doc = toml::to_string(&doc).context(format!(
            "Failed to parse the serialized values from `doc` to a string, for the file `{}`",
            out.as_path().display()
        ))?;

        fs::write(out.clone(), parsed_doc).context(format!(
            "Failed to write TOML document to file `{}`",
            out.as_path().display()
        ))?;

        Ok(())
    }

    fn read(&self, path: PathBuf) -> Result<Table> {
        let doc = fs::read_to_string(path.clone()).context(format!(
            "Failed to read file `{}`.",
            path.as_path().display()
        ))?;

        let doc = toml::from_str::<Table>(doc.as_str()).context(format!(
            "Failed to parse TOML file `{}`",
            path.as_path().display()
        ))?;

        Ok(doc)
    }
}
