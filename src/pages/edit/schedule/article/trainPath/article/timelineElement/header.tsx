import { t } from "i18next";
import {
  DraftTemplateTimelineElementView,
  TimelineElementEditCommandForm,
} from "../../../../../../../bindings/contracts";
import { InlineTextEditor } from "../../../../../components";
import { Mutator } from "../../../..";

export default function TimelineElementHeader({
  view,
  mutateTimeElem,
}: {
  view: DraftTemplateTimelineElementView;
  mutateTimeElem: Mutator<TimelineElementEditCommandForm>;
}) {
  return (
    <header>
      <h3>
        {view.name}
        <InlineTextEditor
          defaultValue={view.name || undefined}
          placeholder={t(
            "edit.schedule.trainPath.timelineElement.namePlaceholder",
          )}
          onConfirm={(name) => {
            mutateTimeElem({ kind: "setName", name });
          }}
        />
      </h3>
    </header>
  );
}
