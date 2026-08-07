import { t } from "i18next";
import {
  TrainPathOrSpaceTimeEditView,
  TrainPathOrSpaceTimeMutation,
  warningsIncludes,
} from ".";
import {
  DraftTimelineElementView,
  DraftTimelineElementWarning,
  DraftTrainPathWarning,
  TimelineElementEditCommandForm,
} from "../../../bindings/contracts";

import {
  convertTrainTypeForDisplay,
  TrainTypeSelect,
} from "../../../utils/trainTypes";
import {
  DurationInput,
  minToSec,
  SECOND_24_HOURS,
  secToHourMin,
  secToMin,
} from "../../../utils/time";

export default function TrainPathOrTimeSpace({
  view,
  mutate,
  warnings,
}: {
  view: TrainPathOrSpaceTimeEditView;
  mutate: TrainPathOrSpaceTimeMutation;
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
  mutate: TrainPathOrSpaceTimeMutation;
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
      {view.timelineElements.map((timelineElement, index) => {
        const mutateTimelineElement: TimelineElementMutation = (
          command: TimelineElementEditCommandForm,
        ) => {
          mutate({ kind: "editTimelineElement", index, command });
        };
        return (
          <>
            <button
              onClick={() => {
                mutate({ kind: "insertTimelineElement", index });
              }}
            >
              {t("edit.schedule.trainPath.newTimelineElement")}
            </button>

            <TimelineElement
              key={index}
              view={timelineElement}
              mutate={mutateTimelineElement}
              warnings={extractTrainPathsWarnings(index, warnings)}
            />
            <button
              onClick={() => {
                mutate({ kind: "removeTimelineElement", index });
              }}
            >
              {t("edit.schedule.trainPath.delete")}
            </button>
          </>
        );
      })}

      <button
        onClick={() => {
          mutate({ kind: "pushTimelineElement" });
        }}
      >
        {t("edit.schedule.trainPath.newTimelineElement")}
      </button>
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
    </>
  );
}

function SpaceTime({
  duration_sec,
  mutate,
}: {
  duration_sec: number;
  mutate: TrainPathOrSpaceTimeMutation;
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
