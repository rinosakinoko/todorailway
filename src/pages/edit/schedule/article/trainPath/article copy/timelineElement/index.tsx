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
  shouldOpen = false,
  toggleOpen,
}: {
  view: DraftTimelineElementView;
  mutateTimeElem: Mutator<TimelineElementEditCommandForm>;
  warnings: DraftTimelineElementWarning[];
  dragHandle: React.ReactNode;
  toggleOpen: () => void;
  shouldOpen?: boolean;
}) {
  return (
    <section>
      <TimelineElementHeader
        dragHandle={dragHandle}
        toggleOpenBtn={
          <button onClick={toggleOpen}>{shouldOpen ? "▼" : "▶"}</button>
        }
        view={view}
        mutateTimeElem={mutateTimeElem}
      />
      {shouldOpen && (
        <TimelineElementArticle
          view={view}
          mutateTimeElem={mutateTimeElem}
          warnings={warnings}
        />
      )}
    </section>
  );
}
