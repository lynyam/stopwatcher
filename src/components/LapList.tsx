import type { Lap } from "../domain/stopwatch";
import { formatDuration } from "../domain/duration";
export function LapList({ laps }: { laps: Lap[] }) {
  return laps.length ? (
    <table>
      <caption>Recorded laps</caption>
      <thead>
        <tr>
          <th>Lap</th>
          <th>Duration</th>
          <th>Total</th>
        </tr>
      </thead>
      <tbody>
        {[...laps].reverse().map((l) => (
          <tr key={l.id}>
            <th scope="row">Lap {l.number}</th>
            <td>{formatDuration(l.durationMs)}</td>
            <td>{formatDuration(l.totalElapsedMs)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  ) : null;
}
