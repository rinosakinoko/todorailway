import { useEffect, useMemo, useState } from "react";
import { UtcString } from "../../../../bindings/contracts";
import { AnimatePresence, motion } from "motion/react";
import { TrainType } from "../../../../bindings/type";
import { deriveTrainTypeColor } from "../../../../utils/trainTypes";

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

function useCurrentProgress(
  segStartedSec: UtcString,
  segEndSec: UtcString,
): number {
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

  const _nowSeconds = now.getSeconds();
  //  秒が変わった時だけ計算が走るように useMemo で最適化
  const progress = useMemo(() => {
    const _ = _nowSeconds; // 秒数(0〜59)が変わった時だけ実行されるようにするためのダミー変数
    const segStartedTime = new Date(segStartedSec);
    const segEndTime = new Date(segEndSec);

    const totalDuration = segEndTime.getTime() - segStartedTime.getTime();
    const elapsedDuration = now.getTime() - segStartedTime.getTime();
    const progressValue =
      totalDuration > 0 ? (elapsedDuration / totalDuration) * 100 : 100;
    return Math.min(Math.max(progressValue, 0), 100);
  }, [_nowSeconds, now, segStartedSec, segEndSec]); // 秒数(0〜59)が変わった時だけ実行

  return progress;
}
