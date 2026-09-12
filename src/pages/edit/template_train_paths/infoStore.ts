import { Mutator } from ".";
import { TemplateTrainPathEditInfo } from "..";
import { TemplateTrainPathEditCommandForm } from "../../../bindings/contracts";
import { createInfoStore } from "../utils";

export const {
  useEditInfo: useTemplateTrainPathEditInfo,
  updateInfoStore: updateTemplateTrainPathEditInfoStore,
  initInfoStore: initTemplateTrainPathEditInfoStore,
  resetInfoStore: resetTemplateTrainPathEditInfoStore,
  getInfoStoreState: getTemplateTrainPathEditInfoStoreState,
} = createInfoStore<
  TemplateTrainPathEditInfo,
  Mutator<TemplateTrainPathEditCommandForm>
>();
