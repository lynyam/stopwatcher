import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { restore, type StopwatchState } from "../domain/stopwatch";
export interface Snapshot {
  state: StopwatchState;
  revision: number;
  persistenceError: string | null;
}
function decode(snapshot: Snapshot): Snapshot {
  return { ...snapshot, state: restore(snapshot.state) };
}
export async function loadState(): Promise<Snapshot> {
  return decode(await invoke<Snapshot>("load_stopwatch"));
}
export async function saveState(
  state: StopwatchState,
  expectedRevision: number,
): Promise<Snapshot> {
  return decode(
    await invoke<Snapshot>("save_stopwatch", { state, expectedRevision }),
  );
}
export async function watchState(
  onChange: (snapshot: Snapshot) => void,
): Promise<() => void> {
  return listen<Snapshot>("stopwatch-changed", (event) =>
    onChange(decode(event.payload)),
  );
}
