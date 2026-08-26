import { t } from "i18next";

import { minToSec } from "../../../../../utils/time";
import {
  SortableItem,
  SortableList,
  WarningMessage,
} from "../../../components";

import { useMemo } from "react";
import { useFoldables } from "../../../utils";
import { useScheduleEditInfo } from "../../infoStore";

import {
  DummyDragHandle,
  useLocalizedSort,
} from "../../../components/sortable";
import { useShallow } from "zustand/shallow";
import GlassCard from "../../../../../components/GlassCard";
import { BetweenHorizonalStart, ClockPlus } from "lucide-react";
import WithTip from "../../../../../components/WithTip";
import TrainPathOrTimeSpace from "./TrainPathOrSpaceTimeItem";

export default function TrainPathOrSpaceTimeList() {
  const {
    sortData: {
      draggingItemSortId,
      isAnyoneDragging,
      sortController,
      sortableLocalItems: itemsWithSortId,
    },
    sortFn,
    foldData: { isOpen, toggleFoldState },
  } = useTrainPathOrSpaceTimeListData();

  const warnings = useScheduleEditInfo(useShallow((i) => i.warnings));

  return (
    <>
      <SortableList
        itemsWithSortId={itemsWithSortId}
        sortFn={sortFn}
        draggingOverlayChildren={
          <TrainPathOrTimeSpace
            dragHandle={<DummyDragHandle />}
            itemIndex={itemsWithSortId.findIndex(
              (i) => i.sortId === draggingItemSortId,
            )}
            openFoldState={{ isOpen: false, toggleFoldState: () => {} }}
          />
        }
        sortController={sortController}
      >
        <GlassCard className="flex flex-col gap-2 p-5" radius={20}>
          <WarningMessage
            isVisible={warnings.some(
              (w) => w.kind === "invalidScheduleDuration",
            )}
            messages={[t("edit.schedule.warning.invalidScheduleDuration")]}
          />
          {itemsWithSortId.map(({ item, sortId, originalIndex }) => {
            return (
              <div className="flex flex-col gap-2" key={sortId}>
                <SortableItem id={sortId} key={sortId}>
                  {(dragHandle) => (
                    <TrainPathOrTimeSpace
                      itemIndex={originalIndex}
                      dragHandle={dragHandle}
                      openFoldState={{
                        isOpen: isAnyoneDragging ? false : isOpen(item),
                        toggleFoldState: () => toggleFoldState(item),
                      }}
                    />
                  )}
                </SortableItem>
              </div>
            );
          })}
          <NewTrainPathButton
            className={isAnyoneDragging ? "opacity-20" : ""}
          />
          <WarningMessage
            isVisible={warnings.some((w) => w.kind === "emptySchedule")}
            messages={[t("edit.schedule.warning.emptySchedule")]}
          />
        </GlassCard>
      </SortableList>
    </>
  );
}

function useTrainPathOrSpaceTimeListData() {
  const trainPathIds = useScheduleEditInfo(
    useShallow((i) =>
      i.view.trainPaths.map((v) =>
        v.kind === "trainPath" ? v.view.trainPathId : v.duration_sec,
      ),
    ),
  );
  const trainPathList = useMemo(
    () =>
      trainPathIds.map((idOrDuration) => {
        if (typeof idOrDuration === "number") {
          return { kind: "spaceTime", duration_sec: idOrDuration };
        }
        return { kind: "trainPath", id: idOrDuration };
      }),
    [trainPathIds],
  );
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  const foldData = useFoldables(trainPathList, (i) => {
    return i.kind === "trainPath" ? i.id : undefined;
  });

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
function NewTrainPathButton({
  index,
  className,
}: {
  index?: number;
  className?: string;
}) {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  const newTrainPath = index
    ? () => {
        mutateSchedule({
          kind: "insertTrainPath",
          index,
        });
      }
    : () => {
        mutateSchedule({
          kind: "pushTrainPath",
        });
      };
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
      <WithTip description={t("edit.schedule.newTrainPath")}>
        <button onClick={newTrainPath} className="flex flex-row gap-2">
          <BetweenHorizonalStart size={20} />
        </button>
      </WithTip>
      <WithTip description={t("edit.schedule.newSpaceTime")}>
        <button onClick={newSpaceTime} className="flex flex-row gap-2">
          <ClockPlus size={20} />
        </button>
      </WithTip>
    </div>
  );
}
