---
id: "0050"
title: "silkscreen 0.7.0: the new editor API"
priority: medium
created: 2026-12-16
epic: none
depends: ["0049", "silkscreen 0053"]
---

## Summary

Move the four plugins to silkscreen 0.7.0's editor API (silkscreen's
ADR 0001), following the upgrade notes in its changelog.

## Acceptance criteria

- [ ] Each plugin's `UI` uses the `PluginUi` builder and an
      `EditorSetup`; the `editor` functions and `VERSION` constants are
      gone.
- [ ] Charm's engine implements `snapshot` in place of `frame`.
- [ ] For each plugin, a session and a user preset saved by its current
      release load unchanged.
- [ ] Tests pass and no snapshot changes; each bundle passes
      `cargo silkscreen bundle --validate`.

## Notes

Do one plugin first, then the other three in one go: their `lib.rs` files
have the same shape. Parameter ids must not change.
