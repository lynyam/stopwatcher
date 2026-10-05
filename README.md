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

The macOS bundle is `src-tauri/target/release/bundle/macos/Work Stopwatch.app`; the executable is `src-tauri/target/release/work-stopwatch`. This local build is ad-hoc code signed (required by Service Management), but not Apple-notarized.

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

The native layer timestamps notification receipt before waiting for the store mutex, freezes the authoritative state, and uses the same synchronized temporary-file/atomic-rename persistence. The UI subscribes to changes and reconciles from native memory every second and on focus, so missed webview messages do not lose the stop. Focus and display visibility never cause a stop. Automatic stopping requires a running process; the installed app registers for user-login launch as described below. Quitting/crashing before a failed write is retried can lose the unsaved stop.

### Native delivery and limitations

- **Session lock:** Core Foundation's distributed notification center observes `com.apple.screenIsLocked` and uses `com.apple.screenIsUnlocked` to refresh the UI and present the main window. `DeliverImmediately` permits background delivery; callbacks run on the main run loop. This is a real lock notification, separate from window focus, screensaver, and display sleep. The notification name is undocumented by Apple; its observed delivery is described in [Objective-See's notification investigation](https://objective-see.org/blog/blog_0x39.html). Apple documents that [distributed notifications can be delayed or dropped](https://developer.apple.com/documentation/foundation/distributednotificationcenter) and that [observer delivery is on the main thread](<https://developer.apple.com/documentation/corefoundation/cfnotificationcenteraddobserver(_:_:_:_:_:_:)>). Receipt time, not an unavailable OS lock-origin timestamp, is used. This mechanism therefore cannot promise delivery on every macOS version or during a stalled main run loop.
- **System sleep:** `IORegisterForSystemPower` receives `kIOMessageSystemWillSleep`. The callback finishes the native save attempt before `IOAllowPowerChange`. `kIOMessageCanSystemSleep` is acknowledged without stopping (the proposed sleep can be cancelled); display sleep is not observed. `kIOMessageSystemHasPoweredOn` refreshes state and presents the main window if the session is unlocked. [Apple QA1340](https://developer.apple.com/library/archive/qa/qa1340/_index.html) and the local IOKit SDK headers describe the acknowledgement and 30-second timeout. Storage that hangs beyond this deadline, forced termination, and power loss cannot be guaranteed safe.
- Manual save/read commands run on blocking workers, leaving the main run loop available to receive notifications. Native observers register once at application setup and are removed at process exit, including the IOKit run-loop source, notifier, connection, and notification port. Foreground handling reuses these same subscriptions and their cleanup. Login registration uses the Objective-C bindings already present transitively in Tauri; no frontend permission is added.

### Manual Mac checks (user-triggered, not automated)

Run the built desktop app, not the browser-only Vite page. Keep the process open throughout each test.

1. **Lock separately:** Start, optionally record a lap, work for about 40 seconds, then press Control–Command–Q. Leave it locked for 15 seconds, unlock, and wait another 5 seconds. It should show Stopped, a computer-lock timestamp, and about 40 seconds of work. Resume, work another 20 seconds, then Stop: about 60 seconds total; recording the next lap must include only work since the previous lap boundary. (Use minutes for the original 40/15/5/20 acceptance example.)
2. **Sleep separately:** Resume, wait several seconds, choose Apple menu → Sleep without first locking. Wake the Mac. Check the sleep reason/time, frozen elapsed time, unchanged laps, and no automatic restart. Repeat while minimized.
3. **Repeated/no-op events:** Lock then let the Mac sleep. The first effective stop's timestamp/reason must remain. Repeat locking/sleeping while already stopped and while idle; time and laps must not change.
4. **Negative checks:** While running, switch windows and minimize/restore. It must continue. Test display-only sleep only with system sleep prevented and the screen configured not to lock; if the display-off action also locks the session, a stop is expected.
5. **Recovery:** After a successful automatic stop, quit and reopen: the same frozen state and status message must return. Resume clears the message and continues the same lap; Reset clears it and all time/laps. Quit while running without a prior automatic stop and reopen to confirm the original closed-time recovery remains.
6. **Action overlap:** Click Start or Lap immediately before locking/sleeping, repeat several times, and check that no delayed save restarts the timer. Deterministic tests exercise the in-progress-write case independently of manual timing.

Automated tests simulate timestamps, save conflicts/failures, and frontend event delivery. They do not lock or sleep the Mac and do not prove actual OS notification delivery. Those two hardware/session checks remain manual.

## Return to computer and login launch

Wake or unlock restores the main window if minimized, shows the application, and focuses the window in idle, running, manually stopped, and automatically stopped states. It never sets an always-on-top window level. Switching to another app afterward works normally. A shared pending-return flag is armed on lock/sleep and consumed on presentation, so overlapping wake/unlock notifications (including unlock before a delayed wake) present once. Wake while locked stays pending until unlock; unlocking without sleep works too. The foreground helper never accesses stopwatch state. Existing automatic stops, persistence, laps, and restart recovery are unchanged.

At startup and wake, `CGSessionCopyCurrentDictionary` checks `CGSSessionScreenIsLocked` alongside observed lock state. That dictionary key is undocumented, like the existing lock notifications; real session delivery still needs manual verification. No extra notification subscription or timer is added. A null session defers presentation until unlock.

On **macOS 13 or later**, release builds use Apple's supported [`SMAppService.mainApp`](https://developer.apple.com/documentation/servicemanagement/smappservice/mainapp) and [registration API](<https://developer.apple.com/documentation/servicemanagement/smappservice/register()>) to launch at user login, including after reboot or shutdown/power-on. Older macOS versions retain manual launch. The normal launch path presents the window, including login launches; the existing single-instance plugin restores/focuses the first instance on duplicate launch.

### Install and enable

1. Build, quit any running copy, and copy `src-tauri/target/release/bundle/macos/Work Stopwatch.app` to `/Applications/Work Stopwatch.app` (or `~/Applications/Work Stopwatch.app`). Open that installed copy once.
2. Registration checks the canonical main bundle and executable paths. Debug builds, standalone binaries, build output, temporary paths, mounted installers, and symlinks to those locations never register.
3. Check **System Settings → General → Login Items & Extensions → Open at Login** and approve/enable Work Stopwatch if macOS requests approval. Local builds are ad-hoc signed; registration failures are logged as `Login launch: ...` on stderr and do not block the stopwatch.
4. Disabling or removing the login item is respected. The app records successful registration (or an existing enabled/approval-required service) in its own user defaults, separate from stopwatch data. Subsequent launches do not reregister a removed item or override approval status. To re-enable later, use macOS Login Items settings; removing stopwatch data does not reset this preference.

### Manual return/login verification (user-triggered)

These checks are not performed by automated tests. Let the user initiate every lock, sleep, restart, and shutdown.

1. **Unlock alone:** With the app behind another app, lock using Control–Command–Q and unlock without sleeping. The stopwatch should focus once. Switch away again and confirm it does not reclaim focus.
2. **Wake and minimize:** Minimize the app, then sleep and wake. If still locked, wait before unlocking; the window should restore and focus after unlock, once. Also test sleep/wake without locking if the Mac's settings permit it.
3. **All stopwatch states:** Repeat lock/unlock and minimized sleep/wake while idle, running with laps, manually stopped, and already automatically stopped. Running should retain the existing automatic-stop behavior. Idle/stopped states must remain unchanged; no action should add a lap or resume. Wait after returning to confirm stopped time stays frozen until Resume.
4. **Overlapping events:** Lock, sleep, wake, and unlock promptly. Switch to another app immediately after presentation; a trailing wake/unlock event must not steal focus again. Repeat with a long delay before unlock.
5. **Login:** Install/open once and confirm the login item. Save a stopped stopwatch with laps, quit, and restart with macOS's “Reopen windows when logging back in” unchecked. Log in: exactly one window/process should launch and focus, retaining stopped time/laps. Repeat after complete shutdown and power-on. Separately confirm the documented running-state restart recovery still includes closed time when no automatic stop was saved.
6. **Opt-out and duplicate launch:** Disable/remove the item in macOS settings, manually launch/quit the app twice, then reboot: it must stay disabled. Re-enable in settings for normal use. Opening the installed app twice must only restore/focus its existing window.

Automated coverage includes return-event coalescing and installed-path eligibility, plus the existing stopwatch/store/UI regression tests. Building or running unit tests does not register a login item, exercise OS session delivery, or verify login approval.
