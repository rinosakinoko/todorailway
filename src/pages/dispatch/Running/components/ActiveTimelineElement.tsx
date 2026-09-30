import { useEffect, useMemo, useState } from "react";
import { DispatchMutation } from "../../../../backend/useToDoRailway";
import { ActivatedTimelineElementView } from "../../../../bindings/contracts";

import { nowISOString, secToHourMinSecString } from "../../../../utils/time";

import { t } from "i18next";
import { CircleCheck } from "lucide-react";
import { deriveTimerInfo } from "./deriveTimerInfo";
import { AnimatePresence, motion } from "framer-motion";
import { RunningView } from "../..";
import GuardedButton from "../../../../components/GuardedButton";

export function ActiveTimelineElement({
  view,
  tasks,
  mutation,
  mode,
}: {
  view: ActivatedTimelineElementView;
  tasks: RunningView["tasks"];
  mutation: DispatchMutation;
  mode: "segment" | "buffer";
}) {
  const tasksAllCompleted = useMemo(() => {
    return tasks
      .filter((t) => t.elementId === view.id)
      .every((t) => t.status.status === "completed");
  }, [tasks, view.id]);

  return (
    <AnimatePresence mode="wait">
      <motion.div
        className={`flex flex-col gap-4 rounded-lg border-2 bg-gray-800 p-4 drop-shadow-sm ${mode === "segment" ? "border-sky-500 drop-shadow-sky-500" : "border-gray-500 drop-shadow-gray-500"}`}
        initial={{ opacity: 0, y: -20 }}
        animate={{ opacity: 1, y: 0 }}
        exit={{ opacity: 0, y: 20 }}
        key={view.id}
      >
        <p
          className={`flex flex-row items-center justify-center gap-2 rounded-lg bg-gray-700 p-1 text-center text-xl font-bold ${mode === "segment" ? "" : "text-white/50"}`}
        >
          {mode === "buffer" && (
            <motion.span
              initial={{ opacity: 0, y: -20 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: 20 }}
              key={view.name}
            >
              <CircleCheck className="font-bold text-lime-500" size={30} />
            </motion.span>
          )}
          {view.name}
        </p>
        <div className="flex flex-row items-center justify-around">
          <p className="text-3xl">
            {mode === "segment" ? (
              <SegmentRestTimeDisplay view={view} />
            ) : (
              <BufferRestTimeDisplay view={view} />
            )}
          </p>
          {mode === "segment" && !tasksAllCompleted ? (
            <GuardedButton
              className="w-1/3 rounded-lg bg-sky-500/70 p-2 text-center font-bold transition-transform hover:scale-105 active:scale-90"
              confirmButtonColor="sky"
              onClick={() =>
                mutation.mutate({ kind: "progress", now: nowISOString() })
              }
              confirmMessage={t("dispatch.doneWithUncompletedTasksConfirm")}
              confirmButtonLabel={t("dispatch.done")}
              cancelButtonLabel={t("cancel")}
            >
              {t("dispatch.done")}
            </GuardedButton>
          ) : (
            <button
              onClick={() =>
                mutation.mutate({ kind: "progress", now: nowISOString() })
              }
              className="w-1/3 rounded-lg bg-sky-500/70 p-2 text-center font-bold transition-transform hover:scale-105 active:scale-90"
            >
              {t("dispatch.done")}
            </button>
          )}
        </div>
      </motion.div>
    </AnimatePresence>
  );
}

function SegmentRestTimeDisplay({
  view,
}: {
  view: ActivatedTimelineElementView;
}) {
  const [now, setNow] = useState(new Date());

  // setIntervalだと遅延が生じるので、requestAnimationFrameでほぼ正確に1秒ごと更新するようにする
  useEffect(() => {
    let animationFrameId: number;
    const updateTimer = () => {
      setNow(new Date());
      // 次の描画タイミングで再度呼び出す（ループさせる）
      animationFrameId = requestAnimationFrame(updateTimer);
    };

    // ループ開始
    animationFrameId = requestAnimationFrame(updateTimer);

    // クリーンアップ
    return () => cancelAnimationFrame(animationFrameId);
  }, []);

  //  秒が変わった時だけ計算が走るように useMemo で最適化
  const timeInfo = useMemo(() => {
    return deriveTimerInfo(view, now);
  }, [view, now.getSeconds()]); // 秒数(0〜59)が変わった時だけ実行

  if (timeInfo.delaySec > 0) {
    return (
      <span className="font-bold text-red-500">
        <span className="text-xl">{t("dispatch.delay")} </span>
        <span className="">{secToHourMinSecString(timeInfo.delaySec)}</span>
      </span>
    );
  }
  if (timeInfo.segRestSec > 0) {
    return (
      <span className="font-bold text-white">
        {secToHourMinSecString(timeInfo.segRestSec)}
      </span>
    );
  }

  return (
    <span className="inline-block text-center font-bold text-yellow-500">
      <span className="text-sm">
        {t("dispatch.inBuffer")}
        {"  "}
      </span>
      <br />
      <span>{secToHourMinSecString(timeInfo.bufRestSec)}</span>
    </span>
  );
}
function BufferRestTimeDisplay({
  view,
}: {
  view: ActivatedTimelineElementView;
}) {
  const [now, setNow] = useState(new Date());
  useEffect(() => {
    const timer = setInterval(() => {
      setNow(new Date());
    }, 1000);
    return () => clearInterval(timer);
  }, []);

  const timeInfo = deriveTimerInfo(view, now);

  if (timeInfo.delaySec > 0) {
    return (
      <span className="font-bold text-red-500">
        <span className="text-xl">
          {t("dispatch.delay")}
          {"  "}
        </span>
        <span className="">{secToHourMinSecString(timeInfo.delaySec)}</span>
      </span>
    );
  }

  return (
    <span className="font-bold text-white">
      <span className="text-xl text-white/70">
        {t("dispatch.takingBreak")}
        {"  "}
      </span>
      <span>{secToHourMinSecString(timeInfo.bufRestSec)}</span>
    </span>
  );
}
