import React, { createContext, useContext, useMemo } from "react";
import {
  DraftTrainPathView,
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";
import { Mutator } from "../..";
import { TrainType } from "../../../../../bindings/type";
import { DeepReadonly } from "../../../../../utils/customUtilityTypes";

type TrainPathContextValue = DeepReadonly<{
  view: DraftTrainPathView;
  warnings: DraftTrainPathWarning[];
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  deleteTrainPath: () => void;
}>;

const TrainPathContext = createContext<TrainPathContextValue | null>(null);

export function TrainPathProvider({
  view,
  warnings,
  mutateTrainPath,
  deleteTrainPath,
  children,
}: React.PropsWithChildren<TrainPathContextValue>) {
  const value = useMemo(
    () => ({ view, warnings, mutateTrainPath, deleteTrainPath }),
    [view, warnings, mutateTrainPath, deleteTrainPath],
  );
  return (
    <TrainPathContext.Provider value={value}>
      {children}
    </TrainPathContext.Provider>
  );
}

export function useTrainPath() {
  const ctx = useContext(TrainPathContext);
  if (!ctx) {
    throw new Error("useTrainPath must be used within TrainPathProvider");
  }
  return ctx;
}

export function useTrainPathActions() {
  const { mutateTrainPath, deleteTrainPath } = useTrainPath();
  return useMemo(
    () => ({
      setName: (name: string) => mutateTrainPath({ kind: "setName", name }),
      setTrainType: (train_type: TrainType) =>
        mutateTrainPath({ kind: "setTrainType", train_type }),
      reorderTimelineElements: (from_index: number, to_index: number) =>
        mutateTrainPath({
          kind: "reorderTimelineElement",
          from_index,
          to_index,
        }),
      pushTimelineElement: () =>
        mutateTrainPath({ kind: "pushTimelineElement" }),
      delete: deleteTrainPath,
    }),
    [mutateTrainPath, deleteTrainPath],
  );
}

// 現状、SpaceTimeはネストが浅いので、TrainPathContextを使わずにpropsで渡しています。
