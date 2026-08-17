import { create } from "zustand";
import { EditSessionInfo, OperationInfo } from "../../bindings/contracts";

interface OperationInfoState {
  opInfo: OperationInfo | null;
  setState: (next: OperationInfo) => void;
}

const useOpInfoStore = create<OperationInfoState>()((set) => ({
  opInfo: null,
  setState: (next) => set({ opInfo: next }),
}));
export const setOpInfo = (next: OperationInfo) => {
  useOpInfoStore.getState().setState(next);
};

function useEditSessionInfoSelector<T>(
  selector: (opInfo: EditSessionInfo) => T,
): T {
  const opInfo = useOpInfoStore((state) => state.opInfo);
  if (opInfo?.sessionInfo.status === "edit") {
    return selector(opInfo.sessionInfo.details);
  }
  throw new Error("Edit session info not available");
}

export function useScheduleEditSessionInfo<T>(
  selector: (
    sessionInfo: Extract<EditSessionInfo, { editTarget: "schedule" }>,
  ) => T,
): T {
  const sessionInfo = useEditSessionInfoSelector((o) => o);
  if (sessionInfo.editTarget === "schedule") {
    return selector(sessionInfo);
  }
  throw new Error("Schedule edit session info not available");
}
export function useTemplateScheduleEditSessionInfo<T>(
  selector: (
    sessionInfo: Extract<EditSessionInfo, { editTarget: "templateSchedule" }>,
  ) => T,
): T {
  const sessionInfo = useEditSessionInfoSelector((o) => o);
  if (sessionInfo.editTarget === "templateSchedule") {
    return selector(sessionInfo);
  }
  throw new Error("Template schedule edit session info not available");
}
export function useTemplateTrainPathEditSessionInfo<T>(
  selector: (
    sessionInfo: Extract<EditSessionInfo, { editTarget: "templateTrainPath" }>,
  ) => T,
): T {
  const sessionInfo = useEditSessionInfoSelector((o) => o);
  if (sessionInfo.editTarget === "templateTrainPath") {
    return selector(sessionInfo);
  }
  throw new Error("Template train path edit session info not available");
}
