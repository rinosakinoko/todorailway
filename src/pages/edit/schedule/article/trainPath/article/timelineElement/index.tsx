import { Mutator } from "../../../..";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  TimelineElementEditCommandForm,
} from "../../../../../../../bindings/contracts";

import FoldableItems from "../../../../../components/foldable";
import TimelineElementHeader from "./header";
import TimelineElementArticle from "./article";

export default function TimelineElement({
  view,
  mutateTimeElem,
  warnings,
  dragHandle,
  forceClose = false,
}: {
  view: DraftTimelineElementView;
  mutateTimeElem: Mutator<TimelineElementEditCommandForm>;
  warnings: DraftTimelineElementWarning[];
  dragHandle: React.ReactNode;
  forceClose?: boolean;
}) {
  return (
    <section>
      <FoldableItems
        forceCloseAll={forceClose}
        items={view}
        getIdForFoldableItem={(v) => v.id}
      >
        {({ item, isOpen, toggleFoldState }) => {
          return (
            <>
              <TimelineElementHeader
                dragHandle={dragHandle}
                toggleOpenBtn={
                  <button onClick={toggleFoldState}>
                    {isOpen ? "▼" : "▶"}
                  </button>
                }
                view={view}
                mutateTimeElem={mutateTimeElem}
              />
              {isOpen && (
                <TimelineElementArticle
                  view={view}
                  mutateTimeElem={mutateTimeElem}
                  warnings={warnings}
                />
              )}
            </>
          );
        }}
      </FoldableItems>
    </section>
  );
}
