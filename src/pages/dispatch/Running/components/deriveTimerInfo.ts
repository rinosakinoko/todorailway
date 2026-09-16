import { ActivatedTimelineElementView } from "../../../../bindings/contracts";

export type RunningTimeInfo = {
  segRestSec: number;
  bufRestSec: number;
  delaySec: number;
};
export function deriveTimerInfo(
  view: ActivatedTimelineElementView,
  now: Date,
): RunningTimeInfo {
  const bufStartSec = new Date(view.bufferStart).getTime() / 1000;
  const endSec = new Date(view.end).getTime() / 1000;
  const nowSec = new Date(now).getTime() / 1000;

  const segRestSec = Math.floor(Math.max(0, bufStartSec - nowSec));
  const bufRestSec = Math.floor(Math.max(0, endSec - nowSec));
  const delaySec = Math.floor(Math.max(0, nowSec - endSec));

  return { segRestSec, bufRestSec, delaySec };
}
