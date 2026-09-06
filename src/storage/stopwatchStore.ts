import { invoke } from "@tauri-apps/api/core";
import { restore, type StopwatchState } from "../domain/stopwatch";
export async function loadState(): Promise<StopwatchState> {
  return restore(await invoke<unknown>("load_stopwatch"));
}
export async function saveState(state: StopwatchState): Promise<void> {
  await invoke("save_stopwatch", { state });
}
