use athan_core::{next_prayer, Prayer};

fn main() {
    // Still fake times for now. Step 2b replaces these with real ones.
    let times = [5 * 60, 12 * 60, 15 * 60, 17 * 60 + 5, 18 * 60 + 30];
    let now = 18 * 60;

    let (prayer, minutes) = next_prayer(now, times);
    println!("Next prayer: {:?} in {} minutes", prayer, minutes);

    // A match must cover all five prayers, or it won't compile.
    let arabic = match prayer {
        Prayer::Fajr => "الفجر",
        Prayer::Dhuhr => "الظهر",
        Prayer::Asr => "العصر",
        Prayer::Maghrib => "المغرب",
        Prayer::Isha => "العشاء",
    };
    println!("{}", arabic);
}
