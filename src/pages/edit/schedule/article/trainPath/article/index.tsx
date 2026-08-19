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
  DraftTrainPathWarning,
  TimelineElementEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../../../../bindings/contracts";
import TimelineElement, { TimelineElementOverlay } from "./timelineElement";

import { useMemo } from "react";
import { useTrainPath } from "../context";
import { DeepReadonly } from "../../../../../../utils/customUtilityTypes";

export default function TrainPathArticle() {
  const { view, warnings, mutateTrainPath } = useTrainPath();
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
}: DeepReadonly<{
  views: DraftTimelineElementView[];
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}>) {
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

  type SortFn = Parameters<typeof SortableList>[0]["sortFn"];
  const sortFn: SortFn = async ({ from, to }, options) => {
    await mutateTrainPath(
      {
        kind: "reorderTimelineElement",
        from_index: from,
        to_index: to,
      },
      options,
    );
  };

  return (
    <>
      <SortableList
        items={views}
        sortFn={sortFn}
        draggingOverlayChildren={(item) => {
          return <TimelineElementOverlay view={item} />;
        }}
      >
        {({ draggableItems, isAnyoneDragging }) => {
          return (
            <div className="flex flex-col gap-2.5">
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
                console.log(`        element ${index} render`);
                return (
                  <SortableItem id={sortId} key={item.id}>
                    {(dragHandle) => {
                      return (
                        <TimelineElement
                          dragHandle={dragHandle}
                          mutateTimeElem={mutateTimelineElement}
                          deleteTimeElem={() => {
                            mutateTrainPath({
                              kind: "removeTimelineElement",
                              index,
                            });
                          }}
                          view={item}
                          warnings={warningMap.get(index) ?? []}
                          isFirst={index === 0}
                        />
                      );
                    }}
                  </SortableItem>
                );
              })}
              {/* --- 追加ボタンエリア --- */}
              {/* gap-2.5 のフローにそのまま乗せて配置。少し高さを確保する */}
              <div className={`relative h-12`}>
                <button
                  className={`absolute top-4 left-7.5 z-20 flex h-10 w-10 items-center justify-center rounded-lg border-4 border-cyan-400 bg-white text-xl font-bold text-cyan-400 transition-colors hover:bg-cyan-100 ${isAnyoneDragging ? "hidden" : ""}`}
                  onClick={() => {
                    mutateTrainPath({ kind: "pushTimelineElement" });
                  }}
                >
                  +
                </button>
              </div>
            </div>
          );
        }}
      </SortableList>
    </>
  );
}
