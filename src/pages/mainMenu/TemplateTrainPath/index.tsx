import { t } from "i18next";
import { OperationMutation } from "../../../backend/useToDoRailway";

import { PageWithDrawer } from "../../../components/PageWithDrawer";
import { TemplateTrainPathListDisplay } from "./TemplateTrainPathListDisplay";
import { NewPathButton } from "./NewPathButton";
import {
  useDraftTemplateTrainPathList,
  useTemplateTrainPathList,
} from "../../../backend";

export function TemplateTrainPath({
  mutation,
}: {
  mutation: OperationMutation;
}) {
  const { item: pathList, refetch: refetchPath } = useTemplateTrainPathList();
  const { item: draftList, refetch: refetchDraft } =
    useDraftTemplateTrainPathList();
  const refetch = async () => {
    await refetchPath();
    await refetchDraft();
  };

  if (pathList === "loading" || draftList === "loading")
    return <p>Loading...</p>;
  if (pathList === "error" || draftList === "error")
    return <p>Error loading schedule list.</p>;
  return (
    <PageWithDrawer>
      {(ctrls) => (
        <article className="flex h-full w-full flex-col items-center justify-center gap-8 p-8">
          <h2 className="sr-only">
            {t("mainMenu.templateTrainPaths.pageTitle")}
          </h2>

          <TemplateTrainPathListDisplay
            drawerControls={ctrls}
            pathList={pathList}
            draftList={draftList}
            refetch={refetch}
          />
          {ctrls.isOpen || (
            <NewPathButton
              mutation={mutation}
              isEmpty={
                [
                  ...pathList.templateTrainPaths,
                  ...draftList.draftTemplateTrainPaths,
                ].length === 0
              }
            />
          )}
        </article>
      )}
    </PageWithDrawer>
  );
}
