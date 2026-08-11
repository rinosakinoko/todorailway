import { t } from "i18next";
import { Mutatior, TaskEditView, warningsIncludes } from ".";
import {
  DraftTaskWarning,
  TaskEditCommandForm,
} from "../../../bindings/contracts";
import { OpenFoldState } from "../utils/sortable";

export default function Task({
  view,
  mutateTask,
  warnings,
  dragHandle,
  openFoldState,
}: {
  view: TaskEditView;
  mutateTask: Mutatior<TaskEditCommandForm>;
  warnings: DraftTaskWarning[];
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  return (
    <>
      <p>{view.title}</p>
      {warningsIncludes(warnings, "notTitled") && (
        <p>{t("edit.schedule.task.warning.notTitled")}</p>
      )}
      <input
        type="text"
        onBlur={(e) => {
          mutateTask({ kind: "setTitle", title: e.currentTarget.value });
        }}
      />
    </>
  );
}
