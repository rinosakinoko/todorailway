import { create } from "zustand";
import { EditSessionInfo } from "../../bindings/contracts";

interface EditSessionInfoState {
  opInfo: EditSessionInfo | null;
  setState: (next: EditSessionInfo) => void;
}

const useOpInfoStore = create<EditSessionInfoState>()((set) => ({
  // index.tsxでsetOpInfoを呼び出すことで、非nullになるので初期値はnullで良い。
  opInfo: null,
  setState: (next) => set({ opInfo: next }),
}));

export const setEditSessionInfo = (next: EditSessionInfo) => {
  useOpInfoStore.getState().setState(next);
};

export function useScheduleEditSessionInfo<T>(
  selector: (
    sessionInfo: Extract<EditSessionInfo, { editTarget: "schedule" }>,
  ) => T,
): T {
  const sessionInfo = useOpInfoStore((state) => state.opInfo);
  if (sessionInfo?.editTarget === "schedule") {
    return selector(sessionInfo);
  }
  throw new Error(
    "useScheduleEditSessionInfo must be used within Schedule component",
  );
}
export function useTemplateScheduleEditSessionInfo<T>(
  selector: (
    sessionInfo: Extract<EditSessionInfo, { editTarget: "templateSchedule" }>,
  ) => T,
): T {
  const sessionInfo = useOpInfoStore((state) => state.opInfo);
  if (sessionInfo?.editTarget === "templateSchedule") {
    return selector(sessionInfo);
  }
  throw new Error(
    "useTemplateScheduleEditSessionInfo must be used within TemplateSchedule component",
  );
}
export function useTemplateTrainPathEditSessionInfo<T>(
  selector: (
    sessionInfo: Extract<EditSessionInfo, { editTarget: "templateTrainPath" }>,
  ) => T,
): T {
  const sessionInfo = useOpInfoStore((state) => state.opInfo);
  if (sessionInfo?.editTarget === "templateTrainPath") {
    return selector(sessionInfo);
  }
  throw new Error(
    "useTemplateTrainPathEditSessionInfo must be used within TemplateTrainPath component",
  );
}
