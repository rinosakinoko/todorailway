import {
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../../bindings/contracts";
import { Mutator } from "../..";
import { ScheduleEditInfo } from "../../..";
import { createInfoStore } from "../../../utils";
import { DeepReadonly } from "../../../../../utils/customUtilityTypes";

type TrainPathEditInfo = {
  view: DeepReadonly<ScheduleEditInfo["view"]["trainPaths"][number]>;
  warnings: DeepReadonly<DraftTrainPathWarning[]>;
};

export const {
  useEditInfo: useTrainPathEditInfo,
  updateInfoStore: updateTrainPathEditInfoStore,
  initInfoStore: initTrainPathEditInfoStore,
} = createInfoStore<TrainPathEditInfo, Mutator<TrainPathEditCommandForm>>();
