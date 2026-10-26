import { t } from "i18next";
import { OperationMutation } from "../../../backend/useToDoRailway";

import { PageWithDrawer } from "../../../components/PageWithDrawer";
import { TemplateTrainPathListDisplay } from "./TemplateTrainPathListDisplay";
import { NewPathButton } from "./NewPathButton";

export function TemplateTrainPath({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  return (
    <PageWithDrawer>
      {(ctrls) => (
        <article className="flex h-full w-full flex-col items-center justify-center gap-8 p-8">
          <h2 className="sr-only">
            {t("mainMenu.templateTrainPaths.pageTitle")}
          </h2>

          <TemplateTrainPathListDisplay drawerControls={ctrls} />
          {ctrls.isOpen || <NewPathButton mutation={mutation} />}
        </article>
      )}
    </PageWithDrawer>
  );
}
