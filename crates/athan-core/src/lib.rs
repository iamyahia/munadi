use chrono::{DateTime, NaiveDate, Utc};

/// The five daily prayers, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prayer {
    Fajr,
    Dhuhr,
    Asr,
    Maghrib,
    Isha,
}

impl Prayer {
    pub const ALL: [Prayer; 5] = [
        Prayer::Fajr,
        Prayer::Dhuhr,
        Prayer::Asr,
        Prayer::Maghrib,
        Prayer::Isha,
    ];

    /// Translate OUR Prayer into the library's Prayer.
    /// Private: the rest of Munadi never needs to know `salah` exists.
    fn to_salah(self) -> salah::Prayer {
        match self {
            Prayer::Fajr => salah::Prayer::Fajr,
            Prayer::Dhuhr => salah::Prayer::Dhuhr,
            Prayer::Asr => salah::Prayer::Asr,
            Prayer::Maghrib => salah::Prayer::Maghrib,
            Prayer::Isha => salah::Prayer::Isha,
        }
    }
}

/// A place on Earth, in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
}

/// A named set of calculation settings, matching an official timetable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// Matches the local Erbil timetable (checked on 2026-12-18 only, needs more dates).
    Kurdistan,
    /// Muslim World League: Fajr 18°, Isha 17°. A common worldwide default.
    MuslimWorldLeague,
}

impl Preset {
    fn parameters(self) -> salah::Parameters {
        match self {
            Preset::Kurdistan => {
                let mut p = salah::Configuration::with(
                    salah::Method::MuslimWorldLeague,
                    salah::Madhab::Shafi,
                );
                p.fajr_angle = 14.3;
                p.isha_angle = 16.0;
                // minutes: fajr, sunrise, dhuhr, asr, maghrib, isha
                p.adjustments = salah::TimeAdjustment::new(0, 0, 10, 4, 7, 0);
                p
            }
            Preset::MuslimWorldLeague => {
                salah::Configuration::with(salah::Method::MuslimWorldLeague, salah::Madhab::Shafi)
            }
        }
    }
}

/// The five prayer times for one day, in UTC, in the order of `Prayer::ALL`.
pub fn prayer_times(
    date: NaiveDate,
    location: Location,
    preset: Preset,
) -> Result<[DateTime<Utc>; 5], String> {
    let times = salah::PrayerSchedule::new()
        .on(date)
        .for_location(salah::Coordinates::new(
            location.latitude,
            location.longitude,
        ))
        .with_configuration(preset.parameters())
        .calculate()?; // `?` = if this failed, return the error right away

    Ok(Prayer::ALL.map(|prayer| times.time(prayer.to_salah())))
}

/// Minutes in one day.
const DAY: u32 = 24 * 60;

/// Minutes from `now` until `prayer`, wrapping to tomorrow if it already passed.
pub fn minutes_until_next(now: u32, prayer: u32) -> u32 {
    (prayer + DAY - now) % DAY
}

/// Which prayer is next, and how many minutes until it.
/// `times` = today's five prayer times, in minutes since midnight, in order.
pub fn next_prayer(now: u32, times: [u32; 5]) -> (Prayer, u32) {
    for (prayer, time) in Prayer::ALL.iter().zip(times.iter()) {
        if *time >= now {
            return (*prayer, *time - now);
        }
    }
    (Prayer::Fajr, minutes_until_next(now, times[0]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::FixedOffset;

    fn hm(hours: u32, minutes: u32) -> u32 {
        hours * 60 + minutes
    }

    fn example_times() -> [u32; 5] {
        [hm(5, 0), hm(12, 0), hm(15, 0), hm(17, 5), hm(18, 30)]
    }

    #[test]
    fn before_fajr() {
        assert_eq!(next_prayer(hm(4, 0), example_times()), (Prayer::Fajr, 60));
    }

    #[test]
    fn afternoon_gives_asr() {
        assert_eq!(next_prayer(hm(13, 0), example_times()), (Prayer::Asr, 120));
    }

    #[test]
    fn after_maghrib_gives_isha() {
        assert_eq!(next_prayer(hm(18, 0), example_times()), (Prayer::Isha, 30));
    }

    #[test]
    fn after_isha_gives_tomorrows_fajr() {
        assert_eq!(next_prayer(hm(20, 0), example_times()), (Prayer::Fajr, 540));
    }

    #[test]
    fn exactly_at_prayer_time() {
        assert_eq!(
            next_prayer(hm(17, 5), example_times()),
            (Prayer::Maghrib, 0)
        );
    }

    #[test]
    fn at_midnight() {
        assert_eq!(next_prayer(hm(0, 0), example_times()), (Prayer::Fajr, 300));
    }

    /// Real-world check: Erbil's official timetable for 2026-12-18.
    #[test]
    fn kurdistan_preset_matches_erbil_timetable() {
        let erbil = Location {
            latitude: 36.19,
            longitude: 44.01,
        };
        let date = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let erbil_tz = FixedOffset::east_opt(3 * 3600).unwrap(); // UTC+3

        let times = prayer_times(date, erbil, Preset::Kurdistan).unwrap();
        let shown: Vec<String> = times
            .iter()
            .map(|t| t.with_timezone(&erbil_tz).format("%H:%M").to_string())
            .collect();

        assert_eq!(shown, ["05:56", "12:11", "14:38", "16:58", "18:13"]);
    }
}
