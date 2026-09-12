import { Mutator } from ".";
import { ScheduleEditInfo } from "..";
import { ScheduleEditCommandForm } from "../../../bindings/contracts";
import { createInfoStore } from "../utils";

export const {
  useEditInfo: useScheduleEditInfo,
  updateInfoStore: updateScheduleEditInfoStore,
  initInfoStore: initScheduleEditInfoStore,
  resetInfoStore: resetScheduleEditInfoStore,
  getInfoStoreState: getScheduleEditInfoStoreState,
} = createInfoStore<ScheduleEditInfo, Mutator<ScheduleEditCommandForm>>();
