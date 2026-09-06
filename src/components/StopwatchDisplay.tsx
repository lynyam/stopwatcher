import { formatDuration } from "../domain/duration";
export function StopwatchDisplay({ milliseconds }: { milliseconds: number }) {
  return (
    <div
      className="timer"
      role="timer"
      aria-label="Elapsed time"
      aria-live="off"
    >
      {formatDuration(milliseconds)}
    </div>
  );
}
