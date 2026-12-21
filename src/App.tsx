import { useEffect, useRef, useState } from "react";
import {
  elapsed,
  transition,
  type Action,
  type StopwatchState,
} from "./domain/stopwatch";
import {
  loadState,
  saveState,
  watchState,
  type Snapshot,
} from "./storage/stopwatchStore";
import { StopwatchDisplay } from "./components/StopwatchDisplay";
import { StopwatchControls } from "./components/StopwatchControls";
import { LapList } from "./components/LapList";
export default function App() {
  const [state, setState] = useState<StopwatchState | null>(null);
  const [now, setNow] = useState(Date.now);
  const [busy, setBusy] = useState(false);
  const locked = useRef(false);
  const revision = useRef(-1);
  const [error, setError] = useState("");
  const [confirm, setConfirm] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);
  function accept(snapshot: Snapshot) {
    if (snapshot.revision < revision.current) return;
    // Do not let an old poll erase an optimistic action while its save is pending.
    if (locked.current && snapshot.revision === revision.current) return;
    revision.current = snapshot.revision;
    setState(snapshot.state);
    setError(snapshot.persistenceError ?? "");
    setNow(Date.now());
  }
  async function load() {
    try {
      accept(await loadState());
    } catch {
      setError("Could not read saved stopwatch. Please retry.");
    }
  }
  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    const refresh = async () => {
      try {
        const snapshot = await loadState();
        if (!disposed) accept(snapshot);
      } catch {
        if (!disposed)
          setError("Could not read saved stopwatch. Please retry.");
      }
    };
    void watchState((snapshot) => {
      if (!disposed) accept(snapshot);
    })
      .then((stop) => {
        if (disposed) stop();
        else unlisten = stop;
      })
      .catch(() => {
        /* Periodic authoritative reads also cover missed events. */
      });
    void refresh();
    // This is read-only reconciliation, never a lock/focus/visibility detector.
    const poll = window.setInterval(() => void refresh(), 1000);
    window.addEventListener("focus", refresh);
    return () => {
      disposed = true;
      unlisten?.();
      window.clearInterval(poll);
      window.removeEventListener("focus", refresh);
    };
  }, []);
  useEffect(() => {
    if (state?.status !== "running") return;
    const timer = window.setInterval(() => setNow(Date.now()), 100);
    return () => window.clearInterval(timer);
  }, [state?.status]);
  useEffect(() => {
    if (confirm) dialog.current?.showModal();
    else dialog.current?.close();
  }, [confirm]);
  async function act(action: Action, confirmed = false) {
    if (!state || locked.current) return;
    if (
      action === "reset" &&
      !confirmed &&
      (state.accumulatedMs > 0 || state.laps.length)
    ) {
      setConfirm(true);
      return;
    }
    setConfirm(false);
    const timestamp = Date.now();
    const next = transition(state, action, timestamp);
    if (next === state) return;
    locked.current = true;
    setBusy(true);
    setError("");
    setState(next);
    setNow(timestamp);
    try {
      accept(await saveState(next, revision.current));
    } catch {
      // A native stop may have happened while IPC failed. Never restore this closure's state.
      locked.current = false;
      await load();
      setError(
        "Could not save this action. Reloaded the native state where available. Please retry.",
      );
    } finally {
      locked.current = false;
      setBusy(false);
    }
  }
  return (
    <main>
      <h1>Work Stopwatch</h1>
      {state ? (
        <>
          <p className="status" role="status">
            {
              { idle: "Ready", running: "Running", stopped: "Stopped" }[
                state.status
              ]
            }
          </p>
          {state.lastAutomaticStop && (
            <p className="status">
              Automatically stopped:{" "}
              {state.lastAutomaticStop.reason === "lock"
                ? "computer locked"
                : "system sleep"}{" "}
              at {new Date(state.lastAutomaticStop.atEpochMs).toLocaleString()}.
            </p>
          )}
          <StopwatchDisplay milliseconds={elapsed(state, now)} />
          <StopwatchControls
            status={state.status}
            busy={busy}
            act={(a) => void act(a)}
          />
          <LapList laps={state.laps} />
        </>
      ) : (
        <p role="status">
          {error ? "Saved state unavailable" : "Loading stopwatch…"}
        </p>
      )}
      {error && (
        <p className="error" role="alert">
          {error} <button onClick={() => void load()}>Retry</button>
        </p>
      )}
      <dialog ref={dialog} onCancel={() => setConfirm(false)}>
        <h2>Reset stopwatch?</h2>
        <p>The current time and all laps will be deleted.</p>
        <div className="dialog-actions">
          <button autoFocus onClick={() => setConfirm(false)}>
            Cancel
          </button>
          <button className="stop" onClick={() => void act("reset", true)}>
            Reset
          </button>
        </div>
      </dialog>
    </main>
  );
}
