import { t } from "i18next";
import { Mutator, warningsIncludes } from "../../../..";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  TimelineElementEditCommandForm,
} from "../../../../../../../bindings/contracts";
import {
  InlineTextEditor,
  InlineTimeDeltaEditor,
} from "../../../../../components";

export default function TimelineElementArticle({
  view,
  mutateTimeElem,
  warnings,
}: {
  warnings: DraftTimelineElementWarning[];
  view: DraftTimelineElementView;
  mutateTimeElem: Mutator<TimelineElementEditCommandForm>;
}) {
  return (
    <article>
      {warningsIncludes(warnings, "notNamed") && (
        <p>{t("edit.schedule.trainPath.timelineElement.warning.notNamed")}</p>
      )}

      <InlineTextEditor
        defaultValue={view.note || undefined}
        placeholder={""}
        onConfirm={(note) => {
          mutateTimeElem({ kind: "setNote", note });
        }}
      />
      <InlineTimeDeltaEditor
        onConfirm={(sec) => {
          mutateTimeElem({ kind: "segmentDuration", duration_sec: sec });
        }}
        defaultValueSec={view.segmentSec}
      />
      <InlineTimeDeltaEditor
        onConfirm={(sec) => {
          mutateTimeElem({ kind: "bufferDuration", duration_sec: sec });
        }}
        defaultValueSec={view.bufferSec}
      />
    </article>
  );
}
