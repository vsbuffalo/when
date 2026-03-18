use crate::Args;
use anyhow::{anyhow, Result};
use std::io::Write;
use std::process::{Command, Stdio};

pub fn run(args: Args) -> Result<()> {
    let mut entries = crate::scan::collect(&args)?;

    if entries.is_empty() {
        println!("No files found.");
        return Ok(());
    }

    // newest first for interactive browsing
    entries.sort_by(|a, b| b.modified.cmp(&a.modified));

    let paths: Vec<String> = entries
        .iter()
        .map(|e| e.path.display().to_string())
        .collect();

    let mut fzf = Command::new("fzf")
        .args(["--ansi", "--reverse", "--border", "--prompt=when> "])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| anyhow!("fzf not found — install with: brew install fzf"))?;

    if let Some(mut stdin) = fzf.stdin.take() {
        stdin.write_all(paths.join("\n").as_bytes())?;
    }

    let output = fzf.wait_with_output()?;
    if output.status.success() {
        let selected = String::from_utf8(output.stdout)?.trim().to_string();
        if !selected.is_empty() {
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());
            Command::new(&editor).arg(&selected).status()?;
        }
    }

    Ok(())
}
