import { Mutator } from ".";
import { ScheduleEditInfo } from "..";
import {
  DraftTrainPathOrSpaceTimeView,
  ScheduleEditCommandForm,
} from "../../../bindings/contracts";
import { createInfoStore } from "../utils";

const {
  useEditInfo,
  updateInfoStore,
  initInfoStore,
  resetInfoStore,
  getInfoStoreState,
} = createInfoStore<ScheduleEditInfoWithId, Mutator<ScheduleEditCommandForm>>();

const enrichTrainPaths = (
  rawItems: DraftTrainPathOrSpaceTimeView[],
): DraftTrainPathOrSpaceTimeViewWithId[] => {
  return rawItems.map((newItem, newIdx) => {
    if (newItem.kind === "trainPath") {
      return {
        ...newItem,
        _frontId: newItem.view.trainPathId,
      };
    }

    const existingState = getInfoStoreState();

    let newWithFrontId = {
      ...newItem,
      _frontId: crypto.randomUUID(),
    };

    if (!existingState) return newWithFrontId;

    const prevItems = existingState.info.view.trainPaths;
    const prev = prevItems[newIdx];

    if (!prev) return newWithFrontId;
    if (prev.kind !== "spaceTime") return newWithFrontId;
    if (prev.duration_sec !== newItem.duration_sec) return newWithFrontId;

    return {
      ...newItem,
      _frontId: prev._frontId,
    };
  });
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
