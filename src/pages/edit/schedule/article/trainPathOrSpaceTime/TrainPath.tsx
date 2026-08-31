import { useMemo } from "react";
import { ChevronRight } from "lucide-react";
import TrainPathHeader from "./TrainPathHeader";
import TrainPathArticle from "./TrainPathArticle";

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
      <div
        style={{
          transition: "max-height 0.2s ease-out, opacity 0.2s  ease-out",
          ...(isOpen ? {} : { maxHeight: 0, opacity: 0 }),
        }}
      >
        <TrainPathArticle pathId={pathId} />
      </div>
    </>
  );
}
