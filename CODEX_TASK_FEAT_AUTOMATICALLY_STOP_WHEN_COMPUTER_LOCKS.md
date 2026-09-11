Add one focused feature to my existing Work Stopwatch application:
https://github.com/lynyam/stopwatcher

The Tauri 2 + React + TypeScript application already works. Work in the existing repository, preserve its interface, and limit changes to this feature. Target macOS for this iteration.

Objective: automatically stop the stopwatch when the computer locks or enters system sleep, then let me manually resume the same lap.

Expected behavior:

* If the stopwatch is running, screen locking or system sleep triggers the equivalent of the existing Stop button.
* Freeze both total elapsed time and the current lap. Do not create, finalize, or delete any lap.
* Unlocking or waking the computer must never restart the stopwatch automatically.
* Resume continues the same lap, excluding the entire stopped period.
* If the stopwatch is already stopped or idle, the system event changes nothing.
* Consecutive events, such as locking followed by sleep, produce only one effective stop.
* Switching windows, minimizing the application, or merely turning off the display must not trigger this behavior. Detect actual session locking and system sleep.

Acceptance example: I work for 40 minutes, lock the computer for 15 minutes, unlock it, wait another 5 minutes, click Resume, and work for 20 minutes. Total elapsed work time is 60 minutes. The same lap continues, and all 20 minutes of interruption are excluded.

Start by inspecting the relevant files:

* src/domain/stopwatch.ts
* src/App.tsx
* src/storage/stopwatchStore.ts
* src-tauri/src/main.rs
* src-tauri/Cargo.toml
* Existing tests and Tauri configuration.

Required reliability safeguards:

1. Use native macOS system events. Verify the lock detection mechanism separately from sleep detection. Do not substitute window focus or visibility events for these signals.

2. Capture the timestamp immediately when the native event is received. Stop elapsed-time calculations at that timestamp, even if React updates only after the computer wakes.

3. Handle stopping and persistence in the native layer before suspension, without relying solely on an event sent to React. Reuse the existing atomic persistence mechanism and verify the delivery and processing constraints of the macOS notifications you choose.

4. Coordinate manual and automatic actions to prevent concurrent writes and stale state overwrites. In App.tsx, the current handler ignores new actions while locked.current is true: an automatic stop must never be discarded because Start or Lap is being saved. A delayed save must not put the stopwatch back into a running state after the automatic stop.

5. After waking, the interface must reflect the authoritative persisted state. Clean up native subscriptions properly and prevent duplicate registration.

6. Preserve existing saved data and loading compatibility. If persistence fails, surface the failure when the user returns without claiming the state was successfully saved.

Add only a small status message showing the reason and time of the last automatic stop, using the interface’s existing language. No popup. Clear this message on Resume or Reset.

Scope:

The application process must be running, including in the background, to receive system events. Document this limitation. Do not add a system service or automatic startup. Preserve existing recovery behavior after quitting or restarting when no automatic stop was recorded.

Do not add unrelated features: no history, statistics, settings, automatic resume, or unnecessary dependencies. Refactor only as needed to make this feature reliable.

Verification:

Add deterministic tests covering:

* Automatic stopping while running.
* Resuming the same lap.
* Excluding the entire stopped period.
* Repeated system events.
* Events received while already stopped or idle.
* Restoring state after an automatic stop.
* Conflicts with an action whose save is already in progress.

Run the TypeScript and Rust tests, formatting checks, and the Tauri build. Fix any errors introduced by the change.

Provide a short manual test procedure for actual locking and sleeping on my Mac; let me trigger those system actions. Clearly distinguish simulated tests from checks actually performed on macOS.

Implement directly. Do not commit or push anything. Finish with a concise report listing changed files, resulting behavior, test/build results, and remaining limitations.
