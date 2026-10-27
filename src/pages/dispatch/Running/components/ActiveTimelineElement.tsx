import { useEffect, useMemo, useState } from "react";
import { ActivatedTimelineElementView } from "../../../../bindings/contracts";

import {
  devideLocalDateTimeIntoStrings,
  secToHourMinSecString,
  to2DigitString,
  toLocalDateTimeString,
  useNow,
} from "../../../../utils/time";

import { t } from "i18next";
import { CircleCheck, Play } from "lucide-react";
import { deriveTimerInfo } from "./deriveTimerInfo";
import { AnimatePresence, motion } from "framer-motion";
import { RunningView } from "../..";

export function ActiveTimelineElement({
  view,
  tasks,
  mode,
}: {
  view: ActivatedTimelineElementView;
  tasks: RunningView["tasks"];
  mode: "segment" | "buffer";
}) {
  const tasksAllCompleted = useMemo(() => {
    return tasks
      .filter((t) => t.elementId === view.id)
      .every((t) => t.status.status === "completed");
  }, [tasks, view.id]);

  const segStart = devideLocalDateTimeIntoStrings(
    toLocalDateTimeString(view.segmentStart),
  );
  const bufStart = devideLocalDateTimeIntoStrings(
    toLocalDateTimeString(view.bufferStart),
  );

  const bufEnd = devideLocalDateTimeIntoStrings(
    toLocalDateTimeString(view.end),
  );
  return (
    <AnimatePresence mode="wait">
      <motion.div
        className={`flex flex-col gap-2 rounded-lg border-3 bg-black p-4 drop-shadow-sm ${mode === "segment" ? "border-sky-600 drop-shadow-sky-600" : "border-mist-600 drop-shadow-mist-600"}`}
        initial={{ opacity: 0, y: -20 }}
        animate={{ opacity: 1, y: 0 }}
        exit={{ opacity: 0, y: 20 }}
        key={view.id}
      >
        <p
          className={`line-clamp-1 flex flex-row items-center justify-center gap-2 overflow-hidden rounded-md bg-mist-800 p-1 text-left text-3xl font-bold text-ellipsis whitespace-nowrap ${mode === "segment" ? "" : "text-white/50"}`}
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
        <p className="flex flex-row items-center justify-center gap-2 text-center text-lg font-bold text-mist-400">
          {mode === "segment" ? (
            <>
              {segStart.hour}:{to2DigitString(Number(segStart.minute))}
              <Play size={14} />
              {bufStart.hour}:{to2DigitString(Number(bufStart.minute))}
            </>
          ) : (
            <>
              {bufStart.hour}:{to2DigitString(Number(bufStart.minute))}
              <Play size={14} />
              {bufEnd.hour}:{to2DigitString(Number(bufEnd.minute))}
            </>
          )}
        </p>
        <div className="flex flex-row items-center justify-center">
          <p>
            {mode === "segment" ? (
              <SegmentRestTimeDisplay view={view} />
            ) : (
              <BufferRestTimeDisplay view={view} />
            )}
          </p>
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
  const now = useNow();
  //  秒が変わった時だけ計算が走るように useMemo で最適化
  const timeInfo = useMemo(() => {
    return deriveTimerInfo(view, now);
  }, [view, now, now.getSeconds()]); // 秒数(0〜59)が変わった時だけ実行

  const displayInfo: RestTimeDisplayProps = {
    displaySec: 0,
    colorMode: "normal",
  };
  if (timeInfo.delaySec > 0) {
    displayInfo.displaySec = timeInfo.delaySec;
    displayInfo.colorMode = "delay";
    displayInfo.label = t("dispatch.delay");
  } else if (timeInfo.segRestSec > 0) {
    displayInfo.displaySec = timeInfo.segRestSec;
    displayInfo.colorMode = "normal";
  } else {
    displayInfo.displaySec = timeInfo.bufRestSec;
    displayInfo.colorMode = "inBuffer";
    displayInfo.label = t("dispatch.inBuffer");
  }

  return <RestTimeDisplay {...displayInfo} />;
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

  const displayInfo: RestTimeDisplayProps = {
    displaySec: timeInfo.bufRestSec,
    colorMode: "normal",
  };

  if (timeInfo.delaySec > 0) {
    displayInfo.displaySec = timeInfo.delaySec;
    displayInfo.colorMode = "delay";
    displayInfo.label = t("dispatch.delay");
  } else {
    displayInfo.displaySec = timeInfo.bufRestSec;
    displayInfo.colorMode = "normal";
    displayInfo.label = t("dispatch.takingBreak");
  }

  return <RestTimeDisplay {...displayInfo} />;
}
type RestTimeDisplayProps = {
  displaySec: number;
  label?: string;
  colorMode: "normal" | "inBuffer" | "delay";
};
function RestTimeDisplay({
  displaySec,
  label,
  colorMode,
}: RestTimeDisplayProps) {
  let colorStyle = "";
  switch (colorMode) {
    case "normal":
      colorStyle = "text-white";
      break;
    case "inBuffer":
      colorStyle = "text-yellow-500";
      break;
    case "delay":
      colorStyle = "text-red-500";
      break;
  }
  return (
    <span
      className={`inline-flex flex-row items-end justify-center gap-2 font-bold ${colorStyle}`}
    >
      {label && <span className="text-base">{label} </span>}
      <span className="text-5xl">{secToHourMinSecString(displaySec)}</span>
    </span>
  );
}
