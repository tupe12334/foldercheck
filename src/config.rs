//! The `foldercheck.yml` file format.

use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

/// Default config file name, looked up in the checked folder.
pub const FILE_NAME: &str = "foldercheck.yml";

/// All rules and excludes for one run.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Rules in priority order. The first rule that matches a file owns it.
    pub rules: Vec<Rule>,
    /// Globs for files that are never counted.
    #[serde(default)]
    pub exclude: Vec<String>,
}

/// A file-count limit for the files that match one glob.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// Glob matched against the file path relative to the checked folder.
    pub pattern: String,
    /// More matching files than this in one folder gives a warning.
    pub warn: Option<usize>,
    /// More matching files than this in one folder fails the run.
    pub error: Option<usize>,
    /// Extra text shown with each violation of this rule.
    pub message: Option<String>,
}

impl Config {
    /// Reads and validates a YAML config file.
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        let config: Self =
            serde_yaml::from_str(&text).with_context(|| format!("parse {}", path.display()))?;
        if let Some(rule) = config
            .rules
            .iter()
            .find(|r| r.warn.is_none() && r.error.is_none())
        {
            anyhow::bail!("rule `{}` needs `warn` or `error`", rule.pattern);
        }
        Ok(config)
    }

    /// One rule for all files: used when no config file exists, or with `--max`.
    pub fn single(pattern: &str, error: usize) -> Self {
        let rule = Rule {
            pattern: pattern.into(),
            warn: None,
            error: Some(error),
            message: None,
        };
        Self {
            rules: vec![rule],
            exclude: vec![],
        }
    }
}
