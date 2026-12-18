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
}

/// Minutes in one day.
const DAY: u32 = 24 * 60;

/// Helper: minutes from `now` until `prayer`.
/// If the prayer already passed today, counts until the same time tomorrow.
pub fn minutes_until_next(now: u32, prayer: u32) -> u32 {
    (prayer + DAY - now) % DAY
}

/// Which prayer is next, and how many minutes until it.
/// `times` = today's five prayer times, in minutes since midnight, in order.
/// Exactly at a prayer's time, that prayer is returned with 0 minutes (Athan now).
pub fn next_prayer(now: u32, times: [u32; 5]) -> (Prayer, u32) {
    // Walk prayers and times side by side: (Fajr, 300), (Dhuhr, 720), ...
    for (prayer, time) in Prayer::ALL.iter().zip(times.iter()) {
        // The first prayer that hasn't passed yet is the next one.
        if *time >= now {
            return (*prayer, *time - now);
        }
    }
    // Every prayer today has passed: the next one is tomorrow's Fajr.
    (Prayer::Fajr, minutes_until_next(now, times[0]))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper for readable tests: hm(17, 5) = 17:05 in minutes.
    fn hm(hours: u32, minutes: u32) -> u32 {
        hours * 60 + minutes
    }

    // Example day: Fajr 05:00, Dhuhr 12:00, Asr 15:00, Maghrib 17:05, Isha 18:30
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
}
