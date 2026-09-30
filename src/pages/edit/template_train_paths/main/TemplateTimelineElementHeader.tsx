import { Trash2 } from "lucide-react";

import {
  useTemplateTimelineElement,
  useTemplateTimelineElementActions,
} from "./TemplateTimelineElementContext";

import { t } from "i18next";
import GuardedButton from "../../../../components/GuardedButton";
import { InlineTextEditor } from "../../components";

export function TemplateTimelineElementHeader() {
  const { view } = useTemplateTimelineElement();
  const { setName, delete: deleteElem } = useTemplateTimelineElementActions();

  return (
    <>
      <header className="flex w-full flex-row items-center justify-between">
        <h3>
          <InlineTextEditor
            defaultValue={view.name || undefined}
            onConfirm={(name) => {
              setName(name);
            }}
            placeholder={t(
              "edit.templateTrainPath.timelineElement.namePlaceholder",
            )}
          />
        </h3>

        <GuardedButton
          onClick={deleteElem}
          className="flex h-8 w-8 flex-row items-center justify-center gap-1 rounded-md p-1 transition-transform hover:scale-105 active:scale-95"
          confirmMessage={t(
            "edit.templateTrainPath.timelineElement.deleteConfirm",
            {
              elementName:
                view.name ||
                t("edit.templateTrainPath.timelineElement.namePlaceholder"),
            },
          )}
          confirmButtonLabel={t(
            "edit.templateTrainPath.timelineElement.deleteConfirmButton",
          )}
          cancelButtonLabel={t(
            "edit.templateTrainPath.timelineElement.deleteCancelButton",
          )}
          confirmButtonColor="red"
        >
          <Trash2 size={20} />
        </GuardedButton>
      </header>
    </>
  );
}
