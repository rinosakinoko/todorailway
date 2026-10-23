import { useCallback } from "react";
import { Mutator } from ".";
import { TemplateTimelineElementEditCommandForm } from "../../../bindings/contracts";
import { useTemplateTrainPathEditInfo } from "./infoStore";

export function useTemplateTimelineElement(elemIdKey: string) {
  const pathView = useTemplateTrainPathEditInfo((i) => i.view);
  const pathWarnings = useTemplateTrainPathEditInfo((i) => i.warnings);
  const pathMutate = useTemplateTrainPathEditInfo((_, m) => m);

  const view = pathView?.timelineElements.find((e) => e.idKey === elemIdKey);

  const warnings = pathWarnings
    .filter(
      (w): w is Extract<typeof w, { kind: "timelineElement" }> =>
        w.kind === "timelineElement" && w.id_key === elemIdKey,
    )
    .flatMap((w) => w.details);

  const hasWarning = useCallback(
    (kind: (typeof warnings)[number]["kind"]) => {
      return warnings.some((w) => w.kind === kind);
    },
    [warnings],
  );

  const mutateTimelineElement: Mutator<
    TemplateTimelineElementEditCommandForm
  > = async (command: TemplateTimelineElementEditCommandForm) => {
    return await pathMutate({
      kind: "editTimelineElement",
      id_key: elemIdKey,
      command,
    });
  };
  const deleteTimelineElement = async () => {
    return await pathMutate({
      kind: "removeTimelineElement",
      id_key: elemIdKey,
    });
  };

  return {
    view,
    warnings,
    mutateTimelineElement,
    hasWarning,
    deleteTimelineElement,
  };
}
