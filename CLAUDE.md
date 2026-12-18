# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

A desktop Pomodoro timer written in Rust (edition 2024), with a GPUI UI (`gpui` 0.3.0) and ambient background sounds played through `rodio` 0.23. It is developed on Linux (Wayland and X11 are both enabled in `gpui_platform`).

## Commands

```sh
cargo run                      # launch the app
cargo check                    # fast compile check
cargo clippy                   # lint; the code is kept free of clippy warnings
cargo test                     # all unit tests
cargo test <substring>         # tests whose path contains the substring, e.g.
cargo test domain::pomodoro::tests::minutes_cannot_be_changed_while_the_timer_runs
```

The tests are unit tests in `#[cfg(test)]` modules inside `src/domain/`. There are no integration tests.

Set `FOCUS_ASSETS=/path/to/assets` to override where assets load from (see below).

## Architecture

`main.rs` starts `tracing_subscriber` and calls `app::run()`. `app.rs` resolves the assets directory, registers it as GPUI's `AssetSource`, creates the `AudioEngine`, and opens one window containing `FocusScreen`.

The modules are organised in layers:

- **`domain/`**: pure logic with no GPUI or audio dependencies.
  - `Timer` is a deadline-based countdown.
  - `Pomodoro` wraps a `Timer` plus `Settings`, and runs the Focus → ShortBreak → … → LongBreak cycle. It counts completed focus sessions and resets the count after a long break.
  - Every time-dependent method takes `now: Instant` instead of reading the clock. This keeps the logic deterministic in tests, so keep it that way.
  - A phase change loads the next timer but does **not** start it.
  - Per-phase minute limits and step sizes live in `Phase::limits()`. `adjust_minutes` is ignored while the timer is running.
- **`services/audio.rs`**: `AudioEngine` owns a dedicated `audio` thread and sends it `AudioCommand`s over an `mpsc` channel.
  - The thread opens the output device once and keeps it alive until it exits. Dropping the rodio `MixerDeviceSink` closes the device.
  - Each `Play` drops the previous `Player` before creating a new one with `Decoder::new_looped`, which loops forever.
  - Mute is `set_volume(0.0)`, so the loop keeps its position.
  - `Drop` for `AudioEngine` sends `Shutdown` and joins the thread.
- **`infrastructure/assets.rs`**: `resolve_assets_dir()` takes the first directory that exists from:
  1. `$FOCUS_ASSETS`;
  2. an `assets/` directory next to the executable;
  3. `assets/` inside the crate, located through `CARGO_MANIFEST_DIR`.

  `Assets` serves files relative to that directory, so UI code refers to icons as `"icons/<name>.svg"`. Sounds are read straight from `<assets>/sounds/` by the audio thread, not through `AssetSource`.
- **`ui/`**:
  - `screens/focus_screen.rs` defines `FocusScreen`. It is the only stateful view (`impl Render`) and owns the `Pomodoro`, the `AudioEngine`, the selected sound and the mute state.
  - **Ticking:** `start()` spawns a GPUI task that loops every `config::TICK_INTERVAL` and calls `on_tick`. The task is stored in `_tick`. Setting `_tick` to `None` cancels the loop, because dropping a GPUI `Task` cancels it.
  - **Components:** everything in `components/` is stateless and follows the same pattern. Each is `#[derive(IntoElement)]` with `impl RenderOnce`, and is configured through builder methods. Click callbacks are accepted as `impl Fn(&ClickEvent, &mut Window, &mut App) + 'static` and stored boxed as `components::ClickHandler`. They are attached with the `with_click` helper. Screens pass `cx.listener(...)` closures into these builders.
  - `theme.rs` holds the colour constants and the per-phase accent colours and labels.

All tunable defaults (session lengths, sessions per cycle, tick interval) are in `config.rs`.

## Library version notes

These APIs differ from what most examples online show:

- **gpui 0.3.0**
  - `cx.open_window(...)` returns a `Task<Result<WindowHandle<_>>>`. It must be awaited (inside `cx.spawn`) or detached. If the task is dropped, the window never opens.
  - Subscriptions such as `cx.on_window_closed` return a `Subscription`, which must be `.detach()`ed to stay registered.
  - The UI sets no font, so it uses `.SystemUIFont`: the native system font on macOS, but "IBM Plex Sans" on Linux. When that is not installed, GPUI logs a "failed to load font" warning and falls back through a built-in list (Helvetica, Segoe UI, Ubuntu, Adwaita Sans, Cantarell, Noto Sans, DejaVu Sans, Arial).
- **Window decorations**: the window requests client-side decorations, so `ui/components/title_bar.rs` draws its own drag area and minimise/close buttons. It renders nothing when the platform provides server-side decorations. The window is `is_resizable: false`, so there is no resize-edge handling.
- **rodio 0.23** (names changed in 0.22): `OutputStream` became `MixerDeviceSink`, opened with `DeviceSinkBuilder::open_default_sink()`. `Sink` became `Player`, created with `Player::connect_new(sink.mixer())`. MP3 decoding is gapless by default.

## Assets

- `assets/icons/`: SVG icons, used by `SoundButton` and `IconButton`.
- `assets/sounds/`: `rain.mp3`, `wind.mp3`, `wave.mp3` and `fire.mp3`. Each is a synthesised, seamless 45-second ambient loop. The filenames are mapped from `domain::sound::Sound` in `services/audio.rs`.
