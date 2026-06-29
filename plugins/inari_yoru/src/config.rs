use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct InariYoruConfig {
    #[serde(default = "default_qq_groups")]
    pub(crate) qq_groups: Vec<i64>,
    #[serde(default = "default_qa")]
    pub(crate) qa: Vec<Vec<String>>,
    #[serde(default = "max_context_message")]
    pub(crate) max_context_message: i32,
}

fn default_qq_groups() -> Vec<i64> {
    vec![1044272064, 867785526, 662735370]
}

fn default_qa() -> Vec<Vec<String>> {
    Vec::new()
}

fn max_context_message() -> i32 {
    100
}

pub fn load_config() -> Result<InariYoruConfig, String> {
    let config_path  = "config.toml";
    if !Path::new(config_path).exists() {
        toml::to_string(&InariYoruConfig {
            qq_groups: default_qq_groups(),
            qa: default_qa(),
            max_context_message: max_context_message(),
        })
            .map_err(|e| e.to_string())
            .and_then(|config| {
            File::create(config_path)
                .and_then(|mut f| f.write_all(config.as_bytes()))
                .map_err(|e| e.to_string())
        })?
    }
    fs::read_to_string(config_path)
        .map_err(|e| e.to_string())
        .and_then(|config| {
            toml::from_str::<InariYoruConfig>(&config)
                .map_err(|e| e.to_string())
        })
}