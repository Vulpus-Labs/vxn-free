---
id: "0051"
title: "Charm: don't panic at low sample rates"
priority: medium
created: 2026-12-18
epic: none
depends: []
---

## Summary

Charm's engine asserts, when it is built for a sample rate, that the
voices' shortest delay (`FLOOR`, 0.0075 s) is longer in samples than the
analysis's lag plus one tick. At a low enough rate it is not, and the
assertion panics inside the host. Steinberg's VST3 validator activates
plugins at 1234.5677 Hz, where `FLOOR` is 9 samples, so Charm fails one
of its 42 tests:

    the voices' floor (0.0075 s) is inside the analysis's lag and a tick

The assertion is in `crates/charm/src/engine.rs`, with a second beside it
(the side-buffer's lag must fit its delay line) that may fail in the same
way. The failure is the same on silkscreen 0.6.1 and 0.7.0; it was found
while bundling for ticket 0050, whose last criterion waits on this.

## Acceptance criteria

- [x] Find the lowest sample rate at which each assertion holds, and
      record it here.
- [x] Below that rate the engine does not panic. Choose one and say why:
      the voices' floor is raised to clear the lag, so the effect still
      runs with a longer shortest delay; or the engine passes audio
      through dry.
- [x] At 44.1 kHz and above, output is unchanged: the bit-exact tests
      pass as they are.
- [x] A test builds and runs the engine at 1234.5677 Hz and at the rate
      found above.
- [x] `cargo silkscreen bundle charm-clap --vst3 --validate` passes.

## Notes

Nothing here may allocate or lock: the choice is made when the engine is
built for a rate, not while it runs. Charm is shelved (ADR 0002), so this
matters only if it is released, or to anyone who builds it.

## Close-out (2026-12-18)

Measured by sweeping the sample rate (in 0.25 Hz steps, with the same
arithmetic as the assertions: the analysis's lag is `floor(0.003 r) + 32`,
the tick is 32, and `FLOOR` is `floor(0.0075 r)` samples):

- The floor assertion (`FLOOR` longer than lag + tick + 1 samples) holds
  from 14 799.75 Hz up (last failure at 14 799.75 Hz; it is not a rule of
  thumb: the floor grows 0.0045 samples per Hz against 66 samples of lag
  and tick, so it holds at every rate above). At 1234.5677 Hz the floor is
  9 samples against 68. At 44.1 kHz it is 330 against 199.
- The side-buffer assertion (lag fits its delay line) holds from 16.5 Hz
  up; it was never the one the validator hit.

Chosen: the engine passes audio through dry below `MIN_RATE` = 14 800 Hz
(`engine::MIN_RATE`). The choice is made in `CharmEngine::new`; `process`
returns at once when it is set, so nothing allocates or locks, and the
latency stays 0, which is what the plugin reports. Reasons: raising the
floor would need about 66 samples of lag and tick to fit inside it, so at
1234.5677 Hz a floor of over 55 ms, and at 16 Hz absurdly more, where the
engine's other parts (the 2.5 kHz crossover above Nyquist, 1 ms envelopes
under a sample) are meaningless anyway; it would also change `FLOOR`, which
the flock, the display and the delay lines' lengths all take as a constant.
Nothing below 14.8 kHz is a rate a host runs a drum bus or a mix at; the
validator's odd rate and its failure are the only reason to care. A rate
that is not a number, zero or negative also gives a dry engine, built as for
`MIN_RATE` so no part of it sees the absurd rate.

At and above `MIN_RATE` nothing changed: the path through `new` and
`process` is the same code, and the existing tests, including the
bit-exact ones and the snapshots, pass unmodified.

New tests, in `crates/charm/tests/low_rates.rs`: both assertions' arithmetic
holds at every rate from `MIN_RATE` to 400 kHz (and the floor one fails
just below it); the engine builds and processes, in mono and stereo, at
several block sizes, with finite output at 1234.5677 Hz, just below, at and
just above `MIN_RATE`, and at 0, 1, 16, 100, 8000 and 11 025 Hz, NaN and a
negative rate; below `MIN_RATE` the output equals the input exactly.

`cargo silkscreen bundle charm-clap --vst3 --validate`: 47 tests passed, 0
failed.
