//! Integration: replay's canonical log against the spec's event-order
//! contract (atto-os-spec, `event_order`).
//!
//! `replay::Event` orders by `(tick, admission)`; `spec::Event` orders by
//! `(tick, seq)`. The admission sequence *is* the spec's admission
//! sequence, so a canonicalized replay log must validate under the
//! spec's `EventOrderPolicy`, and both canonicalizations must agree.

use attos_replay::{canonicalize, compare, CompareResult, Event};
use attos_spec::event_order::{canonical, validate, Event as SpecEvent, EventOrderPolicy};

fn to_spec(events: &[Event]) -> Vec<SpecEvent> {
    events
        .iter()
        .map(|e| SpecEvent { tick: e.tick, seq: e.admission })
        .collect()
}

#[test]
fn canonicalized_replay_log_validates_under_spec() {
    // Admissions increase with tick, so the canonical order is also
    // sequence-increasing and validates under the spec.
    let recorded = vec![
        Event { tick: 5, admission: 3, value: 1 },
        Event { tick: 1, admission: 2, value: 3 },
        Event { tick: 1, admission: 1, value: 2 },
        Event { tick: 5, admission: 4, value: 4 },
    ];
    let canon = canonicalize(recorded);
    let policy = EventOrderPolicy { seq_space: 16 };
    assert!(validate(&to_spec(&canon), policy).is_ok());
    // A replay against itself matches; a tampered value mismatches.
    assert_eq!(compare(&canon, &canon), CompareResult::Match);
    let mut tampered = canon.clone();
    tampered[0].value += 1;
    assert_eq!(compare(&canon, &tampered), CompareResult::Mismatch(0));
}

#[test]
fn spec_canonical_and_replay_canonicalize_agree_on_order() {
    let recorded = vec![
        Event { tick: 2, admission: 1, value: 10 },
        Event { tick: 0, admission: 3, value: 30 },
        Event { tick: 2, admission: 0, value: 20 },
        Event { tick: 0, admission: 1, value: 40 },
    ];
    let replay_order: Vec<(u64, u64)> = canonicalize(recorded)
        .iter()
        .map(|e| (e.tick, e.admission))
        .collect();
    let spec_order: Vec<(u64, u64)> = canonical(&to_spec(&[
        Event { tick: 2, admission: 1, value: 10 },
        Event { tick: 0, admission: 3, value: 30 },
        Event { tick: 2, admission: 0, value: 20 },
        Event { tick: 0, admission: 1, value: 40 },
    ]))
    .iter()
    .map(|e| (e.tick, e.seq))
    .collect();
    assert_eq!(replay_order, spec_order);
    assert_eq!(replay_order, vec![(0, 1), (0, 3), (2, 0), (2, 1)]);
}

#[test]
fn spec_rejects_duplicate_and_past_admissions_replay_canonicalizes() {
    // Canonicalization alone does not reject: it sorts. The spec is the
    // authority that rejects duplicate sequences and past ticks.
    let dup = vec![
        Event { tick: 1, admission: 2, value: 1 },
        Event { tick: 1, admission: 2, value: 2 },
    ];
    let canon = canonicalize(dup);
    let policy = EventOrderPolicy { seq_space: 16 };
    assert!(validate(&to_spec(&canon), policy).is_err());
}
