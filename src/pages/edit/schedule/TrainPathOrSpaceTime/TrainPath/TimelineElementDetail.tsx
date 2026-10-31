import {
  minToSec,
  secToMin,
  splitLocalDateTime,
  toLocalDateTimeString,
} from "../../../../../utils/time";
import {
  InlineMinutesEditor,
  InlineTextEditor,
} from "../../../components/inlineEditor";
import { Play, Trash2 } from "lucide-react";
import { TimelineElementTasks } from "./TimelineElementTask";
import { AlertIcon } from "../../../utils/AlertIcon";
import { useTimelineElement } from "./../../hooks/useTimelineElement";
import { useTrainPath } from "../../hooks/useTrainPath";
import { UtcString } from "../../../../../bindings/contracts";

// 学習メモ：onClickにわたす関係上、値が変化してもonClickハンドラが発火した当時の値から変化しないので、TimelineElementDetailにはidだけ渡して、内部でuseTrainPathでelementを取得するようにする
export function TimelineElementDetail({
  pathId,
  elemId,
  pathStartTime,
  closeDrawer,
}: {
  pathId: string;
  elemId: string;
  pathStartTime: Date;
  closeDrawer: () => void;
}) {
  const { view, mutateTimelineElement, deleteTimelineElement, hasWarning } =
    useTimelineElement(pathId, elemId);

  const elemTimes = useElemStartAndEndTime(pathId, elemId, pathStartTime);

  if (!view || !elemTimes) return;

  const { segStartTime, bufStartTime, bufEndTime } = elemTimes;
  return (
    <article
      className="flex max-h-full flex-col gap-8 overflow-auto p-4 pb-20"
      key={view.id}
    >
      <h4>
        <InlineTextEditor
          className="w-full rounded-md border-none bg-mist-700 p-2 text-2xl font-bold outline-none focus:bg-mist-600"
          value={view.name}
          onConfirm={(name) =>
            mutateTimelineElement({
              kind: "setName",
              name,
            })
          }
        />
      </h4>
      <p className="flex flex-row items-end gap-4">
        <span className="flex flex-col">
          <label htmlFor="segment-sec-input" className="text-sm">
            集中区間
          </label>
          <span className="flex flex-row items-end gap-0.5">
            <InlineMinutesEditor
              valueMin={secToMin(view.segmentSec)}
              onConfirm={(newMin) => {
                mutateTimelineElement({
                  kind: "segmentDuration",
                  duration_sec: minToSec(newMin),
                });
              }}
              className={`rounded-md border-none p-1 text-center text-xl font-bold outline-none focus:bg-mist-600 ${hasWarning("invalidSegmentDuration") ? "bg-red-500/50" : "bg-mist-700"}`}
              id="segment-sec-input"
            />
            <span className="text-sm">分</span>
          </span>
        </span>
        {hasWarning("invalidSegmentDuration") ? (
          <span className="inline-flex flex-row items-center justify-center gap-2 rounded-md border-3 border-red-500/50 px-2">
            <AlertIcon />
            <span className="font-bold">
              1分以上24時間以内で指定してください
            </span>
          </span>
        ) : (
          <span className="inline-flex flex-row items-center gap-1 text-xl font-bold text-mist-400">
            <span>
              {
                splitLocalDateTime(
                  toLocalDateTimeString(
                    segStartTime.toISOString() as UtcString,
                  ),
                )[1]
              }
            </span>

            <Play size={14} />

            <span>
              {
                splitLocalDateTime(
                  toLocalDateTimeString(
                    bufStartTime.toISOString() as UtcString,
                  ),
                )[1]
              }
            </span>
          </span>
        )}
      </p>
      <p className="flex flex-row items-end gap-4">
        <span className="flex flex-col">
          <label htmlFor="buffer-sec-input" className="text-sm">
            バッファ区間
          </label>
          <span className="flex flex-row items-end gap-0.5">
            <InlineMinutesEditor
              valueMin={secToMin(view.bufferSec)}
              onConfirm={(newMin) => {
                mutateTimelineElement({
                  kind: "bufferDuration",
                  duration_sec: minToSec(newMin),
                });
              }}
              className={`rounded-md border-none p-1 text-center text-xl font-bold outline-none focus:bg-mist-600 ${hasWarning("invalidBufferDuration") ? "bg-red-500/50" : "bg-mist-700"}`}
              id="buffer-sec-input"
            />
            <span className="text-sm">分</span>
          </span>
        </span>
        {hasWarning("invalidBufferDuration") ? (
          <span className="inline-flex flex-row items-center justify-center gap-2 rounded-md border-3 border-red-500/50 px-2">
            <AlertIcon />
            <span className="font-bold">
              1分以上24時間以内で指定してください
            </span>
          </span>
        ) : (
          <span className="inline-flex flex-row items-center gap-1 text-xl font-bold text-mist-400">
            <span>
              {
                splitLocalDateTime(
                  toLocalDateTimeString(
                    bufStartTime.toISOString() as UtcString,
                  ),
                )[1]
              }
            </span>

            <Play size={14} />

            <span>
              {
                splitLocalDateTime(
                  toLocalDateTimeString(bufEndTime.toISOString() as UtcString),
                )[1]
              }
            </span>
          </span>
        )}
      </p>
      <div className="h-2/5 max-h-2/5">
        <p className="text-sm">チェックリスト</p>
        <TimelineElementTasks elemId={view.id} />
      </div>

      <div className="flex flex-row justify-end">
        <button
          type="button"
          onClick={async () => {
            await deleteTimelineElement();
            closeDrawer();
          }}
          className="rounded-md bg-red-700/50 p-2 text-red-600 transition-colors hover:bg-red-700/80 active:bg-red-700/90"
        >
          <Trash2 size={16} />
        </button>
      </div>
    </article>
  );
}

function useElemStartAndEndTime(
  pathId: string,
  elemId: string,
  pathStartTime: Date,
) {
  const { view: path } = useTrainPath(pathId);
  if (!path) return;

  const elemIndex = path.view.timelineElements.findIndex(
    (e) => e.id === elemId,
  );
  const thisElem = path.view.timelineElements[elemIndex];
  if (!thisElem) return;

  const prevElems = path.view.timelineElements.slice(0, elemIndex);
  const prevElemsDurationSec = prevElems.reduce(
    (acc, elem) => acc + elem.segmentSec + elem.bufferSec,
    0,
  );

  const segStartTime = new Date(pathStartTime);
  segStartTime.setSeconds(segStartTime.getSeconds() + prevElemsDurationSec, 0);
  const bufStartTime = new Date(segStartTime);
  bufStartTime.setSeconds(bufStartTime.getSeconds() + thisElem.segmentSec, 0);
  const bufEndTime = new Date(bufStartTime);
  bufEndTime.setSeconds(bufEndTime.getSeconds() + thisElem.bufferSec, 0);

  return {
    segStartTime,
    bufStartTime,
    bufEndTime,
  };
}
