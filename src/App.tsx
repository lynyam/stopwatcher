import { useEffect, useRef, useState } from "react";
import {
  elapsed,
  transition,
  type Action,
  type StopwatchState,
} from "./domain/stopwatch";
import { loadState, saveState } from "./storage/stopwatchStore";
import { StopwatchDisplay } from "./components/StopwatchDisplay";
import { StopwatchControls } from "./components/StopwatchControls";
import { LapList } from "./components/LapList";
export default function App() {
  const [state, setState] = useState<StopwatchState | null>(null);
  const [now, setNow] = useState(Date.now);
  const [busy, setBusy] = useState(false);
  const locked = useRef(false);
  const [error, setError] = useState("");
  const [confirm, setConfirm] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);
  async function load() {
    setError("");
    try {
      setState(await loadState());
      setNow(Date.now());
    } catch {
      setError("Could not read saved stopwatch. Please retry.");
    }
  }
  useEffect(() => {
    void load();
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
      await saveState(next);
    } catch {
      setState(state);
      setError(
        "Could not save this action. Your previous state has been restored. Please retry.",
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
          {error} {!state && <button onClick={() => void load()}>Retry</button>}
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
