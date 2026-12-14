use anyhow::Result;
use clap::Parser;
use foldercheck::{Config, Level, check, config::FILE_NAME};
use std::path::PathBuf;
use std::process::ExitCode;

/// Fail when a folder holds too many files.
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Folder to check.
    #[arg(default_value = ".")]
    path: PathBuf,
    /// Config file. Default: <PATH>/foldercheck.yml if it exists.
    #[arg(short, long)]
    config: Option<PathBuf>,
    /// Ignore the config file and fail when a folder has more than N matching files.
    #[arg(long, value_name = "N")]
    max: Option<usize>,
    /// Glob of the files that `--max` counts.
    #[arg(long, default_value = "**/*", requires = "max")]
    pattern: String,
}

/// Limit used when there is no config file and no `--max`.
const DEFAULT_MAX: usize = 10;

fn main() -> Result<ExitCode> {
    let args = Args::parse();
    let default_file = args.path.join(FILE_NAME);
    let config = match (args.max, args.config) {
        (Some(max), _) => Config::single(&args.pattern, max),
        (None, Some(file)) => Config::load(&file)?,
        (None, None) if default_file.is_file() => Config::load(&default_file)?,
        (None, None) => Config::single("**/*", DEFAULT_MAX),
    };

    let violations = check(&args.path, &config)?;
    for v in &violations {
        let level = if v.level == Level::Error {
            "error"
        } else {
            "warning"
        };
        let folder = v.folder.display();
        print!(
            "{level}: {folder}/ has {} files matching `{}` (max {})",
            v.count, v.pattern, v.limit
        );
        println!(
            "{}",
            v.message
                .as_deref()
                .map(|m| format!(": {m}"))
                .unwrap_or_default()
        );
    }
    let errors = violations
        .iter()
        .filter(|v| v.level == Level::Error)
        .count();
    if errors > 0 {
        eprintln!("foldercheck: {errors} folder(s) over the limit");
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}
