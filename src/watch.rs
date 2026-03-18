use crate::Args;
use anyhow::Result;
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use owo_colors::OwoColorize;
use std::sync::mpsc::channel;
use std::time::Duration;

pub fn run(args: Args) -> Result<()> {
    render_once(&args)?;

    let (tx, rx) = channel::<notify::Result<Event>>();
    let mut watcher = RecommendedWatcher::new(
        move |res| {
            let _ = tx.send(res);
        },
        Config::default(),
    )?;
    watcher.watch(&args.path, RecursiveMode::Recursive)?;

    loop {
        match rx.recv_timeout(Duration::from_millis(500)) {
            Ok(Ok(_)) => {
                // debounce: drain queued events
                std::thread::sleep(Duration::from_millis(150));
                while rx.try_recv().is_ok() {}

                // clear screen and re-render
                print!("\x1b[2J\x1b[H");
                render_once(&args)?;
            }
            Ok(Err(e)) => eprintln!("watch error: {}", e),
            Err(_) => {} // timeout — keep waiting
        }
    }
}

fn render_once(args: &Args) -> Result<()> {
    let entries = crate::scan::collect(args)?;
    let bucketed = crate::buckets::bucket(entries);
    crate::display::render(&bucketed, args)?;
    println!(
        "  {} {}",
        "watching".dimmed(),
        args.path.display().to_string().dimmed()
    );
    Ok(())
}
