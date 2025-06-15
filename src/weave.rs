use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use serde_json::Map;
use serde_yml::Mapping;
use toml::Table;

use crate::mergers::{json::JsonMerger, toml::TomlMerger, yaml::YamlMerger, MergeStrategy, Merger};

enum DocumentType {
    PathJson(PathBuf),
    PathYaml(PathBuf),
    PathToml(PathBuf),
    Json(Map<String, serde_json::Value>),
    Toml(Table),
    Yaml(Mapping),
}

impl DocumentType {
    pub fn parse(path: PathBuf, strategy: Option<MergeStrategy>) -> Result<Self> {
        let extension = path.extension();

        let extension = match extension {
            Some(ext) => ext,
            None => {
                return Err(anyhow!("The file `{}` does not have an extension. We need an extension to infer the data format we are trying to weave.", path.as_path().display()));
            }
        };

        let extension = match extension.to_str() {
            Some(ext) => ext,
            None => {
                return Err(anyhow!(
                    "Couldn't parse `{}` file extension.",
                    path.as_path().display()
                ));
            }
        };

        match extension {
            "json" => {
                if let Some(unwrapped_strategy) = strategy {
                    let merger = JsonMerger::new(unwrapped_strategy);
                    Ok(Self::Json(merger.read(path)?))
                } else {
                    Ok(Self::PathJson(path))
                }
            }
            "yaml" | "yml" => {
                if let Some(unwrapped_strategy) = strategy {
                    let merger = YamlMerger::new(unwrapped_strategy);
                    Ok(Self::Yaml(merger.read(path)?))
                } else {
                    Ok(Self::PathYaml(path))
                }
            }
            "toml" => {
                if let Some(unwrapped_strategy) = strategy {
                    let merger = TomlMerger::new(unwrapped_strategy);
                    Ok(Self::Toml(merger.read(path)?))
                } else {
                    Ok(Self::PathToml(path))
                }
            }
            _ => Err(anyhow!(
                "The document `{}` is not supported for weaving.",
                path.as_path().display()
            )),
        }
    }

    fn json_value_to_toml_value(val: &serde_json::Value) -> Option<toml::Value> {
        match val {
            serde_json::Value::String(str) => Some(toml::Value::String(str.to_owned())),
            serde_json::Value::Null => None,
            serde_json::Value::Bool(bool) => Some(toml::Value::Boolean(bool.to_owned())),
            serde_json::Value::Number(num) => {
                if !num.is_f64() && !num.is_i64() {
                    return None;
                }
                if let Some(i) = num.as_i64() {
                    Some(toml::Value::Integer(i))
                } else {
                    num.as_f64().map(toml::Value::Float)
                }
            }
            serde_json::Value::Array(vec) => {
                let new_array: Vec<toml::Value> = vec
                    .iter()
                    .filter_map(Self::json_value_to_toml_value)
                    .collect();
                Some(toml::Value::Array(new_array))
            }
            serde_json::Value::Object(object) => Some(toml::Value::Table(
                Self::from_json_to_toml(object).to_owned(),
            )),
        }
    }

    fn from_json_to_toml(json: &Map<String, serde_json::Value>) -> Table {
        let key_values = json.iter().filter_map(|pair| {
            let new_value = Self::json_value_to_toml_value(pair.1);

            new_value.as_ref()?;
            Some((pair.0.to_owned(), new_value.unwrap().to_owned()))
        });

        let mut table = Table::new();
        key_values.for_each(|pair| {
            table.insert(pair.0, pair.1);
        });

        table
    }

    pub fn as_toml(&self) -> Option<Table> {
        match self {
            Self::Toml(val) => Some(val.to_owned()),
            Self::Json(val) => Some(Self::from_json_to_toml(val).to_owned()),
            Self::Yaml(_val) => None,
            _ => None,
        }
    }
}

pub struct Weaver {
    strategy: MergeStrategy,
}

impl Weaver {
    pub fn weave(&self, left: PathBuf, right: PathBuf, out: Option<PathBuf>) -> Result<()> {
        let left = DocumentType::parse(left, Some(self.strategy))?;
        let right = DocumentType::parse(right, Some(self.strategy))?;

        Ok(())
    }
}
