import { t } from "i18next";
import { WarningMessage } from "../../components";
import { useTemplateTrainPathEditInfo } from "../infoStore";
import { TemplateTimelineElementList } from "./TemplateTimelineElementList";

export function TemplateTrainPathMain() {
  const view = useTemplateTrainPathEditInfo((s) => s.view);

  const warnings = useTemplateTrainPathEditInfo((s) => s.warnings);

  if (!view) {
    return <></>;
  }
  return (
    <section
      id="template-train-path-main"
      className="flex w-full flex-col gap-2"
    >
      <TemplateTimelineElementList />

      <WarningMessage
        message={t("edit.templateTrainPath.warning.invalidTotalDuration")}
        isVisible={warnings.some((w) => w.kind === "invalidTotalDuration")}
      />
      <WarningMessage
        message={t("edit.templateTrainPath.warning.emptyTrainPath")}
        isVisible={warnings.some((w) => w.kind === "emptyTrainPath")}
      />
    </section>
  );
}
