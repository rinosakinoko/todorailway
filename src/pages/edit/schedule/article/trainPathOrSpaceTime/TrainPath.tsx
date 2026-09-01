import { useMemo } from "react";
import { ChevronRight } from "lucide-react";
import TrainPathHeader from "./TrainPathHeader";
import TrainPathArticle from "./TrainPathArticle";
import { AnimatePresence, motion } from "framer-motion";

export default function TrainPath({
  pathId,
  dragHandle,
  isOpen,
  toggleFoldState,
}: {
  pathId: string;
  dragHandle: React.ReactNode;
  isOpen: boolean;
  toggleFoldState: (pathId: string) => void;
}) {
  const toggleOpenBtn = useMemo(
    () => (
      <button
        onClick={() => toggleFoldState(pathId)}
        className="flex items-center gap-1"
      >
        <ChevronRight
          className={`transition-transform duration-200 ${isOpen ? "rotate-90" : ""}`}
        />
      </button>
    ),
    [isOpen, toggleFoldState, pathId],
  );

  return (
    <>
      <TrainPathHeader
        dragHandle={dragHandle}
        toggleOpenBtn={toggleOpenBtn}
        pathId={pathId}
      />
      {/*
      学習メモ：Framer Motionの <AnimatePresence> は、自身の子要素（<motion.div> など）がコンポーネントツリーから消える瞬間を検知して exit アニメーションを実行する
      */}
      <AnimatePresence>
        {isOpen && (
          <motion.div
            initial={{ opacity: 0, y: 20, height: 0 }}
            animate={{ opacity: 1, y: 0, height: "auto" }}
            exit={{ opacity: 0, y: 20, height: 0 }}
          >
            <TrainPathArticle pathId={pathId} />{" "}
          </motion.div>
        )}
      </AnimatePresence>
    </>
  );
}
