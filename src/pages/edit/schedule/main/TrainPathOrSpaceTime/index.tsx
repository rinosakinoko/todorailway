import { DrawerControls } from "../../../../../components/PageWithDrawer";
import { SortableItem, SortableList } from "../../../components";
import { useScheduleEditInfo } from "../../infoStore";
import { useShallow } from "zustand/shallow";
import { TrainPath } from "./TrainPath";
import { TextInputWithAction } from "../../../components/inlineEditor";
import { useState } from "react";
import { TrainType } from "../../../../../bindings/type";
import {
  adjustedTrainTypeForDisplay,
  deriveTrainTypeColor,
  TrainTypeSelect,
} from "../../../../../utils/trainTypes";
import { ClockPlus, Plus, TextSearch } from "lucide-react";
import { SpaceTime } from "./SpaceTime";
import { hourToMin, minToSec, secToMin } from "../../../../../utils/time";
import Modal from "react-modal";
import { useTemplateTrainPathList } from "../../../../../backend";
import { t } from "i18next";

export function TrainPathOrSpaceTimeList({
  drawerControls,
}: {
  drawerControls: DrawerControls;
}) {
  const trainPathList = useScheduleEditInfo(
    useShallow((i) => i.view.trainPaths),
  );

  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  type SortFn = Parameters<typeof SortableList>[0]["sortFn"];
  const sortFn: SortFn = async ({ from, to }, options) => {
    await mutateSchedule(
      {
        kind: "reorderTrainPath",
        from_index: from,
        to_index: to,
      },
      options,
    );
  };

  const [isTemplateRefOpen, setIsTemplateRefOpen] = useState(false);
  const [newTrainType, setNewTrainType] = useState<TrainType>("local");
  const [newSpaceTimeDurationSec, setNewSpaceTimeDurationSec] =
    useState<number>(minToSec(30));

  return (
    <div className="flex w-full max-w-150 flex-col gap-8">
      <SortableList sortFn={sortFn}>
        {trainPathList.map((item, index) => (
          <SortableItem
            key={
              item.kind === "trainPath" ? item.view.trainPathId : item.id_key
            }
            id={item.kind === "trainPath" ? item.view.trainPathId : item.id_key}
            index={index}
          >
            {(handle) => (
              <div className="py-2">
                {item.kind === "trainPath" ? (
                  <TrainPath
                    pathId={item.view.trainPathId}
                    dragHandle={handle}
                    drawerControls={drawerControls}
                  />
                ) : (
                  <SpaceTime item={item} dragHandle={handle} />
                )}
              </div>
            )}
          </SortableItem>
        ))}
      </SortableList>
      <div className="flex flex-col gap-4">
        <div className="flex flex-row items-center gap-2 rounded-md bg-mist-800 p-2">
          <Plus />
          <TrainTypeSelect
            className={`${deriveTrainTypeColor(newTrainType)} w-20 rounded-sm px-2 py-0.5 font-bold`}
            exclude={["extra"]}
            value={newTrainType}
            onChange={setNewTrainType}
          />
          <TextInputWithAction
            placeholder="トレパス名を入力して新規追加"
            onConfirm={(name) =>
              mutateSchedule({
                kind: "pushTrainPath",
                name,
                train_type: newTrainType,
              })
            }
          />
        </div>
        <div className="flex flex-row items-center justify-between gap-2 rounded-md bg-mist-800 px-4 py-2">
          <div className="flex flex-row items-center gap-2">
            <p>トレパステンプレートから追加</p>
          </div>
          <button
            type="button"
            onClick={() => setIsTemplateRefOpen(true)}
            className="flex flex-row items-center gap-2 rounded-md bg-sky-600 px-4 py-1 transition-transform hover:scale-110 active:scale-95"
          >
            <span>参照</span>
            <TextSearch size={20} />
          </button>
          <TrainPathTemplateReference
            isOpen={isTemplateRefOpen}
            setIsOpen={setIsTemplateRefOpen}
          />
        </div>
        <div className="flex flex-row items-center justify-between gap-2 rounded-md bg-mist-800 px-4 py-2">
          <div className="flex flex-row items-center gap-2">
            <label htmlFor="new-space-time-input">乗り換え時間</label>
            <input
              id="new-space-time-input"
              className="rounded-md bg-mist-700 text-center text-xl font-bold"
              type="number"
              max={hourToMin(24)}
              min={1}
              value={secToMin(newSpaceTimeDurationSec)}
              onChange={(e) => {
                const min = Number(e.target.value);
                if (1 <= min && min <= hourToMin(24)) {
                  setNewSpaceTimeDurationSec(minToSec(min));
                }
              }}
            />
            <label htmlFor="new-space-time-input">分</label>
          </div>
          <button
            type="button"
            onClick={() => {
              mutateSchedule({
                kind: "pushSpaceTime",
                duration_sec: newSpaceTimeDurationSec,
              });
            }}
            className="flex flex-row items-center gap-2 rounded-md bg-sky-600 px-4 py-1 transition-transform hover:scale-110 active:scale-95"
          >
            <span>追加</span>
            <ClockPlus size={20} />
          </button>
        </div>
      </div>
    </div>
  );
}

function TrainPathTemplateReference({
  isOpen,
  setIsOpen,
}: {
  isOpen: boolean;
  setIsOpen: (isOpen: boolean) => void;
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
        <div className="flex h-5/6 max-h-5/6 w-full flex-col items-center justify-center overflow-auto">
          <TrainPathTemplateList onConfirm={() => setIsOpen(false)} />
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
function TrainPathTemplateList({ onConfirm }: { onConfirm: () => void }) {
  const { list } = useTemplateTrainPathList();
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  if (list === "loading") return <p>{t("loading")}</p>;
  if (list === "error")
    return (
      <p>{t("edit.schedule.trainPath.failedToLoadTemplateTrainPathList")}</p>
    );

  return (
    <ul className="flex flex-col gap-4">
      {list.templateTrainPaths.length === 0 && (
        <li>
          {t("edit.schedule.trainPath.thereIsNoTemplateTrainPathAvailable")}
        </li>
      )}
      {list.templateTrainPaths.map((t) => (
        <li key={t.templateTrainPathId}>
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
