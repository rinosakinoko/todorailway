import { useScheduleEditInfo } from "../../infoStore";
import { useCallback } from "react";
import {
  DraftScheduleWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";
import { DeepReadonly } from "../../../../../utils/customUtilityTypes";
import { Mutator } from "../..";

export function useTrainPath(pathId: string) {
  const view = useScheduleEditInfo((s) =>
    s.view.trainPaths.find(
      (p): p is Extract<typeof p, { kind: "trainPath" }> =>
        p.kind === "trainPath" && p.view.trainPathId === pathId,
    ),
  );
  const warningsFilter = useCallback(
    (
      w: DeepReadonly<DraftScheduleWarning>,
    ): w is Extract<typeof w, { kind: "trainPath" }> =>
      w.kind === "trainPath" && w.id === pathId,
    [pathId],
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

  return {
    view,
    warningsFilter,
    mutateTrainPath,
    deleteTrainPath,
  };
}

export function useSpaceTime(idKey: string) {
  const view = useScheduleEditInfo((s) =>
    s.view.trainPaths.find(
      (p): p is Extract<typeof p, { kind: "spaceTime" }> =>
        p.kind === "spaceTime" && p.id_key === idKey,
    ),
  );

  // behindPathIdの算出 --->
  const paths = useScheduleEditInfo((s) => s.view.trainPaths);
  const spaceTimeIndex = paths.findIndex(
    (p) => p.kind === "spaceTime" && p.id_key === idKey,
  );
  const behindPathId = paths
    .values()
    .drop(spaceTimeIndex)
    // find は 最初に見つかった要素を返す仕様を利用
    .find((p) => p.kind === "trainPath")?.view.trainPathId;
  // behindPathIdの算出 <---

  const warningsFilter = useCallback(
    (
      w: DeepReadonly<DraftScheduleWarning>,
    ): w is Extract<typeof w, { kind: "invalidSpaceTime" }> => {
      if (!behindPathId) return false;
      return w.kind === "invalidSpaceTime" && w.behind_path_id === behindPathId;
    },
    [behindPathId],
  );

  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const setSpaceTimeDuration = useCallback(
    async (duration_sec: number) => {
      await mutateSchedule({
        kind: "setSpaceTimeDuration",
        id_key: idKey,
        duration_sec,
      });
    },
    [mutateSchedule, idKey],
  );
  const deleteSpaceTime = useCallback(async () => {
    await mutateSchedule({ kind: "removeSpaceTime", id_key: idKey });
  }, [mutateSchedule, idKey]);

  return {
    view,
    warningsFilter,
    setSpaceTimeDuration,
    deleteSpaceTime,
  };
}
