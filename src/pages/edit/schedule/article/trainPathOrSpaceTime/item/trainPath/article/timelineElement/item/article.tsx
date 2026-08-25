import { InlineTimeDeltaEditor } from "../../../../../../../../components";
import { useTimelineElement, useTimelineElementActions } from "../context";
import { ClockArrowLeft, ListTodo, TrainFront } from "lucide-react";
import { useScheduleEditInfo } from "../../../../../../../infoStore";
import { useState } from "react";
import Modal from "react-modal";
import { TasksList } from "../../../../../../task";

export default function TimelineElementArticle() {
  const { view } = useTimelineElement();
  const { setBufferDuration, setSegmentDuration } = useTimelineElementActions();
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
          />
        </div>
        <div className="flex flex-row items-center gap-2">
          <ClockArrowLeft />
          <InlineTimeDeltaEditor
            onConfirm={(sec) => {
              setBufferDuration(sec);
            }}
            defaultValueSec={view.bufferSec}
          />
        </div>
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
        className={"w-80 bg-none outline-none"}
        overlayClassName={
          "bg-gray-200/10 backdrop-blur-xs fixed inset-0 flex items-center justify-center"
        }
      >
        <div className="">
          <input
            type="checkbox"
            checked={isFiltered}
            onChange={(e) => setIsFiltered(e.target.checked)}
          />

          {isFiltered && <TasksList filter={(t) => t.elementId === view.id} />}
          {isFiltered || <TasksList />}
        </div>
      </Modal>
    </>
  );
}
