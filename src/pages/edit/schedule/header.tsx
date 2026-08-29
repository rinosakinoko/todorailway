import { t } from "i18next";
import {
  InlineDateTimeEditor,
  InlineTextEditor,
  WarningMessage,
} from "../components";
import { useScheduleEditInfo } from "./infoStore";
import GlassCard from "../../../components/GlassCard";
import { toLocalDateTimeString, withTimeZone } from "../../../utils/time";
import React from "react";

const ScheduleHeader = React.memo(() => {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const view = useScheduleEditInfo((i) => i.view);
  const warnings = useScheduleEditInfo((i) => i.warnings);
  return (
    <header>
      <GlassCard className="flex flex-col items-start gap-2 p-5" radius={20}>
        <h1>
          <InlineTextEditor
            onConfirm={(text) => {
              mutateSchedule({ kind: "setName", name: text });
            }}
            defaultValue={view.name || undefined}
            placeholder={t("edit.schedule.namePlaceholder")}
          />
        </h1>
        <WarningMessage
          isVisible={warnings.some((w) => w.kind === "notNamed")}
          message={t("edit.schedule.warning.notNamed")}
        />

        <p className="flex flex-row items-center justify-start gap-2">
          <span>{t("edit.schedule.startTime")}</span>
          <InlineDateTimeEditor
            defaultLocalISO={toLocalDateTimeString(view.startTime)}
            onConfirm={(newISODateTime) => {
              console.log(
                "newISODateTime",
                newISODateTime,
                withTimeZone(newISODateTime),
              );
              mutateSchedule({
                kind: "setStartTime",
                start_time: withTimeZone(newISODateTime),
              });
            }}
          />
        </p>
        <WarningMessage
          isVisible={warnings.some((w) => w.kind === "withoutStartTime")}
          message={t("edit.schedule.warning.withoutStartTime")}
        />
        <div>
          <InlineTextEditor
            onConfirm={(text) => {
              mutateSchedule({ kind: "setNote", note: text });
            }}
            defaultValue={view.note || undefined}
            placeholder={t("edit.schedule.notePlaceholder")}
          />
        </div>
      </GlassCard>
    </header>
  );
});

export default ScheduleHeader;
