import { Mutator } from ".";
import { ScheduleEditInfo } from "..";
import {
  DraftTrainPathOrSpaceTimeView,
  ScheduleEditCommandForm,
} from "../../../bindings/contracts";
import { createInfoStore } from "../utils";

const enrichTrainPaths = (
  rawItems: DraftTrainPathOrSpaceTimeView[],
): DraftTrainPathOrSpaceTimeViewWithId[] => {
  return rawItems.map((item) => ({
    ...item,
    _frontId:
      item.kind === "trainPath" ? item.view.trainPathId : crypto.randomUUID(),
  }));
};
const enrichScheduleEditInfo = (
  rawInfo: ScheduleEditInfo,
): ScheduleEditInfoWithId => {
  return {
    ...rawInfo,
    view: {
      ...rawInfo.view,
      trainPaths: enrichTrainPaths(rawInfo.view.trainPaths),
    },
  };
};
const executeAfterEnrich = <
  T extends (enrichedInfo: ScheduleEditInfoWithId) => void,
>(
  info: ScheduleEditInfo,
  f: T,
) => {
  const enrichedInfo = enrichScheduleEditInfo(info);
  f(enrichedInfo);
};
const {
  useEditInfo,
  updateInfoStore,
  initInfoStore,
  resetInfoStore,
  getInfoStoreState,
} = createInfoStore<ScheduleEditInfoWithId, Mutator<ScheduleEditCommandForm>>();

const initScheduleEditInfoStore = (
  info: ScheduleEditInfo,
  mutate: Mutator<ScheduleEditCommandForm>,
) => {
  executeAfterEnrich(info, (enrichedInfo) => {
    initInfoStore(enrichedInfo, mutate);
  });
};
const updateScheduleEditInfoStore = (
  info: ScheduleEditInfo,
  mutate: Mutator<ScheduleEditCommandForm>,
) => {
  executeAfterEnrich(info, (enrichedInfo) => {
    updateInfoStore(enrichedInfo, mutate);
  });
};

export {
  useEditInfo as useScheduleEditInfo,
  updateScheduleEditInfoStore,
  initScheduleEditInfoStore,
  resetInfoStore as resetScheduleEditInfoStore,
  getInfoStoreState as getScheduleEditInfoStoreState,
};

export type ScheduleEditInfoWithId = Omit<ScheduleEditInfo, "view"> & {
  view: Omit<ScheduleEditInfo["view"], "trainPaths"> & {
    trainPaths: DraftTrainPathOrSpaceTimeViewWithId[];
  };
};
export type DraftTrainPathOrSpaceTimeViewWithId =
  DraftTrainPathOrSpaceTimeView & {
    _frontId: string;
  };
