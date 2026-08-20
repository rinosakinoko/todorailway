import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  TimelineElementEditCommandForm,
} from "../../../../../../../bindings/contracts";

import TimelineElementHeader from "./header";
import TimelineElementArticle from "./article";
import { TimelineElementProvider } from "./context";
import { useTrainPath } from "../../context";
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
  }, [pathWarnings]);
  const view = useMemo(() => {
    return pathView.timelineElements[index];
  }, [pathView, index]);
  const mutateTimeElem = useMemo(() => {
    return async (command: TimelineElementEditCommandForm) => {
      await mutateTrainPath({
        kind: "editTimelineElement",
        index,
        command,
      });
    };
  }, [pathView, index]);
  const deleteTimeElem = useMemo(() => {
    return async () => {
      await mutateTrainPath({
        kind: "removeTimelineElement",
        index,
      });
    };
  }, [pathView, index]);

  return (
    <TimelineElementProvider
      view={view}
      warnings={warnings}
      mutateTimeElem={mutateTimeElem}
      deleteTimeElem={deleteTimeElem}
    >
      <section className="relative">
        <div className="absolute top-15 left-1 z-30">{dragHandle}</div>
        <div
          className={`absolute -bottom-8 left-10 z-10 w-5 rounded-b-full bg-cyan-400 ${isFirst ? "-top-10 rounded-t-full" : "-top-2 rounded-t-full"}`}
        />
        <div className="absolute bottom-4 left-10 z-20 h-5 w-5 rounded-full border-4 border-cyan-400 bg-white" />
        <div className="glass relative z-0 w-full rounded-xl p-5 pl-20 shadow-sm">
          <TimelineElementHeader />
          <TimelineElementArticle />
        </div>
      </section>
    </TimelineElementProvider>
  );
}
export function TimelineElementOverlay({
  view,
  isFirst,
}: {
  view: DraftTimelineElementView;
  isFirst?: boolean;
}) {
  return (
    <TimelineElementProvider
      view={view}
      warnings={[]}
      mutateTimeElem={null as any}
      deleteTimeElem={null as any}
    >
      <section
        className="relative"
        style={{ pointerEvents: "none", opacity: 0.5 }}
      >
        <div className="absolute top-15 left-1 z-30">{<></>}</div>
        <div
          className={`absolute -bottom-8 left-10 z-10 w-5 rounded-b-full bg-cyan-400 ${isFirst ? "-top-10 rounded-t-full" : "-top-2 rounded-t-full"}`}
        />
        <div className="absolute bottom-4 left-10 z-20 h-5 w-5 rounded-full border-4 border-cyan-400 bg-white" />
        <div className="glass relative z-0 w-full rounded-xl p-5 pl-20 shadow-sm">
          <TimelineElementHeader />
          <TimelineElementArticle />
        </div>
      </section>
    </TimelineElementProvider>
  );
}
