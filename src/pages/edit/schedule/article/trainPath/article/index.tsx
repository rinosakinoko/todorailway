import { t } from "i18next";
import { Mutator, warningsIncludes } from "../../..";
import {
  InlineTrainTypeEditor,
  SortableItem,
  SortableList,
} from "../../../../components";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  DraftTrainPathView,
  DraftTrainPathWarning,
  TimelineElementEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../../../../bindings/contracts";
import TimelineElement from "./timelineElement";
import { useFoldables } from "../../../../utils";
import { useMemo } from "react";

export default function TrainPathArticle({
  view,
  warnings,
  mutateTrainPath,
}: {
  view: DraftTrainPathView;
  warnings: DraftTrainPathWarning[];
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
}) {
  return (
    <article>
      {warningsIncludes(warnings, "notNamed") && (
        <p>{t("edit.schedule.trainPath.warning.notNamed")}</p>
      )}
      {warningsIncludes(warnings, "withoutTrainType") && (
        <p>{t("edit.schedule.trainPath.warning.withoutTrainType")}</p>
      )}
      <InlineTrainTypeEditor
        exclude={["extra"]}
        defaultTrainType={view.trainType ? view.trainType : undefined}
        onConfirm={(t) => {
          mutateTrainPath({ kind: "setTrainType", train_type: t });
        }}
      />
      <ElementsList
        views={view.timelineElements}
        mutateTrainPath={mutateTrainPath}
        warnings={warnings}
      />
    </article>
  );
}

function ElementsList({
  views,
  mutateTrainPath,
  warnings,
}: {
  views: DraftTimelineElementView[];
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}) {
  const warningMap = useMemo(() => {
    const m = new Map<number, DraftTimelineElementWarning[]>();
    for (const w of warnings) {
      if (w.kind === "timelineElement") {
        const arr = m.get(w.index) ?? [];
        arr.push(...w.details);
        m.set(w.index, arr);
      }
    }
    return m;
  }, [warnings]);

  const { isOpen, toggleFoldState } = useFoldables(views, (i) => i.id);
  return (
    <>
      <SortableList
        items={views}
        sortFn={async ({ from, to }, options) => {
          await mutateTrainPath(
            {
              kind: "reorderTimelineElement",
              from_index: from,
              to_index: to,
            },
            options,
          );
        }}
        draggingOverlayChildren={() => {}}
      >
        {({ draggableItems, isAnyoneDragging }) => {
          return (
            <>
              {draggableItems.map(({ item, sortId }, index) => {
                const mutateTimelineElement = async (
                  command: TimelineElementEditCommandForm,
                ) => {
                  await mutateTrainPath({
                    kind: "editTimelineElement",
                    index,
                    command,
                  });
                };
                return (
                  <SortableItem id={sortId} key={item.id}>
                    {(dragHandle) => {
                      <TimelineElement
                        dragHandle={dragHandle}
                        mutateTimeElem={mutateTimelineElement}
                        view={item}
                        warnings={warningMap.get(index) ?? []}
                        toggleOpen={() => {
                          toggleFoldState(item);
                        }}
                        shouldOpen={!isAnyoneDragging && isOpen(item)}
                      />;
                    }}
                  </SortableItem>
                );
              })}
              {/* --- 追加ボタンエリア --- */}
              {/* gap-8 のフローにそのまま乗せて配置。少し高さを確保する */}
              <div className="relative h-12">
                <button
                  className="absolute -top-2 left-5.5 z-20 flex h-8 w-8 items-center justify-center rounded-lg border-[3px] border-cyan-400 bg-white text-xl font-bold text-cyan-400 transition-colors hover:bg-cyan-50"
                  onClick={() => {
                    mutateTrainPath({ kind: "pushTimelineElement" });
                  }}
                >
                  +
                </button>
              </div>
            </>
          );
        }}
      </SortableList>
    </>
  );
}

function ElementsListSample({
  views,
  mutateTrainPath,
  warnings,
}: {
  views: DraftTimelineElementView[];
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}) {
  return (
    <div className="flex flex-col gap-8 bg-teal-50 p-8">
      {views.map((v, idx) => (
        <div key={v.id} className="relative">
          {/* --- 線と白丸（最前面レイヤー） --- */}
          {/* 【変更点】全てのカードで top-0 から -bottom-8 まで線を貫通させる */}
          <div
            className={`absolute -bottom-8 left-8 z-10 w-5 bg-cyan-400 ${idx === 0 ? "-top-10 rounded-t-full" : "top-0"}`}
          />
          <div className="absolute bottom-4 left-8 z-20 h-5 w-5 rounded-full border-4 border-cyan-400 bg-white" />

          {/* --- カード（ベースレイヤー） --- */}
          <div className="relative z-0 w-full rounded-xl bg-white p-5 pl-20 shadow-sm">
            <h2 className="mb-4 text-xl font-medium">{v.name}</h2>
            <div className="pb-2 text-sm text-gray-700">
              <p>focus time: {v.segmentSec}</p>
              <p>buffer time: {v.bufferSec}</p>
            </div>
          </div>
        </div>
      ))}

      {/* --- 追加ボタンエリア --- */}
      {/* gap-8 のフローにそのまま乗せて配置。少し高さを確保する */}
      <div className="relative h-12">
        <button
          className="absolute -top-2 left-5.5 z-20 flex h-8 w-8 items-center justify-center rounded-lg border-[3px] border-cyan-400 bg-white text-xl font-bold text-cyan-400 transition-colors hover:bg-cyan-50"
          onClick={() => {
            mutateTrainPath({ kind: "pushTimelineElement" });
          }}
        >
          +
        </button>
      </div>
    </div>
  );
}

function ElementsListOld({
  views,
  mutateTrainPath,
  warnings,
}: {
  views: DraftTimelineElementView[];
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}) {
  const warningMap = useMemo(() => {
    const m = new Map<number, DraftTimelineElementWarning[]>();
    for (const w of warnings) {
      if (w.kind === "timelineElement") {
        const arr = m.get(w.index) ?? [];
        arr.push(...w.details);
        m.set(w.index, arr);
      }
    }
    return m;
  }, [warnings]);

  const { isOpen, toggleFoldState } = useFoldables(views, (i) => i.id);

  return (
    <SortableList
      items={views}
      sortFn={async ({ from, to }) => {
        await mutateTrainPath({
          kind: "reorderTimelineElement",
          from_index: from,
          to_index: to,
        });
      }}
      tailChildren={
        <button
          onClick={() => {
            mutateTrainPath({ kind: "pushTimelineElement" });
          }}
        >
          {t("edit.schedule.trainPath.newTimelineElement")}
        </button>
      }
    >
      {({ item, index, sortItemId, isAnyoneDragging }) => {
        const mutateTimelineElement: Mutator<
          TimelineElementEditCommandForm
        > = async (command: TimelineElementEditCommandForm) => {
          await mutateTrainPath({
            kind: "editTimelineElement",
            index,
            command,
          });
        };
        return (
          <SortableItem id={sortItemId}>
            {(dragHandle) => (
              <TimelineElement
                view={item}
                warnings={warningMap.get(index) ?? []}
                dragHandle={dragHandle}
                mutateTimeElem={mutateTimelineElement}
                shouldOpen={!isAnyoneDragging && isOpen(item)}
                toggleOpen={() => {
                  toggleFoldState(item);
                }}
              />
            )}
          </SortableItem>
        );
      }}
    </SortableList>
  );
}
