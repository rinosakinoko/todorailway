import { useMemo } from "react";
import { OpenFoldState } from "../../../utils";
import { ChevronRight } from "lucide-react";
import TrainPathHeader from "./TrainPathHeader";
import TrainPathArticle from "./TrainPathArticle";

export default function TrainPath({
  dragHandle,
  openFoldState: { isOpen, toggleFoldState },
}: {
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  const toggleOpenBtn = useMemo(
    () => (
      <button onClick={toggleFoldState}>
        <ChevronRight
          className={`transition-transform duration-200 ${isOpen ? "rotate-90" : ""}`}
        />
      </button>
    ),
    [isOpen, toggleFoldState],
  );
  return (
    <>
      <TrainPathHeader dragHandle={dragHandle} toggleOpenBtn={toggleOpenBtn} />
      <div
        style={{
          transition: "max-height 0.2s ease-out, opacity 0.2s  ease-out",
          ...(isOpen ? {} : { maxHeight: 0, opacity: 0 }),
        }}
      >
        <TrainPathArticle />
      </div>
    </>
  );
}
