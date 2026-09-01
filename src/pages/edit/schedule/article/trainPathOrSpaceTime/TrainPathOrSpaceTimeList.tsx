import { t } from "i18next";

import { minToSec } from "../../../../../utils/time";
import {
  SortableItem,
  SortableList,
  WarningMessage,
} from "../../../components";

import { useFoldables } from "../../../utils";
import { useScheduleEditInfo } from "../../infoStore";

import {
  DummyDragHandle,
  useLocalizedSort,
} from "../../../components/sortable";
import { useShallow } from "zustand/shallow";
import GlassCard from "../../../../../components/GlassCard";
import { BetweenHorizonalStart, ClockPlus, Plus, X } from "lucide-react";
import WithTip from "../../../../../components/WithTip";
import TrainPathOrTimeSpace from "./TrainPathOrSpaceTimeItem";
import { useCallback, useMemo, useState } from "react";
import {
  InlineTimeDeltaEditor,
  TextInputWithAction,
} from "../../../components/inlineEditor";

export default function TrainPathOrSpaceTimeList() {
  const {
    sortData: {
      draggingItemSortId,
      isAnyoneDragging,
      sortController,
      sortableLocalItems: itemsWithSortId,
    },
    sortFn,
    foldData,
  } = useTrainPathOrSpaceTimeListData();

  const warnings = useScheduleEditInfo(useShallow((i) => i.warnings));

  const toggleFoldState = useCallback(
    (pathId: string) => {
      foldData.toggleFoldState(pathId);
    },
    [foldData],
  );

  const beeingDraggedItem = useMemo(() => {
    return itemsWithSortId.find((i) => i.sortId === draggingItemSortId)?.item;
  }, [draggingItemSortId, itemsWithSortId]);

  return (
    <>
      <SortableList
        itemsWithSortId={itemsWithSortId}
        sortFn={sortFn}
        draggingOverlayChildren={
          <TrainPathOrTimeSpace
            dragHandle={<DummyDragHandle />}
            itemKind={beeingDraggedItem?.kind ?? "trainPath"}
            idOrIdKey={
              beeingDraggedItem?.kind === "trainPath"
                ? beeingDraggedItem.view.trainPathId
                : (beeingDraggedItem?.id_key ?? "nobody being dragged")
            }
            isOpen={false}
            toggleFoldState={() => {}}
          />
        }
        sortController={sortController}
      >
        <GlassCard className="flex flex-col gap-2 p-5" radius={20}>
          <WarningMessage
            isVisible={warnings.some(
              (w) => w.kind === "invalidScheduleDuration",
            )}
            message={t("edit.schedule.warning.invalidScheduleDuration")}
          />
          {itemsWithSortId.map(({ item, sortId }) => {
            return (
              <div
                className="flex flex-col gap-2"
                key={
                  item.kind === "trainPath"
                    ? item.view.trainPathId
                    : item.id_key
                }
                // 学習メモ：keyにsortIdを使うと、まいど新規作成されてしまう
              >
                <SortableItem id={sortId}>
                  {(dragHandle) => (
                    <TrainPathOrTimeSpace
                      itemKind={item.kind}
                      idOrIdKey={
                        item.kind === "trainPath"
                          ? item.view.trainPathId
                          : item.id_key
                      }
                      dragHandle={dragHandle}
                      isOpen={
                        isAnyoneDragging
                          ? false
                          : foldData.isOpen(
                              item.kind === "trainPath"
                                ? item.view.trainPathId
                                : "",
                            )
                      }
                      toggleFoldState={toggleFoldState}
                    />
                  )}
                </SortableItem>
              </div>
            );
          })}

          <NewPathOrSpaceButton
            className={`pt-2 ${isAnyoneDragging ? "opacity-20" : ""}`}
          />
          <WarningMessage
            isVisible={warnings.some((w) => w.kind === "emptySchedule")}
            message={t("edit.schedule.warning.emptySchedule")}
          />
        </GlassCard>
      </SortableList>
    </>
  );
}

function useTrainPathOrSpaceTimeListData() {
  const trainPathList = useScheduleEditInfo(
    useShallow((i) => i.view.trainPaths),
  );

  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  const foldData = useFoldables(
    trainPathList.map((p) =>
      p.kind === "trainPath" ? p.view.trainPathId : "",
    ),
  );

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
  const sortData = useLocalizedSort(trainPathList);

  return {
    sortData,
    sortFn,
    foldData,
  };
}
function NewButton({
  index,
  className,
}: {
  index?: number;
  className?: string;
}) {
  type PathAdditionType = "trainPath" | "spaceTime" | "templateTrainPath";
  const [pathAddType, setPathAddType] = useState<PathAdditionType | null>(null);

  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  const newSpaceTime = index
    ? () => {
        mutateSchedule({
          kind: "insertSpaceTime",
          duration_sec: minToSec(5),
          index,
        });
      }
    : () => {
        mutateSchedule({
          kind: "pushSpaceTime",
          duration_sec: minToSec(5),
        });
      };
  return (
    <div
      className={`flex flex-row justify-between gap-2 px-30 ${className || ""}`}
    >
      {pathAddType === null && (
        <>
          <WithTip description={t("edit.schedule.newTrainPath")}>
            <button
              onClick={() => setPathAddType("trainPath")}
              className="flex flex-row gap-2"
            >
              <BetweenHorizonalStart size={20} />
            </button>
          </WithTip>
          <WithTip description={t("edit.schedule.newSpaceTime")}>
            <button
              onClick={() => setPathAddType("spaceTime")}
              className="flex flex-row gap-2"
            >
              <ClockPlus size={20} />
            </button>
          </WithTip>
        </>
      )}
      {pathAddType === "trainPath" && (
        <>
          <div className="flex flex-row items-center justify-start gap-2.5 rounded-xl bg-white/50 p-3">
            <TextInputWithAction
              onConfirm={(name) => {
                mutateSchedule({
                  kind: "pushTrainPath",
                  name,
                  train_type: "local",
                });
                setPathAddType(null);
              }}
              placeholder={t("edit.schedule.task.typeNewTaskTitleHere")}
            />
          </div>
        </>
      )}
      {pathAddType === "spaceTime" && (
        <WithTip description={t("edit.schedule.newSpaceTime")}>
          <button
            onClick={() => {
              newSpaceTime();
              setPathAddType(null);
            }}
            className="flex flex-row gap-2"
          >
            <ClockPlus size={20} />
          </button>
        </WithTip>
      )}
    </div>
  );
}

function NewPathOrSpaceButton({
  index,
  className,
}: {
  index?: number;
  className?: string;
}) {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const [newSpaceTimeDurationSec, setNewSpaceTimeDurationSec] = useState(
    minToSec(30),
  );
  return (
    <nav className={`flex flex-col justify-between gap-2 ${className || ""}`}>
      <div className="flex flex-row items-center justify-start gap-2.5 rounded-xl bg-white/50 p-3">
        <Plus size={20} />
        <TextInputWithAction
          onConfirm={(name) => {
            mutateSchedule({
              kind: "pushTrainPath",
              name,
              train_type: "local",
            });
          }}
          placeholder={t("edit.schedule.trainPath.typeNewTrainPathTitleHere")}
        />
      </div>
      <div className="flex flex-row items-center justify-start gap-2.5">
        <div className="flex w-6/12 flex-row items-center justify-around gap-2.5 rounded-xl bg-white/50 p-3">
          <WithTip description={t("edit.schedule.newSpaceTime")}>
            <button
              onClick={() => {
                mutateSchedule({
                  kind: "pushSpaceTime",
                  duration_sec: newSpaceTimeDurationSec,
                });
              }}
              className="flex flex-row gap-2 rounded-xl transition-transform hover:scale-110 active:scale-95"
            >
              <ClockPlus size={20} />
            </button>
          </WithTip>
          <InlineTimeDeltaEditor
            defaultValueSec={newSpaceTimeDurationSec}
            onConfirm={setNewSpaceTimeDurationSec}
          />
        </div>
      </div>
    </nav>
  );
}
