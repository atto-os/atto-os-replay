//! attos-replay: canonical event log foundation.
//!
//! Events are ordered by `(tick, admission)`, deduplicated, and compared
//! against a reference log. Comparison reports `Match` or the first
//! `Mismatch` index. All operations are pure and deterministic.

/// A scheduled event: ordered by (tick, admission sequence).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Event {
    pub tick: u64,
    pub admission: u64,
    pub value: u64,
}

/// Sort events into canonical order: (tick, admission). `value` is not a
/// sort key — two events with the same key but different values are
/// duplicates only if every field matches.
pub fn canonicalize(mut events: Vec<Event>) -> Vec<Event> {
    events.sort_unstable();
    events
}

/// Remove duplicate keys: for equal `(tick, admission)`, keep the first
/// occurrence in canonical order.
pub fn dedupe(events: &[Event]) -> Vec<Event> {
    let mut out: Vec<Event> = Vec::with_capacity(events.len());
    for e in events {
        let key = (e.tick, e.admission);
        if out.last().is_some_and(|p| (p.tick, p.admission) == key) {
            continue;
        }
        out.push(*e);
    }
    out
}

/// Compare a recorded log against the reference. Both must already be
/// canonical. `Mismatch(index)` is the first index where they diverge,
/// including a length difference at the shorter log's end.
pub fn compare(expected: &[Event], actual: &[Event]) -> CompareResult {
    for i in 0..expected.len().min(actual.len()) {
        if expected[i] != actual[i] {
            return CompareResult::Mismatch(i);
        }
    }
    if expected.len() != actual.len() {
        return CompareResult::Mismatch(expected.len().min(actual.len()));
    }
    CompareResult::Match
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareResult {
    Match,
    Mismatch(usize),
}
#[cfg(test)]
mod tests {
    use super::*;

    fn ev(tick: u64, adm: u64, v: u64) -> Event {
        Event { tick, admission: adm, value: v }
    }

    #[test]
    fn canonical_ordering_is_tick_then_admission() {
        let input = vec![ev(5, 0, 1), ev(1, 9, 2), ev(1, 2, 3), ev(5, 0, 4)];
        let out = canonicalize(input);
        assert_eq!(
            out,
            vec![ev(1, 2, 3), ev(1, 9, 2), ev(5, 0, 1), ev(5, 0, 4)]
        );
    }

    #[test]
    fn dedupe_keeps_first_per_key() {
        let events = vec![
            ev(1, 0, 7), ev(1, 0, 8), ev(1, 1, 9), ev(2, 0, 1),
        ];
        let out = dedupe(&events);
        assert_eq!(out, vec![ev(1, 0, 7), ev(1, 1, 9), ev(2, 0, 1)]);
        // Different keys are never deduped even with equal values.
        let events = vec![ev(1, 0, 5), ev(2, 0, 5)];
        assert_eq!(dedupe(&events).len(), 2);
    }

    #[test]
    fn mismatch_reports_first_divergence() {
        let a = vec![ev(1, 0, 1), ev(2, 0, 2), ev(3, 0, 3)];
        let b = vec![ev(1, 0, 1), ev(2, 0, 99), ev(3, 0, 3)];
        assert_eq!(compare(&a, &b), CompareResult::Mismatch(1));
        // Length difference mismatches at the shorter log's end.
        let short = vec![ev(1, 0, 1)];
        assert_eq!(compare(&a, &short), CompareResult::Mismatch(1));
        assert_eq!(compare(&short, &a), CompareResult::Mismatch(1));
    }

    #[test]
    fn empty_logs_match() {
        assert_eq!(compare(&[], &[]), CompareResult::Match);
        assert_eq!(dedupe(&[]), Vec::<Event>::new());
    }
}
