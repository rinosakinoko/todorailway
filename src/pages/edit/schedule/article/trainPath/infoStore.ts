import {
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";
import { Mutator } from "../..";
import { ScheduleEditInfo } from "../../..";
import { createInfoStore } from "../../../utils";

type TrainPathEditInfo = {
  view: ScheduleEditInfo["view"]["trainPaths"][number];
  warnings: DraftTrainPathWarning[];
};

export const {
  useEditInfo: useTrainPathEditInfo,
  setInfoStore: setTrainPathEditInfoStore,
} = createInfoStore<TrainPathEditInfo, Mutator<TrainPathEditCommandForm>>();
