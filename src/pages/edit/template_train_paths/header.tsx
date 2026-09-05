import { t } from "i18next";
import { InlineTextEditor, InlineTrainTypeEditor } from "../components";
import { useTemplateTrainPathEditInfo } from "./infoStore";
import { TriangleAlert } from "lucide-react";

export function TemplateTrainPathHeader() {
  const view = useTemplateTrainPathEditInfo((s) => s.view);
  const warningsCount = useTemplateTrainPathEditInfo((s) => s.warnings.length);
  const mutate = useTemplateTrainPathEditInfo((_, m) => m);

  if (!view) {
    return <></>;
  }
  return (
    <>
      <header className="flex max-w-full flex-row items-center justify-between gap-2">
        <h2 className="flex flex-row items-center justify-start gap-2">
          <InlineTrainTypeEditor
            exclude={["extra"]}
            defaultTrainType={view.trainType ?? undefined}
            onConfirm={(t) => {
              mutate({ kind: "setTrainType", train_type: t });
            }}
          />

          <InlineTextEditor
            defaultValue={view.name ?? undefined}
            onConfirm={(text) => {
              mutate({ kind: "setName", name: text });
            }}
            className="overflow-hidden text-ellipsis"
            placeholder={t("edit.schedule.trainPath.namePlaceholder")}
          />
          {warningsCount > 0 && (
            <span className="text-sm text-red-700">
              <TriangleAlert size={20} />
            </span>
          )}
        </h2>
      </header>
    </>
  );
}
