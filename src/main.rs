mod buckets;
mod display;
mod git;
mod interactive;
mod scan;
mod since;
mod watch;

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug, Clone)]
#[command(name = "when", about = "Show files grouped by when they were last modified")]
pub struct Args {
    /// Directory to scan
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Include files ignored by .gitignore
    #[arg(long, short)]
    pub all: bool,

    /// Only show files modified since (e.g. "2h", "30m", "yesterday", "monday")
    #[arg(long)]
    pub since: Option<String>,

    /// Maximum directory depth
    #[arg(long, short, default_value = "5")]
    pub depth: usize,

    /// Interactive mode: fuzzy select a file to open in $EDITOR (requires fzf)
    #[arg(long, short)]
    pub interactive: bool,

    /// Watch mode: refresh display on file changes
    #[arg(long, short)]
    pub watch: bool,

    /// Show only files, not directories
    #[arg(long, short = 'f')]
    pub files_only: bool,

    /// Sort by created time instead of modified time
    #[arg(long, short)]
    pub created: bool,

    /// Output as JSON
    #[arg(long)]
    pub json: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.watch {
        watch::run(args)
    } else if args.interactive {
        interactive::run(args)
    } else {
        let entries = scan::collect(&args)?;
        let bucketed = buckets::bucket(entries);
        display::render(&bucketed, &args)?;
        Ok(())
    }
}
