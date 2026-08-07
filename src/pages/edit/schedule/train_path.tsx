import { t } from "i18next";
import { Mutatior, TrainPathOrSpaceTimeEditView, warningsIncludes } from ".";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  DraftTrainPathWarning,
  TimelineElementEditCommandForm,
  TrainPathEditCommandForm,
} from "../../../bindings/contracts";

import {
  convertTrainTypeForDisplay,
  TrainTypeSelect,
} from "../../../utils/trainTypes";
import { DurationInput, secToHourMin, secToMin } from "../../../utils/time";
import { SortableList } from "../utils";

export default function TrainPathOrTimeSpace({
  view,
  mutate,
  warnings,
}: {
  view: TrainPathOrSpaceTimeEditView;
  mutate: Mutatior<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}) {
  return (
    <>
      <div>
        {view.kind === "trainPath" && (
          <TrainPath
            view={view.view}
            mutate={mutate}
            warnings={warnings}
          ></TrainPath>
        )}
        {view.kind === "spaceTime" && (
          <SpaceTime
            duration_sec={view.duration_sec}
            mutate={mutate}
          ></SpaceTime>
        )}
      </div>
    </>
  );
}
type TrainPathEditView = Extract<
  TrainPathOrSpaceTimeEditView,
  { kind: "trainPath" }
>["view"];

function TrainPath({
  view,
  mutate,
  warnings,
}: {
  view: TrainPathEditView;
  mutate: Mutatior<TrainPathEditCommandForm>;
  warnings: DraftTrainPathWarning[];
}) {
  return (
    <>
      <h2>{view.name}</h2>
      {warningsIncludes(warnings, "notNamed") && (
        <p>{t("edit.schedule.trainPath.warning.notNamed")}</p>
      )}
      <input
        type="text"
        onBlur={(e) => {
          mutate({ kind: "setName", name: e.currentTarget.value });
        }}
      />
      <p>{view.trainType ? convertTrainTypeForDisplay(view.trainType) : ""}</p>
      {warningsIncludes(warnings, "withoutTrainType") && (
        <p>{t("edit.schedule.trainPath.warning.withoutTrainType")}</p>
      )}
      <TrainTypeSelect
        exclude={["extra"]}
        onChange={(t) => {
          mutate({ kind: "setTrainType", train_type: t });
        }}
        defaultValue={view.trainType ? view.trainType : undefined}
      />

      <SortableList
        items={view.timelineElements}
        sortFn={({ from, to }) => {
          mutate({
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
                  mutate({ kind: "pushTimelineElement" });
                }}
              >
                {t("edit.schedule.trainPath.newTimelineElement")}
              </button>
            );
          },
          insertNewItemButton({ index }) {
            return (
              <button
                onClick={() => {
                  mutate({ kind: "insertTimelineElement", index });
                }}
              >
                {t("edit.schedule.trainPath.newTimelineElement")}
              </button>
            );
          },
          deleteItemButton({ index }) {
            return (
              <button
                onClick={() => {
                  mutate({ kind: "removeTimelineElement", index });
                }}
              >
                {t("edit.schedule.trainPath.delete")}
              </button>
            );
          },
        }}
        childComponent={({ index, item }) => {
          const mutateTimelineElement: Mutatior<
            TimelineElementEditCommandForm
          > = (command: TimelineElementEditCommandForm) => {
            mutate({ kind: "editTimelineElement", index, command });
          };
          return (
            <TimelineElement
              view={item}
              mutate={mutateTimelineElement}
              warnings={extractTrainPathsWarnings(index, warnings)}
            />
          );
        }}
      />
    </>
  );
}

type TimelineElementMutation = (
  command: TimelineElementEditCommandForm,
) => void;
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
  mutate,
  warnings,
}: {
  view: DraftTimelineElementView;
  mutate: TimelineElementMutation;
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
          mutate({ kind: "setName", name: e.currentTarget.value });
        }}
      />
      <input
        type="text"
        onBlur={(e) => {
          mutate({ kind: "setNote", note: e.currentTarget.value });
        }}
      />
      <p>
        {secToMin(view.segmentSec)}
        {t("minutes")}
      </p>
      <DurationInput
        defaultValueSec={view.segmentSec}
        blurHandler={(totalSeconds) => {
          mutate({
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
          mutate({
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
  mutate,
}: {
  duration_sec: number;
  mutate: Mutatior<TrainPathEditCommandForm>;
}) {
  return (
    <>
      <h2>
        {secToHourMin(duration_sec).hour} {t("hours")}
        {secToHourMin(duration_sec).min} {t("minutes")}
      </h2>
      <DurationInput
        defaultValueSec={duration_sec}
        blurHandler={(totalSeconds) => {
          mutate({
            kind: "setSpaceTime",
            duration_sec: totalSeconds,
          });
        }}
      />
    </>
  );
}
