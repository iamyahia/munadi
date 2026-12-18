use std::thread;
use std::time::Duration;

use athan_core::{next_prayer, prayer_times, Location, Prayer, Preset};
use chrono::{Local, NaiveDate, Timelike};
use notify_rust::{Notification, Timeout, Urgency};

/// How often the daemon wakes up to check the clock.
const CHECK_EVERY: Duration = Duration::from_secs(20);

fn main() {
    let erbil = Location {
        latitude: 36.19,
        longitude: 44.01,
    };
    let preset = Preset::Kurdistan;

    // `cargo run -p athan-daemon -- --test` shows one notification and exits.
    if std::env::args().any(|arg| arg == "--test") {
        notify(Prayer::Maghrib);
        return;
    }

    println!(
        "Munadi daemon started. Checking every {} seconds.",
        CHECK_EVERY.as_secs()
    );

    // Remember the last Athan we announced, so we never announce it twice.
    let mut last_announced: Option<(NaiveDate, Prayer)> = None;

    loop {
        let now = Local::now();
        let today = now.date_naive();

        // Recalculated on every check: cheap, and it handles midnight,
        // timezone changes and waking from sleep for free.
        match local_minutes(today, erbil, preset) {
            Ok(times) => {
                let now_minutes = now.hour() * 60 + now.minute();
                let (prayer, minutes_left) = next_prayer(now_minutes, times);

                if minutes_left == 0 && last_announced != Some((today, prayer)) {
                    println!("{} Athan: {:?}", now.format("%H:%M"), prayer);
                    notify(prayer);
                    last_announced = Some((today, prayer));
                }
            }
            Err(error) => eprintln!("Could not calculate prayer times: {}", error),
        }

        thread::sleep(CHECK_EVERY);
    }
}

/// Today's five prayer times as "minutes since midnight" in local time.
fn local_minutes(date: NaiveDate, location: Location, preset: Preset) -> Result<[u32; 5], String> {
    let times = prayer_times(date, location, preset)?;
    Ok(times.map(|t| {
        let local = t.with_timezone(&Local);
        local.hour() * 60 + local.minute()
    }))
}

/// Show a desktop notification through D-Bus (org.freedesktop.Notifications).
fn notify(prayer: Prayer) {
    let result = Notification::new()
        .appname("Munadi")
        .summary(&format!("It's time for {:?}", prayer))
        .body(&format!("ئێستا کاتی بانگی  {:?}", prayer))
        .icon("clock")
        .urgency(Urgency::Critical) // stays on screen until dismissed
        .timeout(Timeout::Never)
        .show();

    if let Err(error) = result {
        eprintln!("Could not show notification: {}", error);
    }
}
