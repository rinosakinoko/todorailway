import { useEffect, useMemo, useState } from "react";
import { UtcString } from "../../../bindings/contracts";
import { AnimatePresence, motion } from "motion/react";

interface ProgressBarProps {
  segStartSec: UtcString; // セグメントの開始時刻（秒）
  segEndSec: UtcString; // セグメントの終了時刻（秒）
  segId: string; // セグメントのID
  done: boolean; // セグメントが完了しているかどうか
}

export function MobileProgressBar({
  segEndSec,
  segStartSec,
  segId,
  done,
}: ProgressBarProps) {
  const progress = useCurrentProgress(segStartSec, segEndSec);
  const clampedProgress = Math.min(Math.max(progress, 0), 100);

  const style = done
    ? { width: "90%" }
    : { width: `${20 + 65 * 0.01 * clampedProgress}%` };
  return (
    <div className="relative right-1/2 left-1/2 -ml-[50vw] h-7 w-screen overflow-hidden border border-gray-500 bg-gray-500/50 mask-[linear-gradient(to_right,transparent_0%,black_5%,black_95%,transparent_100%)] drop-shadow-sm drop-shadow-sky-500">
      <AnimatePresence mode="wait">
        <motion.div
          className="absolute bottom-[0.3rem] left-[12%] z-20 h-4 w-4 rounded-full bg-white"
          initial={{ opacity: 0, x: 30 }}
          animate={{ opacity: 1, x: 0 }}
          exit={{ opacity: 0, x: -30 }}
          key={segId + "-start"}
        />
        <motion.div
          className="absolute right-[12%] bottom-[0.3rem] z-20 h-4 w-4 rounded-full bg-white"
          initial={{ opacity: 0, x: 30 }}
          animate={{ opacity: 1, x: 0 }}
          exit={{ opacity: 0, x: -30 }}
          key={segId + "-end"}
        />
      </AnimatePresence>
      <div
        className="h-full rounded-r-full bg-sky-600 transition-all duration-300 ease-out"
        style={style}
      />
    </div>
  );
}

function useCurrentProgress(
  segStartSec: UtcString,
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

  //  秒が変わった時だけ計算が走るように useMemo で最適化
  const progress = useMemo(() => {
    const segStartTime = new Date(segStartSec);
    const segEndTime = new Date(segEndSec);

    const totalDuration = segEndTime.getTime() - segStartTime.getTime();
    const elapsedDuration = now.getTime() - segStartTime.getTime();
    const progressValue =
      totalDuration > 0 ? (elapsedDuration / totalDuration) * 100 : 100;
    return Math.min(Math.max(progressValue, 0), 100);
  }, [now.getSeconds()]); // 秒数(0〜59)が変わった時だけ実行

  return progress;
}
