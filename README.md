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

State is stored in Tauri's application data directory: on macOS, `~/Library/Application Support/com.workstopwatch.desktop/stopwatch.json`. Each action writes a temporary file, synchronizes it, atomically replaces the saved file, and synchronizes the directory. Manual controls are disabled until saving completes. A native mutex serializes all writes, and revision checks reject stale frontend saves. Native stops are processed even while a manual save is in progress; delayed UI responses cannot overwrite newer state. Persistence errors remain visible in the native snapshot. A failed automatic save keeps the timer frozen in memory and warns that the stop may be lost on quit. Resume or Reset attempts a fresh save. A second launch focuses the existing window to avoid conflicting writes.

The versioned state contains accumulated milliseconds, the running epoch timestamp, the current lap boundary, and laps. React refreshes every 100 ms only while running; refreshes never write to storage. Domain functions accept timestamps for deterministic tests.

Startup loads and validates the saved state before showing controls. Missing or malformed data starts clean; filesystem access errors offer Retry instead of silently overwriting data. When no automatic stop was recorded, a saved running stopwatch still includes time spent closed or powered off (the existing recovery behavior). A stopped stopwatch stays frozen. Stopped periods are excluded from lap durations. OS clock changes are outside this layer's scope; displayed and lap durations are clamped to nonnegative values.

## Manual acceptance

1. Start, record two laps, stop, quit, and reopen: time and laps remain frozen.
2. Resume, quit while running, wait, and reopen: closed time is included.
3. Stop, quit, wait, and reopen: elapsed time stays unchanged.
4. Resume after reopening: accumulated time continues.
5. Reset while stopped: Cancel preserves data; Reset clears time and laps.

No server, accounts, history, synchronization, or additional productivity features are included.

## Automatic stopping on macOS

While the application process is running, including minimized or in the background, a session lock or system sleep stops both total time and the current lap. No lap is added or finalized. Unlock/wake never resumes: click Resume to continue the same lap, excluding the full interruption. The small status message records the reason and local date/time; Resume or Reset clears it. Existing version-1 files remain compatible; the only additional persisted field is optional `lastAutomaticStop`.

The native layer timestamps notification receipt before waiting for the store mutex, freezes the authoritative state, and uses the same synchronized temporary-file/atomic-rename persistence. The UI subscribes to changes and reconciles from native memory every second and on focus, so missed webview messages do not lose the stop. Focus and display visibility never cause a stop. No service or automatic startup is installed: the process must already be running. Quitting/crashing before a failed write is retried can lose the unsaved stop.

### Native delivery and limitations

- **Session lock:** Core Foundation's distributed notification center observes `com.apple.screenIsLocked` and uses `com.apple.screenIsUnlocked` only to refresh the UI. `DeliverImmediately` permits background delivery; callbacks run on the main run loop. This is a real lock notification, separate from window focus, screensaver, and display sleep. The notification name is undocumented by Apple; its observed delivery is described in [Objective-See's notification investigation](https://objective-see.org/blog/blog_0x39.html). Apple documents that [distributed notifications can be delayed or dropped](https://developer.apple.com/documentation/foundation/distributednotificationcenter) and that [observer delivery is on the main thread](<https://developer.apple.com/documentation/corefoundation/cfnotificationcenteraddobserver(_:_:_:_:_:_:)>). Receipt time, not an unavailable OS lock-origin timestamp, is used. This mechanism therefore cannot promise delivery on every macOS version or during a stalled main run loop.
- **System sleep:** `IORegisterForSystemPower` receives `kIOMessageSystemWillSleep`. The callback finishes the native save attempt before `IOAllowPowerChange`. `kIOMessageCanSystemSleep` is acknowledged without stopping (the proposed sleep can be cancelled); display sleep is not observed. `kIOMessageSystemHasPoweredOn` only refreshes state. [Apple QA1340](https://developer.apple.com/library/archive/qa/qa1340/_index.html) and the local IOKit SDK headers describe the acknowledgement and 30-second timeout. Storage that hangs beyond this deadline, forced termination, and power loss cannot be guaranteed safe.
- Manual save/read commands run on blocking workers, leaving the main run loop available to receive notifications. Native observers register once at application setup and are removed at process exit, including the IOKit run-loop source, notifier, connection, and notification port. No dependency or Tauri permission was added.

### Manual Mac checks (user-triggered, not automated)

Run the built desktop app, not the browser-only Vite page. Keep the process open throughout each test.

1. **Lock separately:** Start, optionally record a lap, work for about 40 seconds, then press Control–Command–Q. Leave it locked for 15 seconds, unlock, and wait another 5 seconds. It should show Stopped, a computer-lock timestamp, and about 40 seconds of work. Resume, work another 20 seconds, then Stop: about 60 seconds total; recording the next lap must include only work since the previous lap boundary. (Use minutes for the original 40/15/5/20 acceptance example.)
2. **Sleep separately:** Resume, wait several seconds, choose Apple menu → Sleep without first locking. Wake the Mac. Check the sleep reason/time, frozen elapsed time, unchanged laps, and no automatic restart. Repeat while minimized.
3. **Repeated/no-op events:** Lock then let the Mac sleep. The first effective stop's timestamp/reason must remain. Repeat locking/sleeping while already stopped and while idle; time and laps must not change.
4. **Negative checks:** While running, switch windows and minimize/restore. It must continue. Test display-only sleep only with system sleep prevented and the screen configured not to lock; if the display-off action also locks the session, a stop is expected.
5. **Recovery:** After a successful automatic stop, quit and reopen: the same frozen state and status message must return. Resume clears the message and continues the same lap; Reset clears it and all time/laps. Quit while running without a prior automatic stop and reopen to confirm the original closed-time recovery remains.
6. **Action overlap:** Click Start or Lap immediately before locking/sleeping, repeat several times, and check that no delayed save restarts the timer. Deterministic tests exercise the in-progress-write case independently of manual timing.

Automated tests simulate timestamps, save conflicts/failures, and frontend event delivery. They do not lock or sleep the Mac and do not prove actual OS notification delivery. Those two hardware/session checks remain manual.
