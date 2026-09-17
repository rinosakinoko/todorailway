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
import { ClockPlus, Plus, TextSearch } from "lucide-react";
import WithTip from "../../../../../components/WithTip";
import TrainPathOrTimeSpace from "./TrainPathOrSpaceTimeItem";
import { useCallback, useEffect, useMemo, useState } from "react";
import {
  InlineTimeDeltaMinutesEditor,
  TextInputWithAction,
} from "../../../components/inlineEditor";
import { useToDoRailway } from "../../../../../backend/useToDoRailway";
import { TemplateTrainPathList } from "../../../../../bindings/contracts";
import { ModalWindow } from "../../../../../components/ModalWindow";
import {
  adjustedTrainTypeForDisplay,
  deriveTrainTypeColor,
} from "../../../../../utils/trainTypes";
import { FrameButton } from "../../../../../components/Button";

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
    <article>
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
        <div className="flex h-full flex-col items-center gap-2 rounded-xl border-2 border-gray-600 p-3">
          <WarningMessage
            isVisible={warnings.some(
              (w) => w.kind === "invalidScheduleDuration",
            )}
            message={t("edit.schedule.warning.invalidScheduleDuration")}
          />
          <section className="flex w-full flex-col gap-2">
            {itemsWithSortId.map(({ item, sortId }) => {
              return (
                <div
                  className="flex w-full flex-col gap-2"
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
          </section>
          <nav className="flex w-full flex-col gap-2">
            <NewPathOrSpaceButton
              className={`pt-2 ${isAnyoneDragging ? "opacity-20" : ""}`}
            />
            <WarningMessage
              isVisible={warnings.some((w) => w.kind === "emptySchedule")}
              message={t("edit.schedule.warning.emptySchedule")}
            />
          </nav>
        </div>
      </SortableList>
    </article>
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

function NewPathOrSpaceButton({ className }: { className?: string }) {
  const mutateSchedule = useScheduleEditInfo((_, m) => m);
  const [newSpaceTimeDurationSec, setNewSpaceTimeDurationSec] = useState(
    minToSec(30),
  );
  return (
    <nav
      className={`flex w-full flex-col justify-between gap-2 ${className || ""}`}
    >
      <div className="flex flex-row items-center justify-start gap-2.5 rounded-xl bg-gray-700 p-3">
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
      <div className="flex flex-row items-stretch justify-between gap-2.5">
        <div className="flex w-6/12 flex-row items-center justify-start gap-4 rounded-xl bg-gray-700">
          <WithTip description={t("edit.schedule.newSpaceTime")}>
            <button
              onClick={() => {
                mutateSchedule({
                  kind: "pushSpaceTime",
                  duration_sec: newSpaceTimeDurationSec,
                });
              }}
              className="flex flex-row gap-2 rounded-xl bg-white/20 p-2 transition-transform hover:scale-110 active:scale-95"
            >
              <ClockPlus size={25} />
            </button>
          </WithTip>
          <InlineTimeDeltaMinutesEditor
            defaultValueSec={newSpaceTimeDurationSec}
            onConfirm={setNewSpaceTimeDurationSec}
          />
        </div>
        <div className="flex w-6/12 flex-row items-center justify-start gap-4 rounded-xl bg-gray-700">
          <NewPathFromTemplate />
          <p className="text-white/60">
            {t("edit.schedule.trainPath.newTrainPathFromTemplate")}
          </p>
        </div>
      </div>
    </nav>
  );
}
function NewPathFromTemplate() {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <>
      <button
        className="flex flex-row gap-2 rounded-xl bg-white/20 p-2 transition-transform hover:scale-110 active:scale-95"
        onClick={() => setIsOpen(!isOpen)}
      >
        <TextSearch size={25} />
      </button>

      <ModalWindow isOpen={isOpen} onRequestClose={() => setIsOpen(false)}>
        <div className="flex flex-col items-center justify-center gap-10 py-10">
          <div className="flex w-full items-center justify-center">
            <FrameButton color="white" onClick={() => setIsOpen(false)}>
              {t("cancel")}
            </FrameButton>
          </div>
          <div className="flex flex-col content-around gap-2">
            <TemplateTrainPaths onConfirm={() => setIsOpen(false)} />
          </div>
        </div>
      </ModalWindow>
    </>
  );
}

function TemplateTrainPaths({ onConfirm }: { onConfirm?: () => void }) {
  const { templateList } = useTemplateTrainPathList();
  const mutateSchedule = useScheduleEditInfo((_, m) => m);

  if (templateList === "loading") return <p>{t("loading")}</p>;
  if (templateList === "error")
    return (
      <p>{t("edit.schedule.trainPath.failedToLoadTemplateTrainPathList")}</p>
    );

  return (
    <>
      {templateList.templateTrainPaths.length === 0 && (
        <p>
          {t("edit.schedule.trainPath.thereIsNoTemplateTrainPathAvailable")}
        </p>
      )}
      {templateList.templateTrainPaths.map((t) => (
        <button
          key={t.templateTrainPathId}
          onClick={() => {
            mutateSchedule({
              kind: "pushTrainPathFromTemplate",
              template_path_id: t.templateTrainPathId,
            });
            onConfirm?.();
          }}
          className="flex min-w-80 flex-row items-center justify-start gap-5 rounded-lg bg-gray-700 p-3 text-white transition-transform hover:scale-105 hover:border-2 hover:border-gray-600 active:scale-95"
        >
          <span
            className={`inline-block w-20 rounded-sm p-1 font-bold ${deriveTrainTypeColor(t.trainType)}`}
          >
            {adjustedTrainTypeForDisplay(t.trainType)}
          </span>

          {t.name}
        </button>
      ))}
    </>
  );
}

function useTemplateTrainPathList() {
  const { todorailwayDatabase } = useToDoRailway();

  const [templateList, setTemplateList] = useState<
    TemplateTrainPathList | "loading" | "error"
  >("loading");

  useEffect(() => {
    // 学習メモ：useEffectの第一引数に直接asyncは使えないため、中で関数を定義する
    const fetchTemplateList = async () => {
      try {
        const list = await todorailwayDatabase.fetchTemplateTrainPathList();
        setTemplateList(list);
      } catch (error) {
        console.error("データ取得失敗:", error);
        setTemplateList("error");
      }
    };

    fetchTemplateList();
  }, []); // 学習メモ：空の配列を指定すると初回マウント時のみ実行される

  return { templateList };
}
