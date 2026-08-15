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
