import { Trash2 } from "lucide-react";
import { InlineTextEditor } from "../../../../../components";

import { useTimelineElement, useTimelineElementActions } from "./context";
import WithTip from "../../../../../../../components/WithTip";
import { t } from "i18next";

export default function TimelineElementHeader() {
  const { view } = useTimelineElement();
  const { setName, delete: deleteElem } = useTimelineElementActions();
  return (
    <header className="flex flex-row items-center justify-between gap-2">
      <h3>
        <InlineTextEditor
          defaultValue={view.name || undefined}
          onConfirm={(name) => {
            setName(name);
          }}
        />
      </h3>
      <WithTip
        description={t("edit.schedule.trainPath.timelineElement.delete")}
      >
        <button
          onClick={deleteElem}
          className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md bg-gray-200 p-1 text-red-600 transition-transform hover:scale-105 active:scale-95"
        >
          <Trash2 size={20} />
        </button>
      </WithTip>
    </header>
  );
}
