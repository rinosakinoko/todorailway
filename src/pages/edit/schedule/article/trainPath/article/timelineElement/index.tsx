import { Mutator } from "../../../..";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  TimelineElementEditCommandForm,
} from "../../../../../../../bindings/contracts";

import TimelineElementHeader from "./header";
import TimelineElementArticle from "./article";
import { TimelineElementProvider } from "./context";

export default function TimelineElement({
  view,
  warnings,
  mutateTimeElem,
  deleteTimeElem,
  dragHandle,
  isFirst,
}: {
  view: DraftTimelineElementView;
  warnings: DraftTimelineElementWarning[];
  mutateTimeElem: Mutator<TimelineElementEditCommandForm>;
  deleteTimeElem: () => void;
  dragHandle: React.ReactNode;
  isFirst?: boolean;
}) {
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
