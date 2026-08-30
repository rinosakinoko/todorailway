import {
  DraftTimelineElementWarning,
  TimelineElementEditCommandForm,
} from "../../../../../bindings/contracts";

import TimelineElementHeader from "./TimelineElementHeader";
import TimelineElementArticle from "./TimelineElementArticle";
import { TimelineElementProvider } from "./TimelineElementContext";
import { useTrainPath } from "./TrainPathOrSpaceTimeContext";
import { useMemo } from "react";

export default function TimelineElement({
  index,
  dragHandle,
  isFirst,
}: {
  index: number;
  dragHandle: React.ReactNode;
  isFirst?: boolean;
}) {
  const {
    warnings: pathWarnings,
    view: pathView,
    mutateTrainPath,
  } = useTrainPath();

  const warnings = useMemo(() => {
    const m: DraftTimelineElementWarning[] = [];
    for (const w of pathWarnings) {
      if (w.kind !== "timelineElement") continue;
      if (w.index !== index) continue;
      m.push(...w.details);
    }
    return m;
  }, [pathWarnings, index]);

  const view = useMemo(() => {
    return pathView.timelineElements[index];
  }, [pathView.timelineElements, index]);

  const mutateTimeElem = useMemo(() => {
    return async (command: TimelineElementEditCommandForm) => {
      await mutateTrainPath({
        kind: "editTimelineElement",
        index,
        command,
      });
    };
  }, [mutateTrainPath, index]);

  const deleteTimeElem = useMemo(() => {
    return async () => {
      await mutateTrainPath({
        kind: "removeTimelineElement",
        index,
      });
    };
  }, [mutateTrainPath, index]);

  if (!view) {
    return <></>;
  }

  return (
    <TimelineElementProvider
      view={view}
      warnings={warnings}
      mutateTimeElem={mutateTimeElem}
      deleteTimeElem={deleteTimeElem}
    >
      <section className="relative">
        {/* --- ドラッグハンドル --- */}
        <div className="absolute z-30 flex h-full flex-col items-center justify-center pl-1">
          {dragHandle}
        </div>
        {/* --- 路線図風のライン --- */}
        <div
          className={`absolute -bottom-8 left-10 z-10 w-5 rounded-b-full bg-cyan-400 ${isFirst ? "top-4 rounded-t-full" : "-top-2 rounded-t-full"}`}
        />
        <div className="absolute bottom-5.5 left-10 z-20 h-5 w-5 rounded-full border-4 border-cyan-400 bg-white" />
        {/* --- ここから下は、TimelineElementの中身 --- */}
        <div className="relative z-0 flex w-full flex-col gap-3 rounded-lg bg-white/60 p-5 pl-20">
          <TimelineElementHeader />
          <TimelineElementArticle />
        </div>
      </section>
    </TimelineElementProvider>
  );
}
