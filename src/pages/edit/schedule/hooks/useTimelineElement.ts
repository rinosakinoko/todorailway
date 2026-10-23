import { useTrainPath } from "./useTrainPath";
import { useCallback } from "react";
import { TimelineElementEditCommandForm } from "../../../../bindings/contracts";
import { Mutator } from "..";

export function useTimelineElement(pathId: string, elemId: string) {
  const path = useTrainPath(pathId);

  const view =
    path.view?.kind === "trainPath"
      ? path.view.view.timelineElements.find((e) => e.id === elemId)
      : undefined;

  const warnings = path.warnings
    .filter(
      (w): w is Extract<typeof w, { kind: "timelineElement" }> =>
        w.kind === "timelineElement" && w.id === elemId,
    )
    .flatMap((w) => w.details);

  const hasWarning = useCallback(
    (kind: (typeof warnings)[number]["kind"]) => {
      return warnings.some((w) => w.kind === kind);
    },
    [warnings],
  );

  const mutateTimelineElement: Mutator<TimelineElementEditCommandForm> =
    useCallback(
      async (command: TimelineElementEditCommandForm) => {
        await path.mutateTrainPath({
          kind: "editTimelineElement",
          id: elemId,
          command,
        });
      },
      [path, elemId],
    );

  const deleteTimelineElement = useCallback(async () => {
    await path.mutateTrainPath({ kind: "removeTimelineElement", id: elemId });
  }, [path, elemId]);

  return {
    view,
    warnings,
    hasWarning,
    mutateTimelineElement,
    deleteTimelineElement,
  };
}
