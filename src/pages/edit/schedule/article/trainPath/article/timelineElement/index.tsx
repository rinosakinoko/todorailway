import { Mutator } from "../../../..";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  TimelineElementEditCommandForm,
} from "../../../../../../../bindings/contracts";

import { OpenFoldState } from "../../../../../utils/sortable";
import Foldable from "../../../../../components/foldable";
import TimelineElementHeader from "./header";
import TimelineElementArticle from "./article";

export default function TimelineElement({
  view,
  mutateTimeElem,
  warnings,
  dragHandle,
  openFoldState,
}: {
  view: DraftTimelineElementView;
  mutateTimeElem: Mutator<TimelineElementEditCommandForm>;
  warnings: DraftTimelineElementWarning[];
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  return (
    <section>
      <Foldable openFoldState={openFoldState}>
        {(btn) => [
          <TimelineElementHeader
            dragHandle={dragHandle}
            toggleOpenBtn={btn}
            view={view}
            mutateTimeElem={mutateTimeElem}
          />,
          <TimelineElementArticle
            view={view}
            mutateTimeElem={mutateTimeElem}
            warnings={warnings}
          />,
        ]}
      </Foldable>
    </section>
  );
}
