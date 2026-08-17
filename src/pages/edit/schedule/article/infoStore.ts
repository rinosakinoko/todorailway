import {
  DraftTrainPathWarning,
  TrainPathEditCommandForm,
} from "../../../../bindings/contracts";
import { Mutator } from "..";
import { ScheduleEditInfo } from "../..";
import { createInfoStore } from "../../utils";

type TrainPathEditInfo = {
  view: ScheduleEditInfo["view"]["trainPaths"];
  warningsMap: Map<number, DraftTrainPathWarning[]>;
};
type TrainPathEditMutatorGenerator = (
  index: number,
) => Mutator<TrainPathEditCommandForm>;

export const {
  useEditInfo: useTrainPathEditInfo,
  updateInfoStore: updateTrainPathEditInfoStore,
  initInfoStore: initTrainPathEditInfoStore,
} = createInfoStore<TrainPathEditInfo, TrainPathEditMutatorGenerator>();
