import { t } from "i18next";
import { TaskEditView, TaskMutation, warningsIncludes } from ".";
import { DraftTaskWarning } from "../../../bindings/contracts";

export default function Task({
  view,
  mutate,
  warnings,
}: {
  view: TaskEditView;
  mutate: TaskMutation;
  warnings: DraftTaskWarning[];
}) {
  return (
    <>
      <p>{view.title}</p>{" "}
      {warningsIncludes(warnings, "notTitled") && (
        <p>{t("edit.schedule.task.warning.notTitled")}</p>
      )}
      <input
        type="text"
        onBlur={(e) => {
          mutate({ kind: "setTitle", title: e.currentTarget.value });
        }}
      />
    </>
  );
}
