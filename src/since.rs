use anyhow::{anyhow, Result};
use chrono::{DateTime, Datelike, Duration, Local, TimeZone, Weekday};
use std::time::SystemTime;

pub fn parse(s: &str) -> Result<SystemTime> {
    let now = Local::now();
    let dt = parse_dt(s.trim(), now)?;
    Ok(SystemTime::from(dt))
}

fn parse_dt(s: &str, now: DateTime<Local>) -> Result<DateTime<Local>> {
    match s.to_lowercase().as_str() {
        "today" => {
            let start = now.date_naive().and_hms_opt(0, 0, 0)
                .ok_or_else(|| anyhow!("could not construct midnight datetime"))?;
            now.timezone().from_local_datetime(&start).single()
                .ok_or_else(|| anyhow!("ambiguous local time for 'today'"))
        }
        "yesterday" => {
            let start = (now - Duration::days(1))
                .date_naive()
                .and_hms_opt(0, 0, 0)
                .ok_or_else(|| anyhow!("could not construct midnight datetime"))?;
            now.timezone().from_local_datetime(&start).single()
                .ok_or_else(|| anyhow!("ambiguous local time for 'yesterday'"))
        }
        day @ ("monday" | "tuesday" | "wednesday" | "thursday" | "friday" | "saturday"
        | "sunday") => {
            let target = match day {
                "monday" => Weekday::Mon,
                "tuesday" => Weekday::Tue,
                "wednesday" => Weekday::Wed,
                "thursday" => Weekday::Thu,
                "friday" => Weekday::Fri,
                "saturday" => Weekday::Sat,
                "sunday" => Weekday::Sun,
                _ => unreachable!(),
            };
            let mut date = now.date_naive();
            for _ in 0..7 {
                if date.weekday() == target {
                    break;
                }
                date -= Duration::days(1);
            }
            let start = date.and_hms_opt(0, 0, 0)
                .ok_or_else(|| anyhow!("could not construct midnight datetime"))?;
            now.timezone().from_local_datetime(&start).single()
                .ok_or_else(|| anyhow!("ambiguous local time for '{}'", day))
        }
        s => parse_duration(s, now),
    }
}

/// Parse duration strings like "2h", "30m", "1d", "2w", "90s", "1h30m"
fn parse_duration(s: &str, now: DateTime<Local>) -> Result<DateTime<Local>> {
    let mut total_secs: i64 = 0;
    let mut num_str = String::new();

    for ch in s.chars() {
        if ch.is_ascii_digit() {
            num_str.push(ch);
        } else {
            if num_str.is_empty() {
                return Err(anyhow!("Expected a number before '{}' in {:?}", ch, s));
            }
            let n: i64 = num_str.parse()
                .map_err(|_| anyhow!("Invalid number {:?} in {:?}", num_str, s))?;
            num_str.clear();
            total_secs += match ch {
                's' => n,
                'm' => n * 60,
                'h' => n * 3600,
                'd' => n * 86400,
                'w' => n * 604800,
                _ => return Err(anyhow!("Unknown time unit '{}' in {:?}", ch, s)),
            };
        }
    }

    if total_secs == 0 {
        return Err(anyhow!(
            "Could not parse time expression {:?}\nExamples: 2h, 30m, 1d, yesterday, monday",
            s
        ));
    }

    Ok(now - Duration::seconds(total_secs))
}
