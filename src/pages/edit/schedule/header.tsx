import { t } from "i18next";
import { warningsIncludes } from ".";

import { InlineTextEditor } from "../components";
import { TriangleAlert } from "lucide-react";
import { useScheduleEditInfo } from "./infoStore";

export default function ScheduleHeader() {
  const [mutateSchedule, view, warnings] = useScheduleEditInfo((i, m) => [
    m,
    i.view,
    i.warnings,
  ]);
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
    </header>
  );
}
