import { t } from "i18next";
import {
  OperationMutation,
  useToDoRailway,
} from "../../backend/useToDoRailway";
import {
  nowISOString,
  to2DigitString,
  utcStringIntoLocalObj,
  withTimeZone,
} from "../../utils/time";
import { useDraftScheduleList, useScheduleList } from "../../backend";

import { useState } from "react";
import { InlineDateTimeEditor, InlineTextEditor } from "../edit/components";
import { Pencil, Trash2 } from "lucide-react";
import { UtcString } from "../../bindings/contracts";
import GuardedButton from "../../components/GuardedButton";
import { AnimatePresence, motion } from "motion/react";
import { PageWithDrawer } from "./PageWithDrawer";

export function Schedule({ mutation }: { mutation: OperationMutation }) {
  return (
    <PageWithDrawer
      drawerContent={}
      mainContent={(openDrawer) => <ScheduleListDisplay mutation={mutation} />}
    />
  );
}

function ScheduleListDisplay({ mutation }: { mutation: OperationMutation }) {
  const { list } = useScheduleList();
  const { list: draftList, refetch } = useDraftScheduleList();

  if (list === "loading" || draftList === "loading") return <p>Loading...</p>;
  if (list === "error" || draftList === "error")
    return <p>Error loading schedule list.</p>;

  return (
    <>
      <article className="flex flex-col items-center justify-center gap-5 p-3">
        <h2 className="sr-only">{t("mainMenu.schedule.pageTitle")}</h2>

        <div className="flex max-w-150 flex-col items-center justify-center gap-3"></div>
        <ul className="flex flex-col gap-2">
          <AnimatePresence>
            {list.schedules
              .sort(
                (a, b) =>
                  new Date(a.startTime).getTime() -
                  new Date(b.startTime).getTime(),
              )
              .map((s) => (
                <motion.li
                  key={s.scheduleId}
                  initial={{ opacity: 0, x: 10 }}
                  animate={{ opacity: 1, x: 0 }}
                  exit={{ opacity: 0, x: 10 }}
                ></motion.li>
              ))}
          </AnimatePresence>
        </ul>
      </article>
    </>
  );
}
