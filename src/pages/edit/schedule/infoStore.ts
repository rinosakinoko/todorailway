import { Mutator } from ".";
import { ScheduleEditInfo } from "..";
import { ScheduleEditCommandForm } from "../../../bindings/contracts";
import { createInfoStore } from "../utils";

export const {
  useEditInfo: useScheduleEditInfo,
  setInfoStore: setScheduleEditInfoStore,
} = createInfoStore<ScheduleEditInfo, Mutator<ScheduleEditCommandForm>>();
