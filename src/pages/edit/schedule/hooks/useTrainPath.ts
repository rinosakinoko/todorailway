import { useCallback, useState } from "react";
import { useScheduleEditInfo } from "../infoStore";
import { TrainPathEditCommandForm } from "../../../../bindings/contracts";
import { Mutator } from "..";

export function useTrainPath(pathId: string) {
  const view = useScheduleEditInfo((s) =>
    s.view.trainPaths.find(
      (p): p is Extract<typeof p, { kind: "trainPath" }> =>
        p.kind === "trainPath" && p.view.trainPathId === pathId,
    ),
  );

  const scheduleWarnings = useScheduleEditInfo((s) => s.warnings);

  const warnings = scheduleWarnings
    .filter(
      (w): w is Extract<typeof w, { kind: "trainPath" }> =>
        w.kind === "trainPath" && w.id === pathId,
    )
    .flatMap((w) => w.details);

  const hasWarning = useCallback(
    (kind: (typeof warnings)[number]["kind"]) => {
      return warnings.some((w) => w.kind === kind);
    },
    [warnings],
  );

  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const mutateTrainPath: Mutator<TrainPathEditCommandForm> = useCallback(
    async (command: TrainPathEditCommandForm) => {
      await mutateSchedule({ kind: "editTrainPath", id: pathId, command });
    },
    [mutateSchedule, pathId],
  );
  const deleteTrainPath = useCallback(async () => {
    await mutateSchedule({ kind: "removeTrainPath", id: pathId });
  }, [mutateSchedule, pathId]);

  const [isElemListOpen, setIsElemListOpen] = useState(false);
  const toggleElemListOpen = useCallback(() => {
    setIsElemListOpen((prev) => !prev);
  }, []);

  return {
    view,
    warnings,
    hasWarning,
    mutateTrainPath,
    deleteTrainPath,
    isElemListOpen,
    toggleElemListOpen,
  };
}
