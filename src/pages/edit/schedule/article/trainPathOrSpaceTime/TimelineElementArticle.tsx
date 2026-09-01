import { InlineTimeDeltaEditor, WarningMessage } from "../../../components";
import {
  useTimelineElement,
  useTimelineElementActions,
} from "./TimelineElementContext";
import { ClockArrowLeft, ListTodo, TrainFront } from "lucide-react";
import { useScheduleEditInfo } from "../../infoStore";
import { useState } from "react";
import Modal from "react-modal";
import { TasksList } from "../task";
import { t } from "i18next";
import GlassCard from "../../../../../components/GlassCard";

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
    <article className="flex flex-row content-between gap-2">
      <div className="flex flex-col gap-2">
        <TimelineElementTasksList />
        <div className="flex flex-row items-center gap-2">
          <TrainFront />
          <InlineTimeDeltaEditor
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
        <div className="flex flex-row items-center gap-2">
          <ClockArrowLeft />
          <InlineTimeDeltaEditor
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
    </article>
  );
}

function TimelineElementTasksList() {
  const tasks = useScheduleEditInfo((i) => i.view.tasks);
  const { view } = useTimelineElement();
  const [isOpen, setIsOpen] = useState(false);
  const [isFiltered, setIsFiltered] = useState(true);

  return (
    <>
      <button
        className="flex flex-row items-center gap-2"
        onClick={() => setIsOpen(!isOpen)}
      >
        <ListTodo />
        <p>{tasks.filter((t) => t.elementId === view.id).length} tasks</p>
      </button>

      <Modal
        isOpen={isOpen}
        onRequestClose={() => setIsOpen(false)}
        className={
          "max-h-full w-10/12 overflow-visible bg-none pb-10 outline-none"
        }
        overlayClassName={
          "bg-gray-200/10 backdrop-blur-xs fixed inset-0 flex items-center justify-center overflow-y-auto  "
        }
      >
        <div className="py-10">
          <GlassCard className="flex flex-col gap-2.5" radius={20}>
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

            <TasksList taskOwnerElemId={view.id} belongsOnly={isFiltered} />
          </GlassCard>
        </div>
      </Modal>
    </>
  );
}
