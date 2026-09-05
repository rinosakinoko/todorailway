import { ClockArrowLeft, TrainFront } from "lucide-react";

import { t } from "i18next";
import { InlineTimeDeltaEditor, WarningMessage } from "../../components";
import {
  useTemplateTimelineElement,
  useTemplateTimelineElementActions,
} from "./TemplateTimelineElementContext";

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
      <div className="flex flex-col gap-2">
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
