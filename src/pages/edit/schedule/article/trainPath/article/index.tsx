import { t } from "i18next";
import { Mutator, warningsIncludes } from "../../..";
import { InlineTrainTypeEditor, SortableList } from "../../../../utils";
import {
  DraftTimelineElementWarning,
  DraftTrainPathView,
  DraftTrainPathWarning,
  TimelineElementEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../../../../bindings/contracts";
import TimelineElement from "./timelineElement";
import { Trash2 } from "lucide-react";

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
        view={view}
        mutateTrainPath={mutateTrainPath}
        warnings={warnings}
      />
    </article>
  );
}

function extractTrainPathsWarnings(
  index: number,
  warnings: DraftTrainPathWarning[],
): DraftTimelineElementWarning[] {
  return warnings
    .filter((w) => w.kind === "timelineElement")
    .filter((w) => w.index === index)
    .flatMap((w) => w.details);
}
function ElementsList({
  view,
  mutateTrainPath,
  warnings,
}: {
  view: DraftTrainPathView;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}) {
  return (
    <SortableList
      items={view.timelineElements}
      getFoldableId={(i) => `timelineElement-${i.id}`}
      sortFn={async ({ from, to }) => {
        await mutateTrainPath({
          kind: "reorderTimelineElement",
          from_index: from,
          to_index: to,
        });
      }}
      buttons={{
        pushNewItemButton() {
          return (
            <button
              onClick={() => {
                mutateTrainPath({ kind: "pushTimelineElement" });
              }}
            >
              {t("edit.schedule.trainPath.newTimelineElement")}
            </button>
          );
        },
        insertButton(index) {
          return (
            <button
              onClick={() => {
                mutateTrainPath({
                  kind: "insertTimelineElement",
                  index,
                });
              }}
            >
              {t("edit.schedule.trainPath.newTimelineElement")}
            </button>
          );
        },
      }}
    >
      {({
        index,
        item,
        dragHandle: elemDHandle,
        openFoldState: elemOpenHandle,
      }) => {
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
          <>
            <TimelineElement
              view={item}
              mutateTimeElem={mutateTimelineElement}
              warnings={extractTrainPathsWarnings(index, warnings)}
              dragHandle={elemDHandle}
              openFoldState={elemOpenHandle}
            />
            <button
              onClick={() => {
                mutateTrainPath({
                  kind: "removeTimelineElement",
                  index,
                });
              }}
            >
              <Trash2 />
            </button>
          </>
        );
      }}
    </SortableList>
  );
}
