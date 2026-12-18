use athan_core::{next_prayer, prayer_times, Location, Preset};
use chrono::{Local, Timelike};

fn main() {
    let erbil = Location {
        latitude: 36.19,
        longitude: 44.01,
    };
    let now = Local::now();

    let times = match prayer_times(now.date_naive(), erbil, Preset::Kurdistan) {
        Ok(times) => times,
        Err(error) => {
            eprintln!("Could not calculate prayer times: {}", error);
            return;
        }
    };

    // Convert each UTC time into "minutes since midnight" in local time.
    let local_minutes = times.map(|t| {
        let local = t.with_timezone(&Local);
        local.hour() * 60 + local.minute()
    });

    for (prayer, minutes) in athan_core::Prayer::ALL.iter().zip(local_minutes.iter()) {
        println!(
            "{:<8} {:02}:{:02}",
            format!("{:?}", prayer),
            minutes / 60,
            minutes % 60
        );
    }

    let now_minutes = now.hour() * 60 + now.minute();
    let (prayer, minutes_left) = next_prayer(now_minutes, local_minutes);
    println!(
        "\nNext: {:?} in {}h {}m",
        prayer,
        minutes_left / 60,
        minutes_left % 60
    );
}
