import { t } from "i18next";
import { OperationMutation } from "../../backend/useToDoRailway";
import { useScheduleList } from "../../backend";
import { AnimatePresence, motion } from "motion/react";
import { UtcString } from "../../bindings/contracts";
import GuardedButton from "../../components/GuardedButton";
import { TrainFront } from "lucide-react";
import { to2DigitString, utcStringIntoLocalObj } from "../../utils/time";

export function Home({ mutation }: { mutation: OperationMutation }) {
  return (
    <article className="flex flex-col items-center justify-center gap-5 p-3">
      <h2 className="sr-only">{t("mainMenu.home.pageTitle")}</h2>

      <div className="flex max-w-150 flex-col items-center justify-center gap-3">
        <ScheduleListDisplay mutation={mutation} />
      </div>
    </article>
  );
}
export function ScheduleListDisplay({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  const { list } = useScheduleList();

  if (list === "loading") return <p>Loading...</p>;
  if (list === "error") return <p>Error loading schedule list.</p>;
  if (list.schedules.length === 0)
    return (
      <section className="w-full rounded-lg border-2 border-gray-700 p-3">
        <h3 className="p-2 text-center text-sm font-bold text-white/50">
          {t("mainMenu.home.schedule")}
        </h3>
        <p className="text-center text-sm text-white/50">
          {t("mainMenu.home.noSchedules")}
        </p>
        <p className="text-center text-sm text-white/50">
          {t("mainMenu.home.tryToCreateNewSchedule")}
        </p>
      </section>
    );
  return (
    <section className="w-full rounded-lg border-2 border-gray-700 p-3">
      <h3 className="p-2 text-center text-sm font-bold text-white/50">
        {t("mainMenu.home.schedule")}
      </h3>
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
              >
                <ScheduleListItem
                  name={s.name}
                  startTime={s.startTime}
                  dispatchFn={() =>
                    mutation.mutate({
                      kind: "initDispatchSession",
                      schedule_id: s.scheduleId,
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
  dispatchFn,
}: {
  name: string;
  startTime: UtcString;
  dispatchFn: () => void;
}) {
  const isPast = new Date().getTime() - new Date(startTime).getTime() > 0;
  return (
    <div className="flex min-w-80 flex-row items-center justify-between gap-3 rounded-sm bg-gray-700 p-2 text-white transition-transform">
      <p className="flex w-full flex-row items-center justify-between gap-2 p-1">
        <span>{name}</span>
        <span>
          {utcStringIntoLocalObj(startTime).hour}:
          {to2DigitString(utcStringIntoLocalObj(startTime).minute)}
        </span>
      </p>
      <div className="flex flex-row items-center justify-center gap-4">
        <GuardedButton
          className="rounded-lg bg-gray-600 p-2 transition-transform hover:scale-110 active:scale-95"
          confirmButtonColor="sky"
          onClick={dispatchFn}
          confirmMessage={t("mainMenu.home.dispatchConfilm")}
          cancelButtonLabel={t("cancel")}
          confirmButtonLabel={t("mainMenu.home.dispatchConfirmButton")}
        >
          <TrainFront
            size={20}
            className={isPast ? "text-sky-500" : "text-white/50"}
          />
        </GuardedButton>
      </div>
    </div>
  );
}
