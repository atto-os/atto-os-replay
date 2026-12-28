# Replay Contract (attos-replay)

## Canonical order

Events are ordered by `(tick, admission)` — the same total order the
kernel uses for dispatch. `value` never participates in ordering; two
events sharing a key are distinguished only by their full contents.

`canonicalize` sorts a log; `dedupe` then keeps the **first** occurrence
of each `(tick, admission)` key and drops later ones. Dedupe assumes a
canonical input.

## Compare

`compare(expected, actual)` returns:

- `Match` — identical lengths and every element equal;
- `Mismatch(i)` — the first index where the logs diverge, including a
  length difference reported at the shorter log's end.

Both logs must be canonical before comparison; the comparison itself is
positional and reports the *first* divergence only, so a replay gate can
quote one index instead of a diff set.

## Empty logs

Two empty logs `Match`. Dedupe of an empty log is empty.

## Conventions

- Deterministic and pure: no clock, no allocation surprises, no floats.
- Model checks are not implementation proofs: this defines the log
  contract, not a full replay driver.