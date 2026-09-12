import { t } from "i18next";
import WithTip from "../../../components/WithTip";
import GuardedButton from "../../../components/GuardedButton";
import { ArrowLeft, Rocket } from "lucide-react";
import { toastSuccess } from "../../../utils/toast";

export function EditNavBar({
  finalizeDisabled,
  close,
  finalize,
}: {
  finalizeDisabled: boolean;
  close: () => void;
  finalize: () => Promise<void>;
}) {
  return (
    <nav className="[padding-bottom: env(safe-area-inset-bottom)] fixed bottom-0 z-100 w-full rounded-lg px-5 py-3">
      <div className="flex flex-row items-center justify-around gap-5 rounded-lg border-2 border-gray-600 p-2 backdrop-blur-md">
        <WithTip description={t("edit.close")}>
          <GuardedButton
            onClick={close}
            confirmMessage={
              <span className="text-center">
                {t("edit.closeConfirm")}
                <br />
                {t("canBeResumed")}
              </span>
            }
            confirmButtonLabel={t("yes")}
            cancelButtonLabel={t("cancel")}
            confirmButtonColor="sky"
          >
            <ArrowLeft />
          </GuardedButton>
        </WithTip>
        <WithTip description={t("edit.finalize")}>
          <GuardedButton
            disabled={finalizeDisabled}
            onClick={async () => {
              try {
                await finalize();
                toastSuccess("");
              } catch (error) {
                toastSuccess("Error : " + String(error));
              }
            }}
            confirmMessage={
              <span className="text-center">
                {t("edit.finalizeConfirm")}
                <br />
                <span className="font-bold text-red-500">
                  {t("cannotBeUndone")}
                </span>
              </span>
            }
            confirmButtonLabel={t("yes")}
            cancelButtonLabel={t("cancel")}
            confirmButtonColor="sky"
          >
            <Rocket
              className={`${finalizeDisabled ? "text-gray-500/50" : "text-cyan-500"}`}
            />
          </GuardedButton>
        </WithTip>
      </div>
    </nav>
  );
}
