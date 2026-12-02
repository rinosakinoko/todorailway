import { UtcString } from "../../../../bindings/contracts";
import { AnimatePresence, motion } from "motion/react";
import { TrainType } from "../../../../bindings/type";
import { deriveTrainTypeColor } from "../../../../utils/trainTypes";
import { useNow } from "../../../../utils/time";
import "./progress-bar.css";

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
      className={`relative right-1/2 left-1/2 -ml-[50vw] h-7 w-screen bg-gray-500/60 mask-[linear-gradient(to_right,transparent_0%,black_5%,black_95%,transparent_100%)]`}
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

  return (
    <div
      className={`relative flex h-full w-7 flex-col items-center justify-end bg-mist-700/80`}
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
        className={`relative w-full rounded-t-full transition-all duration-300 ease-out ${deriveTrainTypeColor(trainType)}`}
        style={style}
      >
        <div
          className={`absolute -top-3 -left-4 isolate z-100 flex h-15 w-15 items-center justify-center rounded-full border-4 border-mist-600 bg-mist-800 p-3`}
        >
          <svg
            className="animate-pulse"
            width="100%"
            height="100%"
            viewBox="0 0 3544 3544"
            version="1.1"
            xmlns="http://www.w3.org/2000/svg"
          >
            <g transform="matrix(3.078352,0,0,2.626204,-3584.444674,-1700.75)">
              <path
                fill="currentColor"
                d="M1717.562,697.738C1722.153,686.955 1731.55,680.142 1741.832,680.142C1752.113,680.142 1761.51,686.955 1766.101,697.738C1856.419,909.847 2173.453,1654.397 2282.269,1909.948C2287.733,1922.781 2285.661,1938.261 2277.108,1948.516C2268.555,1958.771 2255.398,1961.549 2244.33,1955.436C2114.669,1883.822 1854.181,1739.952 1769.273,1693.057C1751.895,1683.458 1731.768,1683.458 1714.39,1693.057C1630.874,1739.183 1377.484,1879.133 1245.811,1951.858C1233.786,1958.499 1219.492,1955.482 1210.199,1944.34C1200.907,1933.199 1198.656,1916.379 1204.592,1902.438C1316.289,1640.12 1628.113,907.806 1717.562,697.738Z"
              />
            </g>
          </svg>
        </div>
      </div>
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
