# Command line and builds

[简体中文](development.md) · [English home](README.en.md) · [User guide](guide.en.md)

## Command line

These examples assume you installed LumaDesk in `~/Applications`. If you installed it in the system Applications folder, use `/Applications/LumaDesk.app/Contents/MacOS/lumadesk` instead. Select a display by its numeric ID, UUID, or `main`. IDs can change after reconnection. Run `list` again before making a change.

```sh
bin="$HOME/Applications/LumaDesk.app/Contents/MacOS/lumadesk"
"$bin" list
"$bin" list --json
"$bin" get main
"$bin" modes main
"$bin" profiles main
"$bin" --help
```

Quit any running instance before launching the app from Terminal. Use `"$bin" --menu` to open the menu bar panel, `"$bin" --arrange` to open the layout editor, `"$bin" --settings` to open Settings, or `"$bin" --sleep-timer` to open the sleep timer page. Opening this page does not create a timer. Append `--awake` to request that displays stay awake.

Starting with v0.7.0, the CLI reads the app’s [interface language](guide.en.md#interface-language). The **Language / 语言** menu in Settings offers **Follow System** (`system`, the default), **简体中文** (`zh-Hans`), and **English** (`en`). Changes apply to the next command.

To override the language for a single command or preview, prefix it with `LUMADESK_LANGUAGE=en` or `LUMADESK_LANGUAGE=zh-Hans`. Your saved preference and normal app launches are unaffected.

```sh
LUMADESK_LANGUAGE=en "$bin" --help
LUMADESK_LANGUAGE=zh-Hans "$bin" --help
LUMADESK_LANGUAGE=en "$bin" --settings --preview /tmp/ld-settings-en.png
LUMADESK_LANGUAGE=zh-Hans "$bin" --settings --preview /tmp/ld-settings-zh.png
LUMADESK_LANGUAGE=en "$bin" --sleep-timer --preview /tmp/ld-sleep-en.png
```

| Command after `"$bin"` | Effect |
| --- | --- |
| `set ID brightness 50` | Set hardware brightness to 50% on a supported display. |
| `mode ID MODE` | Try a mode in an interactive terminal. Press Return within 15 seconds to keep it. |
| `set ID input VALUE --confirm` | Switch video input. Check the [DDC/CI notes](ddc.en.md) first. You may need the monitor’s physical buttons to switch back. |
| `edid ID FILE` | Export EDID to a new file. Existing files are left untouched. |

Replace `ID`, `MODE`, `VALUE`, and `FILE` with the display identifier, mode number, input code, and output path as appropriate. The GUI and CLI run in separate processes. Avoid sending DDC requests from both at the same time.

## Build and verify

Use a native arm64 terminal on an Apple silicon Mac, Rust 1.71 or newer, and Xcode Command Line Tools with the macOS 15.2 SDK or newer. Cargo uses the versions pinned in `Cargo.lock`. The packaging script uses Swift to draw the icon. Running the packaged app requires no extra runtime.

Run the following commands from the repository root. For a local package only, run the final command.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --locked -- --include-ignored
./scripts/package.sh
```

The tests included by `--include-ignored` require a logged-in graphical session. They enumerate real displays, read brightness and ColorSync data, and stage and cancel changes to display roles, output, layout, and mirroring. They leave the live display configuration unchanged. Some tests return early if the required displays are absent.

Cargo writes build files to `target/Build.noindex/`. The packaging script produces three files or bundles.

| Output | Use |
| --- | --- |
| `dist/Build.noindex/LumaDesk.app` | Local app bundle |
| `dist/LumaDesk-macOS-arm64.zip` | Installable archive |
| `dist/SHA256SUMS.txt` | SHA-256 checksum for the archive |

The build directories use the `.noindex` suffix to reduce duplicate Spotlight results. Extract the ZIP into `~/Applications/` to install it for your account.

The app is signed ad hoc and has not been notarized by Apple. The script verifies the signature in a temporary directory and repeats the check after extracting the ZIP. Cloud storage providers may add FinderInfo metadata to app bundles in synced folders.

## Interface tests

Run `node scripts/layout-test.cjs` to check edge snapping and pointer paths between displays. The interface tests use Node.js 20 or newer, Playwright, and an installed copy of Google Chrome. Once `require('playwright')` works, run `node scripts/ui-test.cjs` and `node scripts/menu-test.cjs`. The menu tests check language switching, accessibility labels, and layouts in light and dark mode. The browser tests use simulated displays in an isolated environment.

Use `"$bin" --preview /tmp/ld-panel.png` to render the main window into a new file without changing settings. Insert `--arrange` before `--preview` to render the layout editor. Use `"$bin" --menu --preview /tmp/ld-menu.png` for the menu alone. The preview reads connected display data, uses a sample background, and shows a separate process’s default keep-awake setting.

The commands at the top of `scripts/menu-smoke.m` exercise the status bar button, native popover sizing, and navigation to settings. They use AppKit and WebKit with simulated displays.

The sleep timer tests use an isolated preferences domain and a simulated clock, then check delivery on the main run loop. The test executable does not link the system sleep function. To check the menu bar, main window, 30-second warning, cancellation, and daily skip button, build `scripts/menu-smoke.m` as described in its header and run it with `--timer-test`. This test counts sleep requests without sending them to macOS.

```sh
mkdir -p target/Build.noindex
xcrun clang -fobjc-arc -fblocks -Wall -Werror -mmacosx-version-min=14.0 scripts/test-sleep.m \
  native/sleep_timer.m -framework Foundation -o target/Build.noindex/test-sleep
target/Build.noindex/test-sleep
```

## Implementation

- `native/sleep_timer.m` manages local schedules, wake events, and clock changes. At the deadline, `src/sleep.rs` calls [IOPMSleepSystem](https://developer.apple.com/documentation/iokit/1557121-iopmsleepsystem) to request sleep for the whole Mac. Previews never start the scheduler.
- Rust in `src/` handles device matching, DDC/CI, display configuration, color calculations, ICC profiles, mode trials and restoration, local storage, and the CLI.
- Objective-C in `native/` connects AppKit, the menu bar, global shortcuts, the system picker, and virtual displays. WebKit renders the interface from `ui/`. The executable embeds the assets and runs without a local HTTP server.
- Virtual displays draw on [Chromium’s macOS implementation](https://chromium.googlesource.com/chromium/src/+/HEAD/ui/display/mac/test/virtual_display_util_mac.mm). Picture in Picture uses [Apple ScreenCaptureKit](https://developer.apple.com/documentation/screencapturekit/capturing-screen-content-in-macos).
