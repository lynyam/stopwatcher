// @vitest-environment jsdom
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import App from "./App";
import { initialState, type StopwatchState } from "./domain/stopwatch";
const storage = vi.hoisted(() => ({ load: vi.fn(), save: vi.fn() }));
vi.mock("./storage/stopwatchStore", () => ({
  loadState: storage.load,
  saveState: storage.save,
}));
let persisted: StopwatchState;
beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(100000);
  persisted = initialState();
  storage.load.mockReset();
  storage.save.mockReset();
  storage.load.mockImplementation(async () => structuredClone(persisted));
  storage.save.mockImplementation(async (state: StopwatchState) => {
    persisted = structuredClone(state);
  });
  HTMLDialogElement.prototype.showModal = function () {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function () {
    this.removeAttribute("open");
  };
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});
async function mount() {
  await act(async () => {
    render(<App />);
  });
}
async function click(name: string) {
  await act(async () => {
    fireEvent.click(screen.getByRole("button", { name }));
  });
}
async function advance(ms: number) {
  await act(async () => {
    vi.advanceTimersByTime(ms);
  });
}
it("restores two laps and frozen time, resumes offline, and freezes again", async () => {
  await mount();
  await click("Start");
  await advance(2000);
  await click("Lap");
  await advance(3000);
  await click("Lap");
  await click("Stop");
  expect(persisted.laps.map((l) => l.durationMs)).toEqual([2000, 3000]);
  cleanup();
  await advance(10000);
  await mount();
  expect(screen.getByRole("timer").textContent).toBe("00:00:05");
  expect(screen.getAllByRole("row")).toHaveLength(3);
  await click("Resume");
  cleanup();
  await advance(3600000);
  await mount();
  expect(screen.getByRole("timer").textContent).toBe("01:00:05");
  await click("Stop");
  cleanup();
  await advance(10000);
  await mount();
  expect(screen.getByRole("timer").textContent).toBe("01:00:05");
  await click("Resume");
  await advance(2000);
  expect(screen.getByRole("timer").textContent).toBe("01:00:07");
});
it("refreshes only while running and never saves on refresh", async () => {
  const intervals = vi.spyOn(window, "setInterval");
  const clears = vi.spyOn(window, "clearInterval");
  await mount();
  expect(intervals).not.toHaveBeenCalled();
  await click("Start");
  expect(intervals).toHaveBeenCalledTimes(1);
  const interval = intervals.mock.results[0].value;
  await advance(5000);
  expect(storage.save).toHaveBeenCalledTimes(1);
  await click("Stop");
  expect(clears).toHaveBeenCalledWith(interval);
  await click("Resume");
  const resumedInterval = intervals.mock.results[1].value;
  cleanup();
  expect(clears).toHaveBeenCalledWith(resumedInterval);
  intervals.mockRestore();
  clears.mockRestore();
});
it("requires confirmation before deleting meaningful state", async () => {
  await mount();
  await click("Start");
  await advance(2000);
  await click("Lap");
  await click("Stop");
  await click("Reset");
  await click("Cancel");
  expect(persisted.laps).toHaveLength(1);
  await click("Reset");
  await act(async () => {
    fireEvent.click(
      within(screen.getByRole("dialog")).getByRole("button", {
        name: "Reset",
      }),
    );
  });
  expect(persisted).toEqual(initialState());
  expect(screen.getByRole("timer").textContent).toBe("00:00:00");
});
it("rolls back a failed save", async () => {
  await mount();
  storage.save.mockRejectedValueOnce(new Error("disk full"));
  await click("Start");
  expect(screen.getByRole("status").textContent).toBe("Ready");
  expect(screen.getByRole("alert").textContent).toContain("Could not save");
  expect(persisted).toEqual(initialState());
});
it("blocks further actions until the current save completes", async () => {
  await mount();
  let finish!: () => void;
  storage.save.mockImplementationOnce(
    () =>
      new Promise<void>((resolve) => {
        finish = resolve;
      }),
  );
  await click("Start");
  expect(
    (screen.getByRole("button", { name: "Stop" }) as HTMLButtonElement)
      .disabled,
  ).toBe(true);
  await click("Stop");
  expect(storage.save).toHaveBeenCalledTimes(1);
  await act(async () => {
    finish();
  });
  expect(
    (screen.getByRole("button", { name: "Stop" }) as HTMLButtonElement)
      .disabled,
  ).toBe(false);
});
it("withholds controls until load completes and offers retry on read failure", async () => {
  storage.load.mockRejectedValueOnce(new Error("permission denied"));
  await mount();
  expect(screen.queryByRole("button", { name: "Start" })).toBeNull();
  expect(storage.save).not.toHaveBeenCalled();
  await click("Retry");
  expect(screen.getByRole("button", { name: "Start" })).toBeTruthy();
});
