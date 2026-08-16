import { t } from "i18next";
import { Mutator, warningsIncludes } from ".";
import { ScheduleEditView } from "..";
import { EditMutation } from "../../../backend/useToDoRailway";
import { ScheduleEditCommandForm } from "../../../bindings/contracts";
import { InlineTextEditor } from "../components";
import { TriangleAlert } from "lucide-react";

export default function ScheduleHeader({
  mutation,
  mutateSchedule,
  view,
  warnings,
}: {
  mutation: EditMutation;
  mutateSchedule: Mutator<ScheduleEditCommandForm>;
  view: ScheduleEditView["view"];
  warnings: ScheduleEditView["warnings"];
}) {
  return (
    <header>
      <div>
        <h1>
          編集中：
          <InlineTextEditor
            onConfirm={(text) => {
              mutateSchedule({ kind: "setName", name: text });
            }}
            defaultValue={view.name || undefined}
            placeholder={t("edit.schedule.namePlaceholder")}
          />
        </h1>
        {warningsIncludes(warnings, "notNamed") && (
          <p>
            <TriangleAlert className="mr-2 inline-block" />
            {t("edit.schedule.warning.notNamed")}
          </p>
        )}
      </div>
      <nav>
        <button
          onClick={() => {
            mutation.mutate({ kind: "close" });
          }}
        >
          {t("edit.schedule.close")}
        </button>
        <button
          disabled={!(warnings.length === 0)}
          onClick={() => {
            mutation.mutate({ kind: "finalize" });
          }}
        >
          {t("edit.schedule.finalize")}
        </button>
      </nav>
    </header>
  );
}
