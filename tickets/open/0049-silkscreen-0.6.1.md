---
id: "0049"
title: "silkscreen 0.6.1, and shared CLAP test set-up"
priority: medium
created: 2026-12-16
epic: none
depends: ["silkscreen 0045"]
---

## Summary

The four plugins are on silkscreen 0.3.1. Move to 0.6.1, and replace the
test set-up and small bindings each plugin carries with silkscreen's.

## Acceptance criteria

- [ ] Every silkscreen crate at v0.6.1, with clack at the rev that tag
      pins and `rust-toolchain.toml` equal to silkscreen's.
- [ ] The four `*-clap/tests/common/mod.rs` are gone, in favour of
      `silkscreen_clap::test_host`.
- [ ] Glow-Up's `choice` and Wesley's `solo_button` use the pick binding.
- [ ] Charm's and Glow-Up's displays use the telemetry change tracker.
- [ ] Tests pass. Any snapshot that changes is explained in the close-out.

## Notes

From 0.3.1 to 0.6.0, silkscreen's changelog lists two kinds of break: new
variants in `EngineEvent` and `UiRequest`, and a new public field on
`PageGroup`. Charm's engine frame is unaffected until 0.7.0.
