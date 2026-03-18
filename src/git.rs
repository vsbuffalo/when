use git2::{Repository, Status};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub fn get_statuses(root: &Path) -> Option<HashMap<PathBuf, char>> {
    let repo = Repository::discover(root).ok()?;
    let statuses = repo.statuses(None).ok()?;
    let workdir = repo.workdir()?.to_path_buf();

    let mut map = HashMap::new();
    for entry in statuses.iter() {
        let sym = status_symbol(entry.status());
        if let Some(path_str) = entry.path() {
            map.insert(workdir.join(path_str), sym);
        }
    }

    Some(map)
}

fn status_symbol(status: Status) -> char {
    if status.is_index_new() {
        'A'
    } else if status.is_wt_new() {
        '?'
    } else if status.is_wt_modified() || status.is_index_modified() {
        'M'
    } else if status.is_wt_deleted() || status.is_index_deleted() {
        'D'
    } else if status.is_wt_renamed() || status.is_index_renamed() {
        'R'
    } else {
        ' '
    }
}
