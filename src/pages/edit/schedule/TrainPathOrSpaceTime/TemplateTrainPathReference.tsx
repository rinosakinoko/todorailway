import {
  adjustedTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../../utils/trainTypes";
import Modal from "react-modal";
import { useTemplateTrainPathList } from "../../../../backend";
import { t } from "i18next";
import { useScheduleEditInfo } from "../infoStore";

export function TemplateTrainPathReference({
  isOpen,
  setIsOpen,
}: {
  isOpen: boolean;
  setIsOpen: (_isOpen: boolean) => void;
}) {
  return (
    <Modal
      overlayClassName={
        "z-99999 py-10 px-20 fixed inset-0  bg-black/20  backdrop-blur-xs"
      }
      className={
        "z-99999 flex h-full w-full flex-col items-center justify-center"
      }
      isOpen={isOpen}
      onRequestClose={() => setIsOpen(false)}
    >
      <div className="flex h-full w-full max-w-200 flex-col items-center gap-8">
        <div className="flex h-5/6 max-h-5/6 min-h-5/6 w-full flex-col items-center justify-center">
          <TemplateTrainPathList onConfirm={() => setIsOpen(false)} />
        </div>
        <div className="flex h-1/6 w-full flex-row justify-end">
          <button
            type="button"
            onClick={() => setIsOpen(false)}
            className="h-fit rounded-md bg-mist-800 p-2 hover:bg-mist-700 active:bg-mist-600"
          >
            キャンセル
          </button>
        </div>
      </div>
    </Modal>
  );
}
function TemplateTrainPathList({ onConfirm }: { onConfirm: () => void }) {
  const { item: list } = useTemplateTrainPathList();
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  if (list === "loading") return <p>{t("loading")}</p>;
  if (list === "error")
    return (
      <p>{t("edit.schedule.trainPath.failedToLoadTemplateTrainPathList")}</p>
    );

  return (
    <ul className="flex max-h-full flex-col gap-4 overflow-x-hidden overflow-y-auto p-2">
      {list.templateTrainPaths.length === 0 && (
        <li>
          {t("edit.schedule.trainPath.thereIsNoTemplateTrainPathAvailable")}
        </li>
      )}
      {list.templateTrainPaths.map((t) => (
        <li key={t.templateTrainPathId} className="">
          <button
            onClick={() => {
              mutateSchedule({
                kind: "pushTrainPathFromTemplate",
                template_path_id: t.templateTrainPathId,
              });
              onConfirm();
            }}
            className="flex w-full max-w-120 flex-row items-end justify-between rounded-md bg-mist-800 p-4 transition-all hover:scale-105 hover:bg-mist-700 active:scale-95"
          >
            <div className="flex w-full flex-row items-center justify-start gap-4">
              <span
                className={`inline-block w-20 rounded-sm p-1 font-bold ${deriveTrainTypeColor(t.trainType)}`}
              >
                {adjustedTrainTypeForDisplay(t.trainType)}
              </span>
              <p className="line-clamp-1 text-xl font-bold text-ellipsis">
                {t.name}
              </p>
            </div>
          </button>
        </li>
      ))}
    </ul>
  );
}
