//! Day or night, from Plasma's NightTime schedule (SPEC.md §6).

/// One NightTime cycle in ms since the epoch: (noon, morning start, morning end,
/// evening start, evening end).
pub type Cycle = (i64, i64, i64, i64, i64);

const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// Sunrise and sunset: the middle of the morning transition and of the evening one.
fn turns(&(_, ms, me, es, ee): &Cycle) -> (i64, i64) {
    (ms + (me - ms) / 2, es + (ee - es) / 2)
}

/// Day runs from sunrise to sunset.
pub fn is_day(now_ms: i64, cycles: &[Cycle]) -> bool {
    cycles.iter().map(turns).any(|(sunrise, sunset)| (sunrise..sunset).contains(&now_ms))
}

/// Has the sun risen or set between `then_ms` and now? NightTime's schedule starts today, so
/// yesterday's turns are taken to be a day before the first ones it lists.
pub fn turned_since(then_ms: i64, now_ms: i64, cycles: &[Cycle]) -> bool {
    let passed = |t: i64| then_ms < t && t <= now_ms;
    let yesterday = cycles.first().map(turns).map(|(rise, set)| (rise - DAY_MS, set - DAY_MS));
    now_ms - then_ms >= DAY_MS || cycles.iter().map(turns).chain(yesterday).any(|(rise, set)| passed(rise) || passed(set))
}

#[cfg(test)]
mod tests {
    use super::*;

    // a real cycle from knighttimed (Istanbul, 2026-11-01)
    const CYCLE: Cycle = (1793440088000, 1793419543000, 1793421251000, 1793458924000, 1793460633000);

    #[test]
    fn noon_is_day() {
        assert!(is_day(CYCLE.0, &[CYCLE]));
    }

    #[test]
    fn before_dawn_and_after_dusk_are_night() {
        assert!(!is_day(CYCLE.1 - 1, &[CYCLE]));
        assert!(!is_day(CYCLE.4 + 1, &[CYCLE]));
        assert!(!is_day(CYCLE.0, &[]));
    }

    #[test]
    fn switches_mid_transition() {
        let mid_morning = CYCLE.1 + (CYCLE.2 - CYCLE.1) / 2;
        assert!(!is_day(mid_morning - 1, &[CYCLE]));
        assert!(is_day(mid_morning, &[CYCLE]));
    }

    #[test]
    fn a_turn_while_nobody_watched() {
        const HOUR: i64 = 60 * 60 * 1000;
        let (sunrise, sunset) = turns(&CYCLE);
        // off last night, on at noon; the schedule only knows today
        assert!(turned_since(sunset - DAY_MS + 5 * HOUR, CYCLE.0, &[CYCLE]));
        // off yesterday afternoon, on before dawn
        assert!(turned_since(sunset - DAY_MS - HOUR, sunrise - HOUR, &[CYCLE]));
        // the same day, or the same night: a look picked by hand holds
        assert!(!turned_since(CYCLE.0 - HOUR, CYCLE.0, &[CYCLE]));
        assert!(!turned_since(sunrise - 3 * HOUR, sunrise - HOUR, &[CYCLE]));
        // days ago
        assert!(turned_since(CYCLE.0 - 3 * DAY_MS, CYCLE.0, &[CYCLE]));
    }
}
