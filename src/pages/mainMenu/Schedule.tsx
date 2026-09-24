import { t } from "i18next";
import {
  OperationMutation,
  useToDoRailway,
} from "../../backend/useToDoRailway";
import { nowISOString, withTimeZone } from "../../utils/time";
import { useDraftScheduleList, useScheduleList } from "../../backend";

import { useState } from "react";
import { InlineDateTimeEditor, InlineTextEditor } from "../edit/components";
import { Pencil, Plus, Trash2 } from "lucide-react";
import { UtcString } from "../../bindings/contracts";
import GuardedButton from "../../components/GuardedButton";
import { AnimatePresence, motion } from "motion/react";

export function Schedule({ mutation }: { mutation: OperationMutation }) {
  return (
    <>
      <article className="flex flex-col items-center justify-center gap-5 p-3">
        <h2 className="sr-only">{t("mainMenu.schedule.pageTitle")}</h2>

        <div className="flex max-w-150 flex-col items-center justify-center gap-3">
          <NewScheduleInput mutation={mutation} />
          <ScheduleListDisplay />
          <DraftScheduleListDisplay mutation={mutation} />
        </div>
      </article>
    </>
  );
}

function NewScheduleInput({ mutation }: { mutation: OperationMutation }) {
  const [newScheduleInfo, setNewScheduleInfo] = useState<{
    name: string | null;
    startTime: UtcString;
  }>({ name: null, startTime: nowISOString() });
  const [newNameIsValid, setNewNameIsValid] = useState(true);
  return (
    <div className="w-full rounded-lg border-2 border-gray-700 p-3">
      <div className="flex flex-row gap-2">
        <p className="flex flex-row gap-2">
          <span className="flex flex-col justify-center">
            <InlineTextEditor
              onConfirm={(name) =>
                setNewScheduleInfo({ ...newScheduleInfo, name })
              }
              placeholder={t("mainMenu.schedule.typeNewScheduleNameHere")}
              placeholderStyle="text-white/80"
              isError={!newNameIsValid}
            />
            {!newNameIsValid && (
              <span className="text-sm text-red-500">
                {t("mainMenu.schedule.newScheduleNameIsNullwarning")}
              </span>
            )}
            <span>
              {`${t("mainMenu.schedule.startTime")}: `}
              <InlineDateTimeEditor
                onConfirm={(startTime) =>
                  setNewScheduleInfo({
                    ...newScheduleInfo,
                    startTime: withTimeZone(startTime),
                  })
                }
                defaultLocalISO={newScheduleInfo.startTime}
              />
            </span>
          </span>
        </p>
        <div>
          <button
            onClick={() => {
              if (!newScheduleInfo.name || newScheduleInfo.name.trim() === "") {
                setNewNameIsValid(false);
                return;
              }
              setNewNameIsValid(true);

              mutation.mutate({
                kind: "editNewSchedule",
                start_time: newScheduleInfo.startTime,
                name: newScheduleInfo.name,
              });
            }}
            className="rounded-md bg-sky-500/50 p-1 transition-transform hover:scale-110 active:scale-95"
            color="sky"
          >
            <Plus size={20} className="text-white/80" />
          </button>
        </div>
      </div>
    </div>
  );
}

export function ScheduleListDisplay() {
  const { list } = useScheduleList();

  if (list === "loading") return <p>Loading...</p>;
  if (list === "error") return <p>Error loading schedule list.</p>;
  if (list.schedules.length === 0) return null;
  return (
    <section className="w-full rounded-lg border-2 border-gray-700 p-3">
      <h3 className="p-2 text-center text-sm font-bold text-white/50">
        {t("mainMenu.schedule.schedules")}
      </h3>
      <ul className="flex flex-col gap-2">
        <AnimatePresence>
          {list.schedules.map((s) => (
            <motion.li
              key={s.scheduleId}
              initial={{ opacity: 0, x: 10 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: 10 }}
            >
              <ScheduleListItem name={s.name} startTime={s.startTime} />
            </motion.li>
          ))}
        </AnimatePresence>
      </ul>
    </section>
  );
}

function DraftScheduleListDisplay({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  const { list, refetch } = useDraftScheduleList();
  const { mutTodorailwayDatabase: mutDB } = useToDoRailway();
  if (list === "loading") return <p>Loading...</p>;
  if (list === "error") return <p>Error loading draft schedule list.</p>;
  if (list.draftSchedules.length === 0) return null;
  return (
    <section className="w-full rounded-lg border-2 border-gray-700 p-3">
      <h3 className="p-2 text-center text-sm font-bold text-white/50">
        {t("mainMenu.schedule.draftSchedules")}
      </h3>
      <ul className="flex flex-col gap-2">
        <AnimatePresence>
          {list.draftSchedules.map((s) => (
            <motion.li
              key={s.draftScheduleId}
              initial={{ opacity: 0, x: 10 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: 10 }}
            >
              <ScheduleListItem
                name={s.name}
                startTime={s.startTime}
                deleteFn={async () => {
                  await mutDB.deleteDraftSchedule(s.draftScheduleId);
                  await refetch();
                }}
                editFn={() =>
                  mutation.mutate({
                    kind: "editDraftSchedule",
                    draft_id: s.draftScheduleId,
                  })
                }
              />
            </motion.li>
          ))}
        </AnimatePresence>
      </ul>
    </section>
  );
}

function ScheduleListItem({
  name,
  startTime,
  editFn,
  deleteFn,
}: {
  name: string;
  startTime: UtcString;
  editFn?: () => void;
  deleteFn?: () => void;
}) {
  return (
    <div className="flex min-w-80 flex-row items-center justify-between gap-3 rounded-sm bg-gray-700 p-2 text-white transition-transform">
      <p className="flex flex-row items-center justify-center gap-2">
        {name}-{startTime}
      </p>
      <div className="flex flex-row items-center justify-center gap-4">
        {editFn && (
          <GuardedButton
            className="rounded-lg bg-gray-600 p-2 transition-transform hover:scale-110 active:scale-95"
            confirmButtonColor="sky"
            onClick={editFn}
            confirmMessage={t("mainMenu.editConfirm")}
            cancelButtonLabel={t("cancel")}
            confirmButtonLabel={t("mainMenu.editConfirmButton")}
          >
            <Pencil size={20} className="text-white/50" />
          </GuardedButton>
        )}
        {deleteFn && (
          <GuardedButton
            className="rounded-lg bg-gray-600 p-2 transition-transform hover:scale-110 active:scale-95"
            confirmButtonColor="red"
            onClick={deleteFn}
            confirmMessage={t("mainMenu.deleteParmanentConfirm")}
            cancelButtonLabel={t("cancel")}
            confirmButtonLabel={t("delete")}
          >
            <Trash2 size={20} className="text-red-500" />
          </GuardedButton>
        )}
      </div>
    </div>
  );
}
