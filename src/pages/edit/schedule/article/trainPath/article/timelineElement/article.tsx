import { t } from "i18next";
import { warningsIncludes } from "../../../..";

import {
  InlineTextEditor,
  InlineTimeDeltaEditor,
} from "../../../../../components";
import { useTimelineElement, useTimelineElementActions } from "./context";
import { Trash2 } from "lucide-react";

export default function TimelineElementArticle() {
  const { view, warnings } = useTimelineElement();
  const {
    setNote,
    setBufferDuration,
    setSegmentDuration,
    delete: deleteElem,
  } = useTimelineElementActions();
  return (
    <article>
      {warningsIncludes(warnings, "notNamed") && (
        <p>{t("edit.schedule.trainPath.timelineElement.warning.notNamed")}</p>
      )}

      <InlineTextEditor
        defaultValue={view.note || undefined}
        placeholder={""}
        onConfirm={(note) => {
          setNote(note);
        }}
      />
      <InlineTimeDeltaEditor
        onConfirm={(sec) => {
          setSegmentDuration(sec);
        }}
        defaultValueSec={view.segmentSec}
      />
      <InlineTimeDeltaEditor
        onConfirm={(sec) => {
          setBufferDuration(sec);
        }}
        defaultValueSec={view.bufferSec}
      />

      <button onClick={deleteElem}>
        <Trash2 />
      </button>
    </article>
  );
}
