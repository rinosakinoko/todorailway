import { Mutator, TrainPathOrSpaceTimeEditView } from "../..";
import {
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";

import { InlineTimeDeltaEditor } from "../../../components/inlineEditor";
import { OpenFoldState } from "../../../utils";

import TrainPathHeader from "./header";
import TrainPathArticle from "./article";

import { useEffect, useMemo } from "react";
import { setTrainPathEditInfoStore } from "./infoStore";
import { useScheduleEditInfo } from "../../infoStore";

export default function TrainPathOrTimeSpace({
  itemIndex,
  dragHandle,
  openFoldState,
}: {
  itemIndex: number;
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  const { view, warnings, mutate } = deriveTrainPathInfoStore(itemIndex);

  useEffect(() => {
    setTrainPathEditInfoStore({ view, warnings }, mutate);
  }, [view, warnings, mutate]);

  return (
    <section className="glass p-5">
      {view.kind === "trainPath" && (
        <TrainPath
          dragHandle={dragHandle}
          openFoldState={openFoldState}
        ></TrainPath>
      )}
      {view.kind === "spaceTime" && (
        <SpaceTime dragHandle={dragHandle}></SpaceTime>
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

function deriveTrainPathInfoStore(index: number) {
  const [mutateSchedule, view, scheduleWarnings] = useScheduleEditInfo(
    (i, m) => [m, i.view.trainPaths[index], i.warnings],
  );
  const warnings = useMemo(() => {
    const m: DraftTrainPathWarning[] = [];
    for (const w of scheduleWarnings) {
      if (w.kind === "trainPath" && w.index === index) {
        m.push(...w.details);
      }
    }
    return m;
  }, [scheduleWarnings]);
  const mutate: Mutator<TrainPathEditCommandForm> = useMemo(() => {
    return async (command, option) => {
      await mutateSchedule(
        {
          kind: "editTrainPath",
          index: index,
          command,
        },
        option,
      );
    };
  }, [mutateSchedule, index]);

  return { view, warnings, mutate };
}
