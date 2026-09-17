import { t } from "i18next";
import WithTip from "../../../components/WithTip";
import GuardedButton from "../../../components/GuardedButton";
import { ArrowLeft, Rocket } from "lucide-react";
import { toastSuccess } from "../../../utils/toast";
import { BottomNavBar } from "../../../components/BottomNavBar";

export function EditNavBar({
  finalizeDisabled,
  close,
  finalize,
  notReEditable = false,
}: {
  finalizeDisabled: boolean;
  close: () => void;
  finalize: () => Promise<void>;
  notReEditable?: boolean;
}) {
  return (
    <BottomNavBar>
      <label
        className="flex h-10 w-full items-center justify-center gap-2 rounded-lg hover:bg-gray-500/20"
        htmlFor={"edit-close-button"}
      >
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
            id={"edit-close-button"}
          >
            <ArrowLeft />
          </GuardedButton>
        </WithTip>
      </label>
      <label
        className="flex h-10 w-full items-center justify-center gap-2 rounded-lg hover:bg-gray-500/20"
        htmlFor={"edit-finalize-button"}
      >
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
                {notReEditable ? (
                  <span className="text-xl font-bold text-red-500">
                    {t("edit.notReEditable")}
                  </span>
                ) : (
                  <span>{t("edit.reEditable")}</span>
                )}
              </span>
            }
            confirmButtonLabel={t("yes")}
            cancelButtonLabel={t("cancel")}
            confirmButtonColor="sky"
            id={"edit-finalize-button"}
          >
            <Rocket
              className={`${finalizeDisabled ? "text-gray-500/50" : "text-cyan-500"}`}
            />
          </GuardedButton>
        </WithTip>
      </label>
    </BottomNavBar>
  );
}
