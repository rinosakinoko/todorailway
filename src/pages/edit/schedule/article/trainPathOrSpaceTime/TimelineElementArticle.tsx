import { WarningMessage } from "../../../components";
import {
  useTimelineElement,
  useTimelineElementActions,
} from "./TimelineElementContext";
import { ClipboardCheck, ClockArrowLeft, TrainFront } from "lucide-react";
import { useScheduleEditInfo } from "../../infoStore";
import { useState } from "react";
import { TasksList } from "../task";
import { t } from "i18next";

import { ModalWindow } from "../../../../../components/ModalWindow";
import { InlineTimeDeltaMinutesEditor } from "../../../components/inlineEditor";
import { FrameButton } from "../../../../../components/Button";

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
        <div className="flex flex-row items-center gap-2 rounded-lg bg-sky-500/20">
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

      <ModalWindow isOpen={isOpen} onRequestClose={() => setIsOpen(false)}>
        <div className="flex flex-col items-center justify-center gap-10 py-10">
          <div className="flex w-full flex-row content-around gap-10">
            <FrameButton color="sky" onClick={() => setIsFiltered(!isFiltered)}>
              {isFiltered
                ? t("edit.schedule.trainPath.timelineElement.showAllTasks")
                : t(
                    "edit.schedule.trainPath.timelineElement.showOnlyTasksInThisTimelineElement",
                  )}
            </FrameButton>

            <FrameButton onClick={() => setIsOpen(false)} color="white">
              {t("back")}
            </FrameButton>
          </div>

          {/*条件レンダリングじゃないとソート時に再レンダリングされて激重になる*/}
          {isOpen && (
            <TasksList taskOwnerElemId={view.id} belongsOnly={isFiltered} />
          )}
        </div>
      </ModalWindow>
    </>
  );
}
