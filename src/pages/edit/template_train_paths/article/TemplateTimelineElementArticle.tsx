import { ClockArrowLeft, TrainFront } from "lucide-react";

import { t } from "i18next";
import { WarningMessage } from "../../components";
import {
  useTemplateTimelineElement,
  useTemplateTimelineElementActions,
} from "./TemplateTimelineElementContext";
import { InlineTimeDeltaMinutesEditor } from "../../components/inlineEditor";

export function TemplateTimelineElementArticle() {
  const { view, warnings } = useTemplateTimelineElement();
  const { setBufferDuration, setSegmentDuration } =
    useTemplateTimelineElementActions();

  const hasInvalidSegmentDuration = warnings.some(
    (w) => w.kind === "invalidSegmentDuration",
  );
  const hasInvalidBufferDuration = warnings.some(
    (w) => w.kind === "invalidBufferDuration",
  );

  return (
    <article className="flex flex-row content-between gap-2">
      <div className="flex w-full flex-col gap-2">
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
            "edit.templateTrainPath.timelineElement.warning.invalidSegmentDuration",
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
            "edit.templateTrainPath.timelineElement.warning.invalidBufferDuration",
          )}
          isVisible={hasInvalidBufferDuration}
        />
      </div>
    </article>
  );
}
