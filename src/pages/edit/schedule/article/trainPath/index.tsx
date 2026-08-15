import { Mutator, TrainPathOrSpaceTimeEditView } from "../..";
import {
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";

import { InlineTimeDeltaEditor } from "../../../components/inlineEditor";
import { OpenFoldState } from "../../../components/sortable";

import FoldableItems from "../../../components/foldable";
import TrainPathHeader from "./header";
import TrainPathArticle from "./article";

export default function TrainPathOrTimeSpace({
  view,
  mutateTrainPath,
  warnings,
  dragHandle,
  openFoldState,
}: {
  view: TrainPathOrSpaceTimeEditView;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  return (
    <>
      {view.kind === "trainPath" && (
        <TrainPath
          view={view.view}
          mutateTrainPath={mutateTrainPath}
          warnings={warnings}
          dragHandle={dragHandle}
          openFoldState={openFoldState}
        ></TrainPath>
      )}
      {view.kind === "spaceTime" && (
        <SpaceTime
          duration_sec={view.duration_sec}
          mutateTrainPath={mutateTrainPath}
          dragHandle={dragHandle}
        ></SpaceTime>
      )}
    </>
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
  openFoldState,
}: {
  view: TrainPathEditView;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  return (
    <section>
      <FoldableItems openFoldState={openFoldState}>
        {(btn) => [
          <TrainPathHeader
            dragHandle={dragHandle}
            toggleOpenBtn={btn}
            view={view}
            mutateTrainPath={mutateTrainPath}
          />,
          <TrainPathArticle
            mutateTrainPath={mutateTrainPath}
            warnings={warnings}
            view={view}
          />,
        ]}
      </FoldableItems>
    </section>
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
