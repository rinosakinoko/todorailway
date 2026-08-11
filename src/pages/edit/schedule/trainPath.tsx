import { t } from "i18next";
import {
  Mutator as Mutator,
  TrainPathOrSpaceTimeEditView,
  warningsIncludes,
} from ".";
import {
  DraftTimelineElementWarning,
  DraftTrainPathWarning,
  TimelineElementEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../bindings/contracts";

import { SortableList } from "../utils";
import {
  InlineTextEditor,
  InlineTimeDeltaEditor,
  InlineTrainTypeEditor,
} from "../utils/inlineEditor";
import { OpenFoldState } from "../utils/sortable";
import TimelineElement from "./timelineElement";
import Foldable from "../components/foldable";

export default function TrainPathOrTimeSpace({
  view,
  mutateTrainPath,
  warnings,
  dragHandle,
  openFoldState,
}: {
  view: TrainPathOrSpaceTimeEditView;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  return (
    <>
      {view.kind === "trainPath" && (
        <TrainPath
          view={view.view}
          mutateTrainPath={mutateTrainPath}
          warnings={warnings}
          dragHandle={dragHandle}
          openFoldState={openFoldState}
        ></TrainPath>
      )}
      {view.kind === "spaceTime" && (
        <SpaceTime
          duration_sec={view.duration_sec}
          mutateTrainPath={mutateTrainPath}
          dragHandle={dragHandle}
        ></SpaceTime>
      )}
    </>
  );
}
type TrainPathEditView = Extract<
  TrainPathOrSpaceTimeEditView,
  { kind: "trainPath" }
>["view"];

function TrainPath({
  view,
  mutateTrainPath,
  warnings,
  dragHandle,
  openFoldState,
}: {
  view: TrainPathEditView;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
  dragHandle: React.ReactNode;
  openFoldState: OpenFoldState;
}) {
  return (
    <section>
      <Foldable openFoldState={openFoldState}>
        {(btn) => [
          <header>
            {dragHandle}
            <h2>
              <InlineTextEditor
                defaultValue={view.name || undefined}
                onConfirm={(text) => {
                  mutateTrainPath({ kind: "setName", name: text });
                }}
                placeholder={t("edit.schedule.trainPath.namePlaceholder")}
              />
              {btn}
            </h2>
          </header>,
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
          </article>,
        ]}
      </Foldable>
    </section>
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
  view: TrainPathEditView;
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
              {t("edit.schedule.trainPath.delete")}
            </button>
          </>
        );
      }}
    </SortableList>
  );
}

function SpaceTime({
  duration_sec,
  mutateTrainPath,
  dragHandle,
}: {
  duration_sec: number;
  mutateTrainPath: Mutator<TrainPathEditCommandForm>;
  dragHandle: React.ReactNode;
}) {
  return (
    <>
      {dragHandle}
      <InlineTimeDeltaEditor
        onConfirm={(sec) => {
          mutateTrainPath({ kind: "setSpaceTime", duration_sec: sec });
        }}
        defaultValueSec={duration_sec}
      />
    </>
  );
}
