import { WarningMessage } from "../../../components";
import {
  useTimelineElement,
  useTimelineElementActions,
} from "./TimelineElementContext";
import { ClipboardCheck, ClockArrowLeft, TrainFront } from "lucide-react";
import { useScheduleEditInfo } from "../../infoStore";
import { useState } from "react";
import Modal from "react-modal";
import { TasksList } from "../task";
import { t } from "i18next";

import { InlineTimeDeltaMinutesEditor } from "../../../components/inlineEditor/TimeDelta";

export default function TimelineElementArticle() {
  const { view, warnings } = useTimelineElement();
  const { setBufferDuration, setSegmentDuration } = useTimelineElementActions();

  const hasInvalidSegmentDuration = warnings.some(
    (w) => w.kind === "invalidSegmentDuration",
  );
  const hasInvalidBufferDuration = warnings.some(
    (w) => w.kind === "invalidBufferDuration",
  );

  return (
    <article className="flex flex-row content-start justify-between gap-2">
      <div className="flex w-2/3 flex-col gap-2">
        <div className="flex- flex items-center gap-2 rounded-lg bg-sky-500/20">
          <span className="rounded-lg bg-sky-500 p-1">
            <TrainFront size={20} />
          </span>
          <InlineTimeDeltaMinutesEditor
            onConfirm={(sec) => {
              setSegmentDuration(sec);
            }}
            defaultValueSec={view.segmentSec}
            isError={hasInvalidSegmentDuration}
          />
        </div>
        <WarningMessage
          message={t(
            "edit.schedule.trainPath.timelineElement.warning.invalidSegmentDuration",
          )}
          isVisible={hasInvalidSegmentDuration}
        />
        <div className="flex flex-row items-center gap-2 rounded-lg bg-white/20">
          <span className="rounded-lg bg-gray-300 p-1">
            <ClockArrowLeft size={20} className="text-sky-500" />
          </span>
          <InlineTimeDeltaMinutesEditor
            onConfirm={(sec) => {
              setBufferDuration(sec);
            }}
            defaultValueSec={view.bufferSec}
            isError={hasInvalidBufferDuration}
          />
        </div>
        <WarningMessage
          message={t(
            "edit.schedule.trainPath.timelineElement.warning.invalidBufferDuration",
          )}
          isVisible={hasInvalidBufferDuration}
        />
      </div>
      <div className="w-1/3">
        <TimelineElementTasksList />
      </div>
    </article>
  );
}

function TimelineElementTasksList() {
  const tasks = useScheduleEditInfo((i) => i.view.tasks);
  const { view } = useTimelineElement();
  const [isOpen, setIsOpen] = useState(false);
  const [isFiltered, setIsFiltered] = useState(true);
  const taskCount = tasks.filter((t) => t.elementId === view.id).length;
  return (
    <>
      <button
        className="relative flex min-w-12 flex-row items-center justify-center gap-2 rounded-lg p-3 text-sm transition-transform hover:scale-105 active:scale-95"
        onClick={() => setIsOpen(!isOpen)}
      >
        <span className="rounded-lg bg-white/20 p-3">
          <ClipboardCheck size={20} />
        </span>
        {taskCount > 0 ? (
          <p className="absolute bottom-9 left-14 mb-2 w-max -translate-x-1/2 rounded-full bg-sky-500 px-2 py-0.5">
            {taskCount > 9 ? "9+" : taskCount}
          </p>
        ) : null}
      </button>

      <Modal
        isOpen={isOpen}
        onRequestClose={() => setIsOpen(false)}
        className={
          "max-h-full w-10/12 overflow-visible bg-none pb-10 outline-none"
        }
        overlayClassName={
          "bg-gray-800/50 backdrop-blur-xs fixed inset-0 flex items-center justify-center overflow-y-auto  "
        }
      >
        <div className="py-10">
          <div className="flex flex-row content-around gap-10">
            <button
              className="w-2/5 rounded bg-blue-500 px-4 py-2 font-bold text-white hover:bg-blue-700"
              onClick={() => setIsFiltered(!isFiltered)}
            >
              {isFiltered ? "Show All" : "Show Filtered"}
            </button>
            <button
              className="w-2/5 rounded bg-blue-500 px-4 py-2 font-bold text-white hover:bg-blue-700"
              onClick={() => setIsOpen(false)}
            >
              Close
            </button>
          </div>

          {/*条件レンダリングじゃないとソート時に再レンダリングされて激重になる*/}
          {isOpen && (
            <TasksList taskOwnerElemId={view.id} belongsOnly={isFiltered} />
          )}
        </div>
      </Modal>
    </>
  );
}
