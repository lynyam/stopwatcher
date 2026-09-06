# Work Stopwatch

A minimal desktop stopwatch built with Tauri 2, React, TypeScript, and Vite. Start, stop, resume, record laps, and confirm a reset. Durations use `HH:MM:SS`; hours do not wrap at 24. All controls support keyboard navigation.

## Development

Install Node.js (22.12+ or 24+), Rust, and the native Tauri prerequisites. On macOS, install Xcode Command Line Tools (`xcode-select --install`).

```sh
npm ci
npm run tauri dev
```

`npm run dev` starts only the frontend; persistence requires the Tauri desktop shell.

## Verify and build

```sh
npm test
npm run format:check
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build
```

The macOS bundle is `src-tauri/target/release/bundle/macos/Work Stopwatch.app`; the executable is `src-tauri/target/release/work-stopwatch`. This local build is not Apple-notarized.

## Persistence and recovery

State is stored in Tauri's application data directory: on macOS, `~/Library/Application Support/com.workstopwatch.desktop/stopwatch.json`. Each action writes a temporary file, synchronizes it, atomically replaces the saved file, and synchronizes the directory. Controls are disabled until saving completes; errors are shown and the prior UI state restored. A second launch focuses the existing window to avoid conflicting writes.

The versioned state contains accumulated milliseconds, the running epoch timestamp, the current lap boundary, and laps. React refreshes every 100 ms only while running; refreshes never write to storage. Domain functions accept timestamps for deterministic tests.

Startup loads and validates the saved state before showing controls. Missing or malformed data starts clean; filesystem access errors offer Retry instead of silently overwriting data. A running stopwatch includes time spent closed, asleep, locked, or powered off. A stopped stopwatch stays frozen. Stopped periods are excluded from lap durations. OS clock changes are outside this layer's scope; displayed and lap durations are clamped to nonnegative values.

## Manual acceptance

1. Start, record two laps, stop, quit, and reopen: time and laps remain frozen.
2. Resume, quit while running, wait, and reopen: closed time is included.
3. Stop, quit, wait, and reopen: elapsed time stays unchanged.
4. Resume after reopening: accumulated time continues.
5. Reset while stopped: Cancel preserves data; Reset clears time and laps.

No server, accounts, history, synchronization, or additional productivity features are included.
