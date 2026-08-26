import { Trash2 } from "lucide-react";
import { InlineTextEditor, WarningMessage } from "../../../components";

import {
  useTimelineElement,
  useTimelineElementActions,
} from "./TimelineElementContext";

import { t } from "i18next";
import GuardedButton from "../../../../../components/GuardedButton";

export default function TimelineElementHeader() {
  const { view, warnings } = useTimelineElement();
  const { setName, delete: deleteElem } = useTimelineElementActions();
  const hasNotNamedWarning = warnings.some((w) => w.kind === "notNamed");
  return (
    <>
      <header className="flex flex-row items-center justify-between gap-2">
        <h3>
          <InlineTextEditor
            defaultValue={view.name || undefined}
            onConfirm={(name) => {
              setName(name);
            }}
            placeholder={t(
              "edit.schedule.trainPath.timelineElement.namePlaceholder",
            )}
            isError={hasNotNamedWarning}
          />
        </h3>

        <GuardedButton
          onClick={deleteElem}
          className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md p-1 transition-transform hover:scale-105 active:scale-95"
          confirmMessage={t(
            "edit.schedule.trainPath.timelineElement.deleteConfirm",
            {
              elementName:
                view.name ||
                t("edit.schedule.trainPath.timelineElement.namePlaceholder"),
            },
          )}
          confirmButtonLabel={t(
            "edit.schedule.trainPath.timelineElement.deleteConfirmButton",
          )}
          cancelButtonLabel={t(
            "edit.schedule.trainPath.timelineElement.deleteCancelButton",
          )}
        >
          <Trash2 size={20} />
        </GuardedButton>
      </header>
      <WarningMessage
        message={t("edit.schedule.trainPath.timelineElement.warning.notNamed")}
        isVisible={hasNotNamedWarning}
      />
    </>
  );
}
