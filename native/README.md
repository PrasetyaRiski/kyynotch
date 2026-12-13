# Kyynotch Native (experimental)

Native Rust rewrite of Kyynotch. The goal is the same feature set with a
much smaller footprint than the Electron build:

| Metric | Electron 1.1.0 | Native M0 |
|---|---|---|
| RSS (idle) | ~700 MB across processes | **~82 MB** |
| PSS (idle) | ~320 MB | **~36 MB** |
| Idle CPU | ~3% of one core | **0.00%** |
| Processes | 6 (main, GPU, renderer, utility, zygotes) | 1 |

Measured on Fedora 44 / XWayland / 2x DPI, collapsed notch, no music playing.

## Status

M0 scaffold is complete:

- Transparent, borderless, always-on-top window pinned to the top edge
- Collapsed pill: clock, Indonesian date, battery
- Hover/click to expand, focus-loss/Escape to collapse
- Expanded shell: header, 8 tabs, native-painted cards
- Repaint scheduler: once per minute when collapsed, once per second when
  expanded, so idle CPU stays at zero

Feature modules (system stats, MPRIS/SMTC media, lyrics, weather, AI, shelf,
notes, pomodoro) land in the following milestones.

## Build and run

```bash
cd native
cargo build --release
./target/release/kyynotch-native
```

Environment flags:

- `KYYNOTCH_WAYLAND=1` — use the native Wayland backend. By default the app
  forces X11/XWayland because winit cannot set always-on-top on Wayland.
- `KYYNOTCH_START_EXPANDED=1` — start with the expanded panel (useful for
  screenshots and layout work).

## Layout

```
src/main.rs      window setup and event loop
src/app.rs       state machine, layout, painters, repaint policy
src/theme.rs     theme palettes (apple, true-black, nord, dracula)
```

## Notes

- Linux defaults to X11 for always-on-top and top-edge positioning.
- The UI is painted directly with egui; emoji will be replaced by a bundled
  icon font in M1 so icons render consistently on both platforms.
- The Electron implementation remains available at tag `v1.1.0`.
