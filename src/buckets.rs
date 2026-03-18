use crate::scan::FileEntry;
use chrono::{DateTime, Datelike, Duration, Local};
use std::time::SystemTime;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Bucket {
    Older,
    LastMonth,
    ThisMonth,
    LastWeek,
    ThisWeek,
    Yesterday,
    Today,
    JustNow,
}

impl Bucket {
    pub fn label(&self) -> &'static str {
        match self {
            Bucket::JustNow => "just now",
            Bucket::Today => "today",
            Bucket::Yesterday => "yesterday",
            Bucket::ThisWeek => "this week",
            Bucket::LastWeek => "last week",
            Bucket::ThisMonth => "this month",
            Bucket::LastMonth => "last month",
            Bucket::Older => "older",
        }
    }
}

pub struct BucketedEntries {
    pub bucket: Bucket,
    pub entries: Vec<FileEntry>,
}

pub fn classify(modified: SystemTime) -> Bucket {
    let now = Local::now();
    let dt: DateTime<Local> = DateTime::from(modified);
    let duration = now.signed_duration_since(dt);

    if duration < Duration::minutes(5) {
        return Bucket::JustNow;
    }

    let today = now.date_naive();
    let date = dt.date_naive();

    if date == today {
        return Bucket::Today;
    }
    if date == today - Duration::days(1) {
        return Bucket::Yesterday;
    }

    // This week: Monday through today
    let days_from_monday = today.weekday().num_days_from_monday() as i64;
    let monday = today - Duration::days(days_from_monday);
    if date >= monday {
        return Bucket::ThisWeek;
    }

    let last_monday = monday - Duration::weeks(1);
    if date >= last_monday {
        return Bucket::LastWeek;
    }

    if date.month() == today.month() && date.year() == today.year() {
        return Bucket::ThisMonth;
    }

    // Last month
    let (last_month_year, last_month) = if today.month() == 1 {
        (today.year() - 1, 12u32)
    } else {
        (today.year(), today.month() - 1)
    };
    if date.month() == last_month && date.year() == last_month_year {
        return Bucket::LastMonth;
    }

    Bucket::Older
}

pub fn bucket(mut entries: Vec<FileEntry>) -> Vec<BucketedEntries> {
    // sort oldest first so newest appears at bottom
    entries.sort_by_key(|e| e.modified);

    let mut buckets: Vec<BucketedEntries> = vec![
        BucketedEntries { bucket: Bucket::Older, entries: vec![] },
        BucketedEntries { bucket: Bucket::LastMonth, entries: vec![] },
        BucketedEntries { bucket: Bucket::ThisMonth, entries: vec![] },
        BucketedEntries { bucket: Bucket::LastWeek, entries: vec![] },
        BucketedEntries { bucket: Bucket::ThisWeek, entries: vec![] },
        BucketedEntries { bucket: Bucket::Yesterday, entries: vec![] },
        BucketedEntries { bucket: Bucket::Today, entries: vec![] },
        BucketedEntries { bucket: Bucket::JustNow, entries: vec![] },
    ];

    for entry in entries {
        let b = classify(entry.modified);
        let slot = buckets.iter_mut().find(|be| be.bucket == b)
            .expect("classify() returned a Bucket variant not present in the slots vec");
        slot.entries.push(entry);
    }

    buckets.retain(|b| !b.entries.is_empty());
    buckets
}
