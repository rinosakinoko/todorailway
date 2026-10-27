import { UtcString } from "../../../../bindings/contracts";
import { AnimatePresence, motion } from "motion/react";
import { TrainType } from "../../../../bindings/type";
import { deriveTrainTypeColor } from "../../../../utils/trainTypes";
import { useNow } from "../../../../utils/time";

interface ProgressBarProps {
  segStartedSec: UtcString; // セグメントの開始時刻（秒）
  segEndSec: UtcString; // セグメントの終了時刻（秒）
  segId: string; // セグメントのID
  done: boolean; // セグメントが完了しているかどうか
  trainType: TrainType;
}

export function MobileProgressBar({
  segEndSec,
  segStartedSec,
  segId,
  done,
  trainType,
}: ProgressBarProps) {
  const progress = useCurrentProgress(segStartedSec, segEndSec);
  const clampedProgress = Math.min(Math.max(progress, 0), 100);

  const style = done
    ? { width: "90%" }
    : { width: `${20 + 65 * 0.01 * clampedProgress}%` };
  return (
    <div
      className={`relative right-1/2 left-1/2 -ml-[50vw] h-7 w-screen overflow-hidden bg-gray-500/60 mask-[linear-gradient(to_right,transparent_0%,black_5%,black_95%,transparent_100%)]`}
    >
      <AnimatePresence mode="wait">
        <motion.div
          className="absolute inset-0"
          initial={{ opacity: 0, x: 30 }}
          animate={{ opacity: 1, x: 0 }}
          exit={{ opacity: 0, x: -30 }}
          key={`${segId}`}
        >
          <div className="absolute bottom-[0.3rem] left-[12%] z-20 h-4 w-4 rounded-full bg-white" />
          <div className="absolute right-[12%] bottom-[0.3rem] z-20 h-4 w-4 rounded-full bg-white" />
        </motion.div>
      </AnimatePresence>
      <div
        className={`h-full rounded-r-full transition-all duration-300 ease-out ${deriveTrainTypeColor(trainType)}`}
        style={style}
      />
    </div>
  );
}
export function DesktopProgressBar({
  segEndSec,
  segStartedSec,
  segId,
  done,
  trainType,
}: ProgressBarProps) {
  const progress = useCurrentProgress(segStartedSec, segEndSec);
  const clampedProgress = Math.min(Math.max(progress, 0), 100);

  const style = done
    ? { height: "90%" }
    : { height: `${20 + 65 * 0.01 * clampedProgress}%` };

  console.log(
    "progress",
    progress,
    "clampedProgress",
    clampedProgress,
    "style",
    style,
  );
  return (
    <div
      className={`relative flex h-full w-7 flex-col items-center justify-end overflow-hidden bg-mist-700/80 mask-[linear-gradient(to_bottom,transparent_0%,black_5%,black_95%,transparent_100%)]`}
    >
      <AnimatePresence mode="wait">
        <motion.div
          className="absolute inset-0"
          initial={{ opacity: 0, y: -60 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 60 }}
          key={`${segId}`}
        >
          <div className="absolute top-[12%] left-1 z-20 h-5 w-5 rounded-full bg-white" />
          <div className="absolute bottom-[16%] left-1 z-20 h-5 w-5 rounded-full bg-white" />
        </motion.div>
      </AnimatePresence>
      <div
        className={`w-full rounded-t-full transition-all duration-300 ease-out ${deriveTrainTypeColor(trainType)}`}
        style={style}
      />
    </div>
  );
}

function useCurrentProgress(segStartedSec: UtcString, segEndSec: UtcString) {
  const now = useNow();

  const segStartedTime = new Date(segStartedSec);
  const segEndTime = new Date(segEndSec);

  const totalDuration = segEndTime.getTime() - segStartedTime.getTime();
  const elapsedDuration = now.getTime() - segStartedTime.getTime();

  const progressValue =
    totalDuration > 0 ? (elapsedDuration / totalDuration) * 100 : 100;
  const progress = Math.min(Math.max(progressValue, 0), 100);

  return progress;
}
