import { Mutator } from "../../../..";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  TimelineElementEditCommandForm,
} from "../../../../../../../bindings/contracts";

import TimelineElementHeader from "./header";
import TimelineElementArticle from "./article";

export default function TimelineElement({
  view,
  mutateTimeElem,
  warnings,
  dragHandle,
  isFirst,
}: {
  view: DraftTimelineElementView;
  mutateTimeElem: Mutator<TimelineElementEditCommandForm>;
  warnings: DraftTimelineElementWarning[];
  dragHandle: React.ReactNode;
  isFirst?: boolean;
}) {
  return (
    <section className="relative">
      <div className="absolute top-15 left-1 z-30">{dragHandle}</div>
      <div
        className={`absolute -bottom-8 left-10 z-10 w-5 rounded-b-full bg-cyan-400 ${isFirst ? "-top-10 rounded-t-full" : "-top-2 rounded-t-full"}`}
      />
      <div className="absolute bottom-4 left-10 z-20 h-5 w-5 rounded-full border-4 border-cyan-400 bg-white" />
      <div className="relative z-0 w-full rounded-xl bg-white p-5 pl-20 shadow-sm">
        <TimelineElementHeader view={view} mutateTimeElem={mutateTimeElem} />
        <TimelineElementArticle
          view={view}
          mutateTimeElem={mutateTimeElem}
          warnings={warnings}
        />
      </div>
    </section>
  );
}
