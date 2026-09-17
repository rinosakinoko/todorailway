import { t } from "i18next";
import { OperationMutation } from "../../backend/useToDoRailway";

export function TemplateTrainPath({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  return (
    <>
      <button
        onClick={() => {
          mutation.mutate({
            kind: "editNewTemplateTrainPath",
            name: "New Template Train Path",
            train_type: "local",
          });
        }}
      >
        {t("mainMenu.editNewTemplateTrainPath")}
      </button>
    </>
  );
}
