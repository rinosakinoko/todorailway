import { t } from "i18next";
import { InlineDateTimeEditor, InlineTextEditor } from "../components";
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
        <div>
          <InlineDateTimeEditor
            defaultISODateTime={view.startTime}
            onConfirm={(newISODateTime) => {
              mutateSchedule({
                kind: "setStartTime",
                start_time: newISODateTime,
              });
            }}
          />
        </div>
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
}
