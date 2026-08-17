import { Mutator, TrainPathOrSpaceTimeEditView } from "../..";
import {
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";

import { InlineTimeDeltaEditor } from "../../../components/inlineEditor";
import { OpenFoldState } from "../../../utils";

import TrainPathHeader from "./header";
import TrainPathArticle from "./article";

import { useTrainPathEditInfo } from "../infoStore";

export default function TrainPathOrTimeSpace({
  itemIndex,
  dragHandle,
  openFoldState,
}: {
  itemIndex: number;
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  const [mutate, view, warnings] = useTrainPathEditInfo((i, m) => [
    m(itemIndex),
    i.view[itemIndex],
    i.warningsMap.get(itemIndex) ?? [],
  ]);

  return (
    <section className="glass p-5">
      {view.kind === "trainPath" && (
        <TrainPath
          view={view.view}
          mutateTrainPath={mutate}
          warnings={warnings}
          dragHandle={dragHandle}
          openFoldState={openFoldState}
        ></TrainPath>
      )}
      {view.kind === "spaceTime" && (
        <SpaceTime
          duration_sec={view.duration_sec}
          dragHandle={dragHandle}
          mutateTrainPath={mutate}
        ></SpaceTime>
      )}
    </section>
  );
}
type TrainPathEditView = Extract<
  TrainPathOrSpaceTimeEditView,
  { kind: "trainPath" }
>["view"];

function TrainPath({
  view,
  mutateTrainPath,
  warnings,
  dragHandle,
  openFoldState: { isOpen, toggleFoldState },
}: {
  view: TrainPathEditView;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  return (
    <>
      <TrainPathHeader
        dragHandle={dragHandle}
        toggleOpenBtn={<button onClick={toggleFoldState}>Toggle</button>}
        view={view}
        mutateTrainPath={mutateTrainPath}
      />

      {isOpen && (
        <TrainPathArticle
          mutateTrainPath={mutateTrainPath}
          warnings={warnings}
          view={view}
        />
      )}
    </>
  );
}

function SpaceTime({
  duration_sec,
  mutateTrainPath,
  dragHandle,
}: {
  duration_sec: number;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  dragHandle: React.ReactNode;
}) {
  return (
    <>
      {dragHandle}
      <InlineTimeDeltaEditor
        onConfirm={(sec) => {
          mutateTrainPath({ kind: "setSpaceTime", duration_sec: sec });
        }}
        defaultValueSec={duration_sec}
      />
    </>
  );
}
