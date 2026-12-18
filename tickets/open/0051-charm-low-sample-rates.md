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

- [ ] Find the lowest sample rate at which each assertion holds, and
      record it here.
- [ ] Below that rate the engine does not panic. Choose one and say why:
      the voices' floor is raised to clear the lag, so the effect still
      runs with a longer shortest delay; or the engine passes audio
      through dry.
- [ ] At 44.1 kHz and above, output is unchanged: the bit-exact tests
      pass as they are.
- [ ] A test builds and runs the engine at 1234.5677 Hz and at the rate
      found above.
- [ ] `cargo silkscreen bundle charm-clap --vst3 --validate` passes.

## Notes

Nothing here may allocate or lock: the choice is made when the engine is
built for a rate, not while it runs. Charm is shelved (ADR 0002), so this
matters only if it is released, or to anyone who builds it.
