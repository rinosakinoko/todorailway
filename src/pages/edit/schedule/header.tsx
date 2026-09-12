import { t } from "i18next";
import { InlineDateTimeEditor, InlineTextEditor } from "../components";
import { useScheduleEditInfo } from "./infoStore";

import { toLocalDateTimeString, withTimeZone } from "../../../utils/time";
import React from "react";

const ScheduleHeader = React.memo(() => {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const view = useScheduleEditInfo((i) => i.view);

  return (
    <header className="flex flex-col items-start gap-2 rounded-xl border-2 border-gray-600 p-5">
      <h1>
        <InlineTextEditor
          onConfirm={(text) => {
            mutateSchedule({ kind: "setName", name: text });
          }}
          defaultValue={view.name || undefined}
          placeholder={t("edit.schedule.namePlaceholder")}
        />
      </h1>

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
    </header>
  );
});

export default ScheduleHeader;
