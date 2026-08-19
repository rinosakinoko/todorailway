import { t } from "i18next";
import { InlineTextEditor } from "../../../../../components";

import { useTimelineElement, useTimelineElementActions } from "./context";

export default function TimelineElementHeader() {
  const { view } = useTimelineElement();
  const { setName } = useTimelineElementActions();
  console.log("TimelineElementHeader", { view });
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
            setName(name);
          }}
        />
      </h3>
    </header>
  );
}
