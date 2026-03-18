use crate::buckets::{Bucket, BucketedEntries};
use crate::scan::FileEntry;
use crate::Args;
use anyhow::Result;
use chrono::{DateTime, Local};
use owo_colors::OwoColorize;
use std::time::SystemTime;

pub fn render(buckets: &[BucketedEntries], args: &Args) -> Result<()> {
    if args.json {
        return render_json(buckets);
    }

    for group in buckets {
        render_bucket(group);
    }

    // summary footer — single pass
    let (total, today_count, just_now_count) =
        buckets.iter().fold((0usize, 0usize, 0usize), |(total, today, now), b| {
            let n = b.entries.len();
            (
                total + n,
                today + if matches!(b.bucket, Bucket::Today | Bucket::JustNow) { n } else { 0 },
                now + if b.bucket == Bucket::JustNow { n } else { 0 },
            )
        });

    println!();
    print!("  {}", format!("{} files", total).dimmed());
    if today_count > 0 {
        print!(" · {}", format!("{} today", today_count).green());
    }
    if just_now_count > 0 {
        print!(" · {}", format!("{} just now", just_now_count).bright_cyan());
    }
    println!();

    Ok(())
}

fn render_bucket(group: &BucketedEntries) {
    println!("\n{}", format!("[{}]", group.bucket.label()).bold());
    for entry in &group.entries {
        render_entry(entry, group.bucket);
    }
}

fn render_entry(entry: &FileEntry, bucket: Bucket) {
    let path_str = entry.path.display().to_string();
    let time_str = format_time(entry.modified, bucket);

    let git_sym = entry.git_status.unwrap_or(' ');
    let git_col = match git_sym {
        'M' => format!("{}", "M".yellow()),
        'A' => format!("{}", "A".green()),
        '?' => format!("{}", "?".bright_black()),
        'D' => format!("{}", "D".red()),
        'R' => format!("{}", "R".cyan()),
        _ => " ".to_string(),
    };

    // Pad the plain path before colorizing so ANSI codes don't break alignment
    let path_padded = format!("{:<50}", path_str);
    let (path_col, time_col) = colorize(bucket, &path_padded, &time_str);

    println!("  {} {}  {}", git_col, path_col, time_col);
}

fn colorize(bucket: Bucket, path: &str, time: &str) -> (String, String) {
    match bucket {
        Bucket::JustNow => (
            path.bright_cyan().bold().to_string(),
            time.bright_cyan().to_string(),
        ),
        Bucket::Today => (path.green().to_string(), time.green().to_string()),
        Bucket::Yesterday => (path.yellow().to_string(), time.yellow().to_string()),
        Bucket::ThisWeek | Bucket::LastWeek => {
            (path.white().to_string(), time.white().to_string())
        }
        Bucket::ThisMonth | Bucket::LastMonth => (
            path.bright_black().to_string(),
            time.bright_black().to_string(),
        ),
        Bucket::Older => (path.dimmed().to_string(), time.dimmed().to_string()),
    }
}

pub fn format_time(modified: SystemTime, bucket: Bucket) -> String {
    let now = Local::now();
    let dt: DateTime<Local> = DateTime::from(modified);
    let duration = now.signed_duration_since(dt);

    match bucket {
        Bucket::JustNow => {
            let secs = duration.num_seconds();
            if secs < 60 {
                format!("{}s ago", secs)
            } else {
                format!("{} min ago", duration.num_minutes())
            }
        }
        Bucket::Today => dt.format("%-I:%M %p").to_string(),
        Bucket::Yesterday => dt.format("yesterday %-I:%M %p").to_string(),
        Bucket::ThisWeek | Bucket::LastWeek => dt.format("%a %-m/%-d").to_string(),
        Bucket::ThisMonth | Bucket::LastMonth => dt.format("%b %-d").to_string(),
        Bucket::Older => dt.format("%b %-d %Y").to_string(),
    }
}

fn render_json(buckets: &[BucketedEntries]) -> Result<()> {
    let output: Vec<_> = buckets
        .iter()
        .flat_map(|group| {
            group.entries.iter().map(|entry| {
                let dt: DateTime<Local> = DateTime::from(entry.modified);
                serde_json::json!({
                    "path": entry.path.display().to_string(),
                    "bucket": group.bucket.label(),
                    "modified": dt.to_rfc3339(),
                    "git_status": entry.git_status.map(|c| c.to_string()),
                })
            })
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
