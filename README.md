# Pomodoro

A small desktop Pomodoro timer for Linux, written in Rust with [GPUI](https://crates.io/crates/gpui) and ambient background sounds played through [rodio](https://crates.io/crates/rodio).

## Features

- **Pomodoro cycle**: Focus → short break → Focus → … After 4 focus sessions you get a long break, and then the cycle starts again. When a phase ends, the next one is loaded but waits for you to press **Start**.
- **Session progress**: dots under the timer show how many focus sessions of the current cycle are done.
- **Adjustable lengths**: change each phase's length with the − / + steppers. You can only change them while the timer isn't running.

  | Phase | Default | Range | Step |
  |---|---|---|---|
  | Focus | 25 min | 5–90 min | 5 min |
  | Short break | 5 min | 1–15 min | 1 min |
  | Long break | 15 min | 5–60 min | 5 min |

- **Ambient sounds**: rain, fire, waves or wind, looping seamlessly. Click a sound to play it and click it again to stop. Only one plays at a time, and it stops when the current phase ends.
- **Mute** and **reset** buttons next to Start/Pause.
- **Custom title bar** that you can drag. It's drawn by the app when the desktop asks apps to draw their own (for example GNOME on Wayland).

## Requirements

- **Rust 1.87 or newer** (the crate uses edition 2024, and rodio 0.23 needs 1.87).
- **Linux** with Wayland or X11. Those are the only platforms enabled in `Cargo.toml`.
- **Native libraries** for audio (ALSA), fonts (fontconfig, FreeType), windowing (Wayland, xkbcommon) and GPU rendering (Vulkan). On Debian or Ubuntu this is probably:

  ```sh
  sudo apt install libasound2-dev libfontconfig-dev libfreetype-dev \
                   libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev
  ```

  This list comes from the project's native dependencies, not from a test on a clean machine. If the build fails, the error names the missing library. You also need a working Vulkan driver to run the app.
- **A common sans-serif font.** The UI uses the system font. On Linux, if IBM Plex Sans is not installed, it falls back to one of Ubuntu, Adwaita Sans, Cantarell, Noto Sans or DejaVu Sans, and logs a harmless "failed to load font" warning.

## Running

```sh
cargo run              # debug build
cargo run --release    # optimised build
```

### Where assets are loaded from

Icons and sounds are read from an `assets/` directory at runtime, not built into the binary. The app uses the first of these that exists:

1. the directory in the `FOCUS_ASSETS` environment variable;
2. an `assets/` directory next to the executable;
3. the `assets/` directory in the source tree it was built from.

`cargo run` therefore works without any setup. To run the binary somewhere else, copy `assets/` next to it, or point `FOCUS_ASSETS` at it:

```sh
FOCUS_ASSETS=/path/to/assets ./pomodoro
```

## Development

```sh
cargo check      # fast compile check
cargo clippy     # lint
cargo test       # run the unit tests
cargo test pomodoro::tests::the_last_focus_session   # run tests matching a name
```

The tests cover the timer and the Pomodoro cycle logic in `src/domain/`. That code never reads the clock itself; callers pass the current time in, so the tests can control time exactly.

### Project layout

```
src/
├── app.rs             # starts GPUI, sets up assets and audio, opens the window
├── config.rs          # default lengths, sessions per cycle, tick interval
├── domain/            # timer and Pomodoro cycle logic (no UI or audio)
├── services/audio.rs  # background audio thread playing the looping sounds
├── infrastructure/    # finding and loading the assets directory
└── ui/                # the focus screen, reusable components and theme
assets/
├── icons/             # SVG icons
└── sounds/            # rain, wind, wave, fire: 45-second seamless loops (MP3)
```

To change the defaults (session lengths, sessions per cycle, how often the clock updates), edit `src/config.rs`.
