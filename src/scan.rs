//! Walks a folder and counts files per folder and rule.

use crate::config::Config;
use anyhow::Result;
use globset::{Glob, GlobSet, GlobSetBuilder};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// How bad a violation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Over the `warn` limit. Does not fail the run.
    Warn,
    /// Over the `error` limit. Fails the run.
    Error,
}

/// One folder that holds too many files for one rule.
#[derive(Debug, PartialEq, Eq)]
pub struct Violation {
    /// The folder, relative to the checked folder (`.` for the root).
    pub folder: PathBuf,
    /// The rule glob.
    pub pattern: String,
    /// Matching files directly in the folder.
    pub count: usize,
    /// The limit that was passed.
    pub limit: usize,
    /// Warning or error.
    pub level: Level,
    /// The rule message, if any.
    pub message: Option<String>,
}

fn glob(pattern: &str) -> Result<globset::GlobMatcher> {
    Ok(Glob::new(pattern)?.compile_matcher())
}

/// Counts the direct files of every folder under `root` and returns the folders over a limit.
/// Files in `.gitignore`, hidden files and excluded files are not counted.
pub fn check(root: &Path, config: &Config) -> Result<Vec<Violation>> {
    let rules = config
        .rules
        .iter()
        .map(|r| glob(&r.pattern))
        .collect::<Result<Vec<_>>>()?;
    let mut exclude = GlobSetBuilder::new();
    for pattern in &config.exclude {
        exclude.add(Glob::new(pattern)?);
    }
    let exclude: GlobSet = exclude.build()?;

    let mut counts: BTreeMap<(PathBuf, usize), usize> = BTreeMap::new();
    for entry in ignore::WalkBuilder::new(root).require_git(false).build() {
        let entry = entry?;
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let rel = entry.path().strip_prefix(root)?;
        if exclude.is_match(rel) {
            continue;
        }
        if let Some(index) = rules.iter().position(|g| g.is_match(rel)) {
            let folder = rel.parent().filter(|p| !p.as_os_str().is_empty());
            let folder = folder.map_or_else(|| PathBuf::from("."), Path::to_path_buf);
            *counts.entry((folder, index)).or_default() += 1;
        }
    }

    Ok(counts
        .into_iter()
        .filter_map(|((folder, index), count)| {
            let rule = &config.rules[index];
            let (level, limit) = match (rule.error, rule.warn) {
                (Some(e), _) if count > e => (Level::Error, e),
                (_, Some(w)) if count > w => (Level::Warn, w),
                _ => return None,
            };
            let pattern = rule.pattern.clone();
            Some(Violation {
                folder,
                pattern,
                count,
                limit,
                level,
                message: rule.message.clone(),
            })
        })
        .collect())
}
