export interface Lap {
  id: string;
  number: number;
  durationMs: number;
  totalElapsedMs: number;
  createdAtEpochMs: number;
}
export interface StopwatchState {
  version: 1;
  lastAutomaticStop?: { reason: "lock" | "sleep"; atEpochMs: number };
  status: "idle" | "running" | "stopped";
  accumulatedMs: number;
  runningSinceEpochMs: number | null;
  currentLapStartedAtElapsedMs: number;
  laps: Lap[];
}
export const initialState = (): StopwatchState => ({
  version: 1,
  status: "idle",
  accumulatedMs: 0,
  runningSinceEpochMs: null,
  currentLapStartedAtElapsedMs: 0,
  laps: [],
});
export function elapsed(s: StopwatchState, now: number): number {
  return Math.max(
    s.currentLapStartedAtElapsedMs,
    s.accumulatedMs +
      (s.status === "running" ? Math.max(0, now - s.runningSinceEpochMs!) : 0),
  );
}
export type Action = "start" | "stop" | "lap" | "reset";
export function transition(
  s: StopwatchState,
  action: Action,
  now: number,
  id = crypto.randomUUID(),
): StopwatchState {
  if (action === "start" && s.status !== "running")
    return {
      ...s,
      status: "running",
      runningSinceEpochMs: now,
      lastAutomaticStop: undefined,
    };
  if (action === "stop" && s.status === "running")
    return {
      ...s,
      status: "stopped",
      accumulatedMs: elapsed(s, now),
      runningSinceEpochMs: null,
    };
  if (action === "reset" && s.status === "stopped") return initialState();
  if (action === "lap" && s.status === "running") {
    const total = elapsed(s, now);
    return {
      ...s,
      currentLapStartedAtElapsedMs: total,
      laps: [
        ...s.laps,
        {
          id,
          number: s.laps.length + 1,
          durationMs: total - s.currentLapStartedAtElapsedMs,
          totalElapsedMs: total,
          createdAtEpochMs: now,
        },
      ],
    };
  }
  return s;
}
const nonnegative = (n: unknown): n is number =>
  typeof n === "number" && Number.isSafeInteger(n) && n >= 0;
export function restore(value: unknown): StopwatchState {
  if (!value || typeof value !== "object") return initialState();
  const s = value as StopwatchState;
  if (
    s.version !== 1 ||
    !["idle", "running", "stopped"].includes(s.status) ||
    !nonnegative(s.accumulatedMs) ||
    !nonnegative(s.currentLapStartedAtElapsedMs) ||
    !Array.isArray(s.laps)
  )
    return initialState();
  if (
    s.status === "running"
      ? !nonnegative(s.runningSinceEpochMs)
      : s.runningSinceEpochMs !== null
  )
    return initialState();
  let previous = 0;
  const ids = new Set<string>();
  for (const [i, lap] of s.laps.entries()) {
    if (
      !lap ||
      typeof lap.id !== "string" ||
      !lap.id ||
      ids.has(lap.id) ||
      lap.number !== i + 1 ||
      !nonnegative(lap.durationMs) ||
      !nonnegative(lap.totalElapsedMs) ||
      !nonnegative(lap.createdAtEpochMs) ||
      lap.totalElapsedMs < previous ||
      lap.durationMs !== lap.totalElapsedMs - previous
    )
      return initialState();
    previous = lap.totalElapsedMs;
    ids.add(lap.id);
  }
  if (
    s.currentLapStartedAtElapsedMs !== previous ||
    (s.status !== "running" && previous > s.accumulatedMs) ||
    (s.status === "idle" && (s.accumulatedMs !== 0 || s.laps.length !== 0))
  )
    return initialState();
  if (
    s.lastAutomaticStop !== undefined &&
    (!s.lastAutomaticStop ||
      !["lock", "sleep"].includes(s.lastAutomaticStop.reason) ||
      !nonnegative(s.lastAutomaticStop.atEpochMs))
  ) {
    const { lastAutomaticStop: _, ...rest } = s;
    return rest;
  }
  return s;
}
