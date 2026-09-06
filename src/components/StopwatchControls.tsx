import type { Action, StopwatchState } from "../domain/stopwatch";
export function StopwatchControls({
  status,
  busy,
  act,
}: {
  status: StopwatchState["status"];
  busy: boolean;
  act: (a: Action) => void;
}) {
  return (
    <div className="controls">
      {status === "running" ? (
        <>
          <button disabled={busy} onClick={() => act("lap")}>
            Lap
          </button>
          <button className="stop" disabled={busy} onClick={() => act("stop")}>
            Stop
          </button>
        </>
      ) : (
        <>
          {status === "stopped" && (
            <button disabled={busy} onClick={() => act("reset")}>
              Reset
            </button>
          )}
          <button
            className="start"
            disabled={busy}
            onClick={() => act("start")}
          >
            {status === "idle" ? "Start" : "Resume"}
          </button>
        </>
      )}
    </div>
  );
}
