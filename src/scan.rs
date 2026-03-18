use crate::Args;
use anyhow::Result;
use ignore::WalkBuilder;
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub modified: SystemTime,
    pub git_status: Option<char>,
}

pub fn collect(args: &Args) -> Result<Vec<FileEntry>> {
    let root = args.path.canonicalize().unwrap_or_else(|_| args.path.clone());
    let git_statuses = crate::git::get_statuses(&root);

    let since = args
        .since
        .as_deref()
        .map(crate::since::parse)
        .transpose()?;

    let mut entries = Vec::new();

    let mut builder = WalkBuilder::new(&root);
    builder
        .max_depth(Some(args.depth))
        .hidden(!args.all)
        .git_ignore(!args.all)
        .git_global(!args.all)
        .git_exclude(!args.all);

    for result in builder.build() {
        let entry = match result {
            Ok(e) => e,
            Err(_) => continue,
        };

        // skip root itself
        if entry.path() == root {
            continue;
        }

        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        if args.files_only && metadata.is_dir() {
            continue;
        }

        let modified = if args.created {
            metadata
                .created()
                .unwrap_or_else(|_| metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH))
        } else {
            metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH)
        };

        if let Some(since_time) = since {
            if modified < since_time {
                continue;
            }
        }

        let rel_path = entry
            .path()
            .strip_prefix(&root)
            .map(|p| PathBuf::from(".").join(p))
            .unwrap_or_else(|_| entry.path().to_path_buf());

        let abs_path = entry.path().to_path_buf();
        let git_status = git_statuses
            .as_ref()
            .and_then(|s| s.get(&abs_path).copied());

        entries.push(FileEntry {
            path: rel_path,
            modified,
            git_status,
        });
    }

    Ok(entries)
}
