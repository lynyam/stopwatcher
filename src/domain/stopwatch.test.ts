import { describe, expect, it } from "vitest";
import { elapsed, initialState, restore, transition } from "./stopwatch";
import { formatDuration } from "./duration";
describe("stopwatch", () => {
  it("starts from zero", () => {
    const s = transition(initialState(), "start", 1000);
    expect(s.status).toBe("running");
    expect(elapsed(s, 1000)).toBe(0);
  });
  it("derives running time from timestamps", () => {
    expect(elapsed(transition(initialState(), "start", 1000), 5100)).toBe(4100);
  });
  it("stops and freezes", () => {
    const s = transition(
      transition(initialState(), "start", 1000),
      "stop",
      5000,
    );
    expect(s.status).toBe("stopped");
    expect(elapsed(s, 999999)).toBe(4000);
  });
  it("resumes accumulated time", () => {
    let s = transition(initialState(), "start", 1000);
    s = transition(s, "stop", 5000);
    s = transition(s, "start", 10000);
    expect(elapsed(s, 12000)).toBe(6000);
  });
  it("records the first lap", () => {
    const s = transition(
      transition(initialState(), "start", 1000),
      "lap",
      5000,
    );
    expect(s.laps[0]).toMatchObject({
      number: 1,
      durationMs: 4000,
      totalElapsedMs: 4000,
      createdAtEpochMs: 5000,
    });
    expect(s.status).toBe("running");
  });
  it("records individual and total times for multiple laps", () => {
    let s = transition(initialState(), "start", 1000);
    s = transition(s, "lap", 5000);
    s = transition(s, "lap", 7000);
    expect(s.laps[1]).toMatchObject({
      number: 2,
      durationMs: 2000,
      totalElapsedMs: 6000,
    });
  });
  it("excludes stopped time from elapsed and the current lap", () => {
    let s = transition(initialState(), "start", 1000);
    s = transition(s, "lap", 3000);
    s = transition(s, "stop", 5000);
    s = transition(s, "start", 100000);
    s = transition(s, "lap", 101000);
    expect(s.laps[1].durationMs).toBe(3000);
    expect(elapsed(s, 101000)).toBe(5000);
  });
  it("restores frozen state and laps exactly", () => {
    let s = transition(initialState(), "start", 1000);
    s = transition(s, "lap", 3000);
    s = transition(s, "stop", 5000);
    const loaded = restore(JSON.parse(JSON.stringify(s)));
    expect(loaded).toEqual(s);
    expect(elapsed(loaded, 999999)).toBe(4000);
  });
  it("includes hours offline when restoring a running stopwatch", () => {
    const s = restore(
      JSON.parse(JSON.stringify(transition(initialState(), "start", 1000))),
    );
    expect(elapsed(s, 1000 + 8 * 3600000)).toBe(8 * 3600000);
  });
  it("resets time and laps", () => {
    let s = transition(initialState(), "start", 1000);
    s = transition(s, "lap", 3000);
    s = transition(s, "stop", 5000);
    expect(transition(s, "reset", 6000)).toEqual(initialState());
  });
  it.each([
    null,
    undefined,
    {},
    { ...initialState(), version: 2 },
    { ...initialState(), accumulatedMs: -1 },
    { ...initialState(), accumulatedMs: Infinity },
    { ...initialState(), laps: [null] },
    { ...initialState(), status: "running" },
    { ...initialState(), currentLapStartedAtElapsedMs: 5 },
  ])("safely rejects invalid data %j", (value) => {
    expect(restore(value)).toEqual(initialState());
  });
  it("rejects inconsistent lap totals", () => {
    let s = transition(initialState(), "start", 1000);
    s = transition(s, "lap", 3000);
    s.laps[0].durationMs = 1;
    expect(restore(s)).toEqual(initialState());
  });
  it("formats hours beyond 24", () => {
    expect(formatDuration(100 * 3600000 + 62000)).toBe("100:01:02");
    expect(formatDuration(0)).toBe("00:00:00");
  });
  it("never displays negative durations after clock rollback", () => {
    const s = transition(initialState(), "start", 1000);
    expect(elapsed(s, 500)).toBe(0);
    expect(formatDuration(-1000)).toBe("00:00:00");
    const lapped = transition(s, "lap", 3000);
    expect(transition(lapped, "lap", 2000).laps[1].durationMs).toBe(0);
  });
  it("ignores unavailable actions", () => {
    const idle = initialState();
    expect(transition(idle, "lap", 1)).toBe(idle);
    expect(transition(idle, "stop", 1)).toBe(idle);
    const running = transition(idle, "start", 1);
    expect(transition(running, "reset", 2)).toBe(running);
    expect(transition(running, "start", 2)).toBe(running);
  });
});

it("restores automatic-stop metadata and clears it on resume or reset", () => {
  const stopped = {
    ...transition(transition(initialState(), "start", 1000), "stop", 5000),
    lastAutomaticStop: { reason: "lock" as const, atEpochMs: 5000 },
  };
  expect(restore(JSON.parse(JSON.stringify(stopped)))).toEqual(stopped);
  expect(
    transition(stopped, "start", 100000).lastAutomaticStop,
  ).toBeUndefined();
  expect(
    transition(stopped, "reset", 100000).lastAutomaticStop,
  ).toBeUndefined();
  expect(
    restore({ ...stopped, lastAutomaticStop: { reason: "bad" } }).status,
  ).toBe("stopped");
  expect(
    restore({ ...stopped, lastAutomaticStop: null }).lastAutomaticStop,
  ).toBeUndefined();
});
