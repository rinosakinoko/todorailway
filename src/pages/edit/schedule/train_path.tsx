import { t } from "i18next";
import { Mutatior, TrainPathOrSpaceTimeEditView, warningsIncludes } from ".";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  DraftTrainPathWarning,
  TimelineElementEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../bindings/contracts";

import { DurationInput, secToMin } from "../../../utils/time";
import { SortableList } from "../utils";
import {
  InlineTextEditor,
  InlineTimeDeltaEditor,
  InlineTrainTypeEditor,
} from "../utils/inlineEditor";

export default function TrainPathOrTimeSpace({
  view,
  mutateTrainPath,
  warnings,
}: {
  view: TrainPathOrSpaceTimeEditView;
  mutateTrainPath: Mutatior<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}) {
  return (
    <>
      {view.kind === "trainPath" && (
        <TrainPath
          view={view.view}
          mutateTrainPath={mutateTrainPath}
          warnings={warnings}
        ></TrainPath>
      )}
      {view.kind === "spaceTime" && (
        <SpaceTime
          duration_sec={view.duration_sec}
          mutateTrainPath={mutateTrainPath}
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
}: {
  view: TrainPathEditView;
  mutateTrainPath: Mutatior<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}) {
  return (
    <>
      <h2>
        <InlineTextEditor
          defaultValue={view.name || undefined}
          onConfirm={(text) => {
            mutateTrainPath({ kind: "setName", name: text });
          }}
          placeholder={t("edit.schedule.trainPath.namePlaceholder")}
        />
      </h2>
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

      <SortableList
        items={view.timelineElements}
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
        }}
      >
        {({ index, item }) => {
          const mutateTimelineElement: Mutatior<
            TimelineElementEditCommandForm
          > = async (command: TimelineElementEditCommandForm) => {
            await mutateTrainPath({
              kind: "editTimelineElement",
              index,
              command,
            });
          };
          return {
            sortableItem: (
              <>
                <TimelineElement
                  view={item}
                  mutateTimeElem={mutateTimelineElement}
                  warnings={extractTrainPathsWarnings(index, warnings)}
                />
                <button
                  onClick={() => {
                    mutateTrainPath({ kind: "removeTimelineElement", index });
                  }}
                >
                  {t("edit.schedule.trainPath.delete")}
                </button>
              </>
            ),
            header: (
              <>
                <span>{item.name}</span>
              </>
            ),
            insertButton: (
              <>
                <button
                  onClick={() => {
                    mutateTrainPath({ kind: "insertTimelineElement", index });
                  }}
                >
                  {t("edit.schedule.trainPath.newTimelineElement")}
                </button>
              </>
            ),
          };
        }}
      </SortableList>
    </>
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
function TimelineElement({
  view,
  mutateTimeElem,
  warnings,
}: {
  view: DraftTimelineElementView;
  mutateTimeElem: Mutatior<TimelineElementEditCommandForm>;
  warnings: DraftTimelineElementWarning[];
}) {
  return (
    <>
      <h3>{view.name}</h3>
      {warningsIncludes(warnings, "notNamed") && (
        <p>{t("edit.schedule.trainPath.timelineElement.warning.notNamed")}</p>
      )}
      <input
        type="text"
        onBlur={(e) => {
          mutateTimeElem({ kind: "setName", name: e.currentTarget.value });
        }}
      />
      <input
        type="text"
        onBlur={(e) => {
          mutateTimeElem({ kind: "setNote", note: e.currentTarget.value });
        }}
      />
      <p>
        {secToMin(view.segmentSec)}
        {t("minutes")}
      </p>
      <DurationInput
        defaultValueSec={view.segmentSec}
        blurHandler={(totalSeconds) => {
          mutateTimeElem({
            kind: "segmentDuration",
            duration_sec: totalSeconds,
          });
        }}
      />
      <p>
        {secToMin(view.bufferSec)}
        {t("minutes")}
      </p>
      <DurationInput
        defaultValueSec={view.bufferSec}
        blurHandler={(totalSeconds) => {
          mutateTimeElem({
            kind: "bufferDuration",
            duration_sec: totalSeconds,
          });
        }}
      />
    </>
  );
}

function SpaceTime({
  duration_sec,
  mutateTrainPath,
}: {
  duration_sec: number;
  mutateTrainPath: Mutatior<TrainPathEditCommandForm>;
}) {
  return (
    <>
      <InlineTimeDeltaEditor
        onConfirm={(sec) => {
          mutateTrainPath({ kind: "setSpaceTime", duration_sec: sec });
        }}
        defaultValueSec={duration_sec}
      />
    </>
  );
}
