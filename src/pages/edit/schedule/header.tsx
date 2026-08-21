import { t } from "i18next";
import { warningsIncludes } from ".";

import { InlineTextEditor } from "../components";
import { TriangleAlert } from "lucide-react";
import { useScheduleEditInfo } from "./infoStore";
import GlassCard from "../../../components/GlassCard";

export default function ScheduleHeader() {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const view = useScheduleEditInfo((i) => i.view);
  const warnings = useScheduleEditInfo((i) => i.warnings);

  return (
    <header>
      <GlassCard className="p-5" radius={20}>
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
      </GlassCard>
    </header>
  );
}
